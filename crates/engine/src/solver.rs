//! Perfect play: the choices that make the final score highest on average, valued by the points
//! still to come.

use crate::rolls::{ByHand, ByHold, HANDS, HOLDS, HandIndex, HoldIndex, Outcome, ROLLS, Rolls};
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

    /// What scoring a choice in a state is worth in points still to come: its points and bonuses,
    /// and the value of the state it leads to.
    pub fn choice_ev(&self, state: State, choice: Choice) -> f64 {
        let (next, gain) = state.after(choice);
        f64::from(gain) + self.get(next)
    }
}

/// One turn of a state, solved: what each hand and each hold is worth in points still to come,
/// playing perfectly from there.
pub struct Turn {
    state: State,
    /// For each hand, its expected value by the rolls left: `[0]` once the last roll is done,
    /// then 1 and 2.
    hand_ev: [ByHand<f64>; 3],
    /// For each hold, its expected value by the rolls left before the roll: `[0]` with 1, `[1]`
    /// with 2.
    hold_ev: [ByHold<f64>; 2],
    /// For each hand, its best choice once the last roll is done: none until the turn is solved.
    best_choice: ByHand<Option<Choice>>,
    /// For each hand, its best hold by the rolls left: `[0]` with 1, `[1]` with 2.
    best_hold: [ByHand<HoldIndex>; 2],
    /// The turn's expected value, from its start: none until it's solved.
    ev: Option<f64>,
}

/// What reading a turn's values before solving it says.
const UNSOLVED: &str = "the turn is read before it's solved";

impl Turn {
    /// The turn of a state, its values not yet worked out: [`Turn::solve`] does.
    pub fn new(state: State) -> Turn {
        Turn {
            state,
            hand_ev: [[0.0; HANDS]; 3],
            hold_ev: [[0.0; HOLDS]; 2],
            best_choice: [None; HANDS],
            best_hold: [[0; HANDS]; 2],
            ev: None,
        }
    }

    /// Solves the turn from the values of the states after it, working back from the last roll: a
    /// hand is worth its best box, a hold the average of the hands it rolls to, and a hand with
    /// rolls left its best hold.
    pub fn solve(&mut self, values: &StateValues) {
        self.value_hands(values, 2);
        self.ev = Some(average(&self.hand_ev[2], ROLLS.outcomes(ROLLS.hold(&[]))));
    }

    /// The state the turn is of.
    pub fn state(&self) -> State {
        self.state
    }

    /// Values the hands with these rolls left, after the hands with a roll less.
    fn value_hands(&mut self, values: &StateValues, rolls_left: usize) {
        let state = self.state;
        let rolls: &Rolls = &ROLLS;
        if rolls_left == 0 {
            for (hand, dice) in rolls.hands.iter().enumerate() {
                let (choice, ev) = best_box(values, state, dice);
                self.best_choice[hand] = Some(choice);
                self.hand_ev[0][hand] = ev;
            }
            return;
        }
        self.value_hands(values, rolls_left - 1);
        let outcome_ev = &self.hand_ev[rolls_left - 1];
        for (hold, ev) in self.hold_ev[rolls_left - 1].iter_mut().enumerate() {
            *ev = average(outcome_ev, rolls.outcomes(hold));
        }
        let hold_ev = &self.hold_ev[rolls_left - 1];
        for hand in 0..HANDS {
            // Of holds worth the same, the one with fewer dice, as smaller holds come first
            let holds = rolls.holds_of(hand).iter();
            let each = holds.map(|&hold| (hold, hold_ev[hold]));
            let (hold, ev) = first_best(each);
            self.best_hold[rolls_left - 1][hand] = hold;
            self.hand_ev[rolls_left][hand] = ev;
        }
    }

    /// The turn's expected value, from its start.
    ///
    /// # Panics
    ///
    /// If the turn isn't solved yet.
    pub fn ev(&self) -> f64 {
        self.ev.expect(UNSOLVED)
    }

    /// What a hand is worth with these rolls left, 0 to 2.
    ///
    /// # Panics
    ///
    /// If the turn isn't solved yet.
    pub fn hand_ev(&self, rolls_left: usize, hand: HandIndex) -> f64 {
        self.ev.expect(UNSOLVED);
        self.hand_ev[rolls_left][hand]
    }

    /// What holding these dice is worth with these rolls left, 1 or 2.
    ///
    /// # Panics
    ///
    /// If the turn isn't solved yet.
    pub fn hold_ev(&self, rolls_left: usize, hold: HoldIndex) -> f64 {
        self.ev.expect(UNSOLVED);
        self.hold_ev[rolls_left - 1][hold]
    }

    /// A hand's best choice: of those worth the same, the first on the card.
    ///
    /// # Panics
    ///
    /// If the turn isn't solved yet.
    pub fn best_choice(&self, hand: HandIndex) -> Choice {
        self.best_choice[hand].expect(UNSOLVED)
    }

    /// A hand's best hold with these rolls left, 1 or 2: of holds worth the same, the one with
    /// fewer dice.
    ///
    /// # Panics
    ///
    /// If the turn isn't solved yet.
    pub fn best_hold(&self, rolls_left: usize, hand: HandIndex) -> HoldIndex {
        self.ev.expect(UNSOLVED);
        self.best_hold[rolls_left - 1][hand]
    }

    /// Whether scoring a hand now is worth as much as rolling again: always, with no rolls left.
    ///
    /// # Panics
    ///
    /// If the turn isn't solved yet.
    pub fn should_stop(&self, rolls_left: usize, hand: HandIndex) -> bool {
        // Within rounding of the values, scoring now is as good
        rolls_left == 0 || self.hand_ev(0, hand) >= self.hand_ev(rolls_left, hand) - 1e-9
    }
}

/// The average expected value of the hands that rolling the dice not held gives.
fn average(hand_ev: &[f64], outcomes: &[Outcome]) -> f64 {
    outcomes
        .iter()
        .map(|outcome| outcome.chance * hand_ev[outcome.hand])
        .sum()
}

/// A hand's best choice once the last roll is done, and what it's worth for its points and the
/// state it leads to: of choices worth the same, the first on the card.
fn best_box(values: &StateValues, state: State, dice: &Dice) -> (Choice, f64) {
    let each = state
        .choices(dice)
        .map(|choice| (choice, values.choice_ev(state, choice)));
    first_best(each)
}

impl StateValues {
    /// Solves every state, from full cards back to the empty one: each layer of states with as
    /// many boxes filled needs only the values of the layers after it, and its states, none of
    /// each other's, are solved at once on all cores.
    pub fn solve() -> StateValues {
        let mut values = StateValues::zeros();
        for states in State::by_filled().into_iter().rev() {
            let solve = |state: &State| {
                let mut turn = Turn::new(*state);
                turn.solve(&values);
                turn.ev()
            };
            #[cfg(feature = "parallel")]
            let evs: Vec<f64> = {
                use rayon::prelude::*;
                states.par_iter().map(solve).collect()
            };
            #[cfg(not(feature = "parallel"))]
            let evs: Vec<f64> = states.iter().map(solve).collect();
            for (state, ev) in states.into_iter().zip(evs) {
                values.set(state, ev);
            }
        }
        values
    }
}

/// Of some items and their expected values, the first worth the most, compared plainly: f64::max
/// also looks out for NaN, which never comes up here, and costs more in WebAssembly.
fn first_best<T>(items: impl Iterator<Item = (T, f64)>) -> (T, f64) {
    items
        .reduce(|(best, best_ev), (item, ev)| {
            if ev > best_ev {
                (item, ev)
            } else {
                (best, best_ev)
            }
        })
        .expect("a hand has a choice and a hold")
}
