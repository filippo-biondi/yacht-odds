//! Perfect play: the choices that make the final score highest on average, valued by the points
//! still to come.

use game::{Category, Dice, Rules};

use crate::numbered::{ByHand, HandIndex, HoldIndex};
use crate::play::{BestPlay, all_ways, first_best};
use crate::rolls::ROLLS;
use crate::state::State;

/// For each state, the points still to come on average from the start of its turn, playing
/// perfectly.
#[derive(Debug, PartialEq)]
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

    /// The values as bytes, to keep: each state's as a little-endian f32, by the state's number.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.0
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    }

    /// Values kept as bytes by [`StateValues::to_bytes`]: none if the bytes aren't a value for each
    /// state.
    pub fn from_bytes(bytes: &[u8]) -> Option<StateValues> {
        let (values, _) = bytes.as_chunks::<4>();
        let values = values.iter().map(|&value| f32::from_le_bytes(value));
        (bytes.len() == State::COUNT * 4).then(|| StateValues(values.collect()))
    }

    /// What scoring the dice in a box, one they may go in, is worth in points still to come: theirs
    /// and the bonuses they bring, and the value of the state it leads to.
    pub fn scoring(&self, state: State, dice: &Dice, category: Category) -> f64 {
        let (next, gain) = state.score(dice, category);
        f64::from(gain) + self.get(next)
    }
}

/// One turn of a state, solved: what each hand and each hold is worth in points still to come,
/// playing perfectly from there.
pub struct Turn {
    state: State,
    /// The expected values of the hands and holds, played for the most.
    play: BestPlay,
    /// For each hand, the best box to score it in once the last roll is done.
    best_choice: ByHand<Category>,
}

impl Turn {
    /// Solves the turn of a state from the values of the states after it: once the last roll is
    /// done, a hand is worth its best box.
    pub fn new(state: State, values: &StateValues) -> Turn {
        let mut last = ByHand::filled(0.0);
        let best_choice = ByHand::from_fn(|index| {
            let (category, ev) = best_box(values, state, &ROLLS.hands[index]);
            last[index] = ev;
            category
        });
        Turn {
            state,
            play: BestPlay::new(last),
            best_choice,
        }
    }

    /// The state the turn is of.
    pub fn state(&self) -> State {
        self.state
    }

    /// The turn's expected value, from its start.
    pub fn ev(&self) -> f64 {
        self.play.before_first_roll() / all_ways(3)
    }

    /// What a hand is worth with these rolls left, 0 to 2.
    pub(crate) fn hand_ev(&self, rolls_left: usize, hand_index: HandIndex) -> f64 {
        self.play.hand(rolls_left, hand_index) / all_ways(rolls_left)
    }

    /// What holding these dice is worth with these rolls left, 1 or 2.
    pub(crate) fn hold_ev(&self, rolls_left: usize, hold_index: HoldIndex) -> f64 {
        self.play.hold(rolls_left, hold_index) / all_ways(rolls_left)
    }

    /// A hand's best box: of those worth the same, the first on the card.
    pub(crate) fn best_choice(&self, hand_index: HandIndex) -> Category {
        self.best_choice[hand_index]
    }

    /// A hand's best hold with these rolls left, 1 or 2: of holds worth the same, the one with
    /// fewer dice.
    pub(crate) fn best_hold(&self, rolls_left: usize, hand_index: HandIndex) -> HoldIndex {
        self.play.best_hold(rolls_left, hand_index)
    }

    /// Whether scoring a hand now is worth as much as rolling again: always, with no rolls left.
    pub(crate) fn should_stop(&self, rolls_left: usize, hand_index: HandIndex) -> bool {
        // Within rounding of the values, scoring now is as good
        rolls_left == 0
            || self.hand_ev(0, hand_index) >= self.hand_ev(rolls_left, hand_index) - 1e-9
    }
}

/// A hand's best box once the last roll is done, and what scoring it there is worth: of boxes
/// worth the same, the first on the card.
fn best_box(values: &StateValues, state: State, dice: &Dice) -> (Category, f64) {
    first_best(state.allowed(dice), |&category| {
        values.scoring(state, dice, category)
    })
}

impl StateValues {
    /// Solves every state, from full cards back to the empty one: each layer of states with as
    /// many boxes filled needs only the values of the layers after it, and its states, none of
    /// each other's, are solved at once on all cores.
    pub fn solve() -> StateValues {
        let mut values = StateValues::zeros();
        for states in State::by_filled().into_iter().rev() {
            let solve = |state: &State| Turn::new(*state, &values).ev();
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
