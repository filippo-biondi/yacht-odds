//! Perfect play: the choices that make the final score highest on average, valued by the points
//! still to come.

use crate::rolls::{Outcome, ROLLS, Rolls};
use crate::state::State;
use crate::{Choice, Dice};

/// For each state, the points still to come on average from the start of its turn, playing
/// perfectly.
pub struct StateValues(Vec<f32>);

impl StateValues {
    /// Every state at zero, as a full card is: where solving starts.
    pub fn zeros() -> StateValues {
        StateValues(vec![0.0; State::COUNT])
    }

    pub fn get(&self, state: State) -> f64 {
        f64::from(self.0[state.number()])
    }

    pub fn set(&mut self, state: State, value: f64) {
        self.0[state.number()] = value as f32;
    }
}

/// One turn of a state, solved: what each hand and each hold is worth in points still to come,
/// playing perfectly from there.
pub struct Turn {
    /// For each hand, its expected value by the rolls left: `[0]` once the last roll is done,
    /// then 1 and 2.
    hand_ev: [Vec<f64>; 3],
    /// For each hold, its expected value by the rolls left before the roll: `[0]` with 1, `[1]`
    /// with 2.
    hold_ev: [Vec<f64>; 2],
    ev: f64,
}

impl Default for Turn {
    fn default() -> Turn {
        Turn {
            hand_ev: std::array::from_fn(|_| vec![0.0; ROLLS.hands.len()]),
            hold_ev: std::array::from_fn(|_| vec![0.0; ROLLS.holds.len()]),
            ev: 0.0,
        }
    }
}

impl Turn {
    /// Solves the turn of a state from the values of the states after it, working back from the
    /// last roll: a hand is worth its best box, a hold the average of the hands it rolls to, and a
    /// hand with rolls left its best hold.
    pub fn solve(&mut self, values: &StateValues, state: State) {
        self.value_hands(values, state, 2);
        self.ev = average(&self.hand_ev[2], ROLLS.outcomes(ROLLS.hold(&[])));
    }

    /// Values the hands with these rolls left, after the hands with a roll less.
    fn value_hands(&mut self, values: &StateValues, state: State, rolls_left: usize) {
        let rolls: &Rolls = &ROLLS;
        if rolls_left == 0 {
            for (ev, dice) in self.hand_ev[0].iter_mut().zip(&rolls.hands) {
                *ev = best_box(values, state, dice);
            }
            return;
        }
        self.value_hands(values, state, rolls_left - 1);
        let outcome_ev = &self.hand_ev[rolls_left - 1];
        for (hold, ev) in self.hold_ev[rolls_left - 1].iter_mut().enumerate() {
            *ev = average(outcome_ev, rolls.outcomes(hold));
        }
        let hold_ev = &self.hold_ev[rolls_left - 1];
        for (hand, ev) in self.hand_ev[rolls_left].iter_mut().enumerate() {
            let each = rolls.holds_of(hand).iter().map(|&hold| hold_ev[hold]);
            *ev = largest(each);
        }
    }

    /// The turn's expected value, from its start.
    pub fn ev(&self) -> f64 {
        self.ev
    }

    /// What a hand is worth with these rolls left, 0 to 2.
    pub fn hand_ev(&self, rolls_left: usize, hand: usize) -> f64 {
        self.hand_ev[rolls_left][hand]
    }

    /// What holding these dice is worth with these rolls left, 1 or 2.
    pub fn hold_ev(&self, rolls_left: usize, hold: usize) -> f64 {
        self.hold_ev[rolls_left - 1][hold]
    }
}

/// The average expected value of the hands that rolling the dice not held gives.
fn average(hand_ev: &[f64], outcomes: &[Outcome]) -> f64 {
    outcomes
        .iter()
        .map(|outcome| outcome.chance * hand_ev[outcome.hand])
        .sum()
}

/// What a hand is worth once the last roll is done: its best box, for its points and the state
/// it leads to.
fn best_box(values: &StateValues, state: State, dice: &Dice) -> f64 {
    largest(
        state
            .choices(dice)
            .map(|choice| choice_ev(values, state, choice)),
    )
}

/// What scoring a choice is worth in points still to come: its points and bonuses, and the value of
/// the state it leads to.
pub(crate) fn choice_ev(values: &StateValues, state: State, choice: Choice) -> f64 {
    let (next, gain) = state.after(choice);
    f64::from(gain) + values.get(next)
}

impl StateValues {
    /// Solves every state, from full cards back to the empty one: each layer of states with as
    /// many boxes filled needs only the values of the layers after it, and its states, none of
    /// each other's, are solved at once on all cores.
    pub fn solve() -> StateValues {
        let mut values = StateValues::zeros();
        for states in State::by_filled().into_iter().rev() {
            let solve = |turn: &mut Turn, state: &State| {
                turn.solve(&values, *state);
                turn.ev()
            };
            #[cfg(feature = "parallel")]
            let evs: Vec<f64> = {
                use rayon::prelude::*;
                states.par_iter().map_init(Turn::default, solve).collect()
            };
            #[cfg(not(feature = "parallel"))]
            let evs: Vec<f64> = {
                let mut turn = Turn::default();
                states.iter().map(|state| solve(&mut turn, state)).collect()
            };
            for (state, ev) in states.into_iter().zip(evs) {
                values.set(state, ev);
            }
        }
        values
    }
}

/// The largest of some expected values, compared plainly: f64::max also looks out for NaN, which
/// never comes up here, and costs more in WebAssembly.
fn largest(evs: impl Iterator<Item = f64>) -> f64 {
    evs.fold(
        f64::NEG_INFINITY,
        |best, ev| if ev > best { ev } else { best },
    )
}
