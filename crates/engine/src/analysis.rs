//! A card's turn, analysed for perfect play: what the dice, a hold or a choice are worth, in final
//! score expected.

use crate::rolls::ROLLS;
use crate::solver::{StateValues, Turn};
use crate::{Choice, Dice, Face, ScoreCard};

pub struct Analysis<'a> {
    values: &'a StateValues,
    /// The points already on the card, for expected values of the final score.
    total: f64,
    turn: Turn,
}

impl<'a> Analysis<'a> {
    /// Solves the turn of a card, from the values of the states after it.
    pub fn new(values: &'a StateValues, card: &ScoreCard) -> Analysis<'a> {
        let mut turn = Turn::new(card.state());
        turn.solve(values);
        Analysis {
            values,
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
        self.total + self.values.choice_ev(self.turn.state(), choice)
    }
}

impl Analysis<'_> {
    /// The choice for these dice worth the most; of those worth the same, the first on the card.
    pub fn best_choice(&self, dice: &Dice) -> Choice {
        let choices = self.turn.state().choices(dice);
        first_best(choices, |&choice| self.expected_after(choice))
            .expect("a card with a turn left has a box open")
    }

    /// Whether scoring now is worth as much as rolling again: always, with no rolls left.
    pub fn should_stop(&self, dice: &Dice, rolls_left: usize) -> bool {
        // Within rounding of the values, scoring now is as good
        rolls_left == 0
            || self.expected_after(self.best_choice(dice))
                >= self.expected_with(dice, rolls_left) - 1e-9
    }

    /// The faces worth holding with these rolls left, 1 or 2; of holds worth the same, the one with
    /// fewer dice, as smaller holds come first.
    pub fn best_hold(&self, dice: &Dice, rolls_left: usize) -> Vec<Face> {
        let holds = ROLLS.holds_of(ROLLS.hand(dice)).iter().copied();
        let best = first_best(holds, |&hold| self.turn.hold_ev(rolls_left, hold));
        ROLLS.holds[best.expect("a hand holds at least none of its dice")].clone()
    }
}

/// Of some items, the first worth the most; none if there are none.
fn first_best<T>(items: impl Iterator<Item = T>, worth: impl Fn(&T) -> f64) -> Option<T> {
    // min_by keeps the first of items alike, where max_by keeps the last: so it compares reversed
    items.min_by(|a, b| worth(b).total_cmp(&worth(a)))
}
