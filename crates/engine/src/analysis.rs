//! A card's turn, analysed for perfect play: what the dice, a hold or a choice are worth, in final
//! score expected.

use crate::rolls::ROLLS;
use crate::solver::{StateValues, Turn, choice_ev};
use crate::state::State;
use crate::{Choice, Dice, Face, ScoreCard};

pub struct Analysis<'a> {
    values: &'a StateValues,
    state: State,
    /// The points already on the card, for expected values of the final score.
    total: f64,
    turn: Turn,
}

impl<'a> Analysis<'a> {
    /// Solves the turn of a card, from the values of the states after it.
    pub fn new(values: &'a StateValues, card: &ScoreCard) -> Analysis<'a> {
        let state = card.state();
        let mut turn = Turn::default();
        turn.solve(values, state);
        Analysis {
            values,
            state,
            total: f64::from(card.total()),
            turn,
        }
    }

    /// The final score expected from the start of the turn.
    pub fn expected(&self) -> f64 {
        self.total + self.turn.ev()
    }

    /// The final score expected with these dice and these rolls left, 0 to 2.
    pub fn expected_with(&self, dice: &Dice, rolls_left: usize) -> f64 {
        self.total + self.turn.hand_ev(rolls_left, ROLLS.hand(dice))
    }

    /// The final score expected holding these dice and rolling the others, with these rolls left
    /// before the roll, 1 or 2.
    pub fn expected_holding(&self, held: &[Face], rolls_left: usize) -> f64 {
        self.total + self.turn.hold_ev(rolls_left, ROLLS.hold(held))
    }

    /// The final score expected after scoring a choice.
    pub fn expected_after(&self, choice: Choice) -> f64 {
        self.total + choice_ev(self.values, self.state, choice)
    }
}
