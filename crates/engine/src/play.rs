//! A turn played for the most of something, such as points or making a box: what each hand and
//! each hold is worth by the rolls left, working back from the last roll.
//!
//! Worth is summed over all the ways the dice can fall: with r rolls to come, over the 6^(5r) ways
//! all five dice can fall in them, the dice held included, so that every hold counts out of the
//! same. Dividing by them gives the average; counting a hand that makes a goal as 1 and others as
//! 0, the sum is the goal's ways, exact as whole numbers this small are in an f64.

use crate::numbered::{ByHand, ByHold, HandIndex, HoldIndex, Number};
use crate::rolls::{ROLLS, Rolls};

/// A turn played for the most worth: what each hand and each hold is worth by the rolls left,
/// summed over all the ways the dice can fall, and each hand's best hold.
pub struct BestPlay {
    /// For each hand, its worth by the rolls left: `[0]` once the last roll is done, then 1 and 2.
    hands: [ByHand<f64>; 3],
    /// For each hold, its worth by the rolls left before the roll: `[0]` with 1, `[1]` with 2.
    holds: [ByHold<f64>; 2],
    /// For each hand, its best hold to roll by the rolls left, even when scoring now is better: `[0]`
    /// with 1, `[1]` with 2.
    best_hold: [ByHand<HoldIndex>; 2],
    /// The turn's worth from its start, before the first roll.
    before_first_roll: f64,
}

impl BestPlay {
    /// Plays a turn from what each hand is worth once the last roll is done: a hold is worth the
    /// hands it rolls to, each in the ways it comes about, and a hand with rolls left the better of
    /// its best hold and scoring now.
    pub fn new(last: ByHand<f64>) -> BestPlay {
        let mut play = BestPlay {
            hands: [last, ByHand::filled(0.0), ByHand::filled(0.0)],
            holds: [ByHold::filled(0.0); 2],
            best_hold: [ByHand::filled(HoldIndex::NOTHING); 2],
            before_first_roll: 0.0,
        };
        for rolls_left in 1..=2 {
            play.value_hands(rolls_left);
        }
        play.before_first_roll = rolled(HoldIndex::NOTHING, &play.hands[2]);
        play
    }

    /// Values the hands with these rolls left, 1 or 2, and the holds before their roll, from the
    /// hands with a roll less.
    fn value_hands(&mut self, rolls_left: usize) {
        let rolls: &Rolls = &ROLLS;
        let hands_after = &self.hands[rolls_left - 1];
        for (hold_index, worth) in self.holds[rolls_left - 1].numbered_mut() {
            *worth = rolled(hold_index, hands_after);
        }
        let holds = &self.holds[rolls_left - 1];
        let skipped = all_ways(rolls_left);
        for hand_index in HandIndex::all() {
            // Of holds worth the same, the one with fewer dice, as smaller holds come first
            let hold_indices = rolls.holds_of(hand_index).iter().copied();
            let (hold_index, rolling) = first_best(hold_indices, |&hold_index| holds[hold_index]);
            self.best_hold[rolls_left - 1][hand_index] = hold_index;
            // Or scoring the dice now, in each of the ways the rolls it skips could fall
            let scoring = self.hands[0][hand_index] * skipped;
            self.hands[rolls_left][hand_index] = if scoring >= rolling { scoring } else { rolling };
        }
    }

    /// The turn's worth from its start, over the 6^15 ways the dice can fall in its three rolls.
    pub fn before_first_roll(&self) -> f64 {
        self.before_first_roll
    }

    /// What a hand is worth with these rolls left, 0 to 2, over the 6^(5 × rolls left) ways.
    pub fn hand(&self, rolls_left: usize, hand_index: HandIndex) -> f64 {
        self.hands[rolls_left][hand_index]
    }

    /// What holding these dice is worth with these rolls left, 1 or 2, over the 6^(5 × rolls left)
    /// ways.
    pub fn hold(&self, rolls_left: usize, hold_index: HoldIndex) -> f64 {
        self.holds[rolls_left - 1][hold_index]
    }

    /// A hand's best hold with these rolls left, 1 or 2: of holds worth the same, the one with
    /// fewer dice.
    pub fn best_hold(&self, rolls_left: usize, hand_index: HandIndex) -> HoldIndex {
        self.best_hold[rolls_left - 1][hand_index]
    }
}

/// What holding a hold and rolling the other dice is worth: each hand it rolls to, in the ways
/// that hand comes about, the dice held falling in their 6 ways each too.
fn rolled(hold_index: HoldIndex, hands: &ByHand<f64>) -> f64 {
    let outcomes = ROLLS.outcomes(hold_index).iter();
    outcomes
        .map(|outcome| f64::from(outcome.ways) * hands[outcome.hand_index])
        .sum()
}

/// How many ways the dice can fall over some rolls: 6^(5 × rolls).
pub fn all_ways(rolls: usize) -> f64 {
    6f64.powi(5 * rolls as i32)
}

/// Of some items, the first worth the most, with what it's worth, compared plainly: f64::max also
/// looks out for NaN, which never comes up here, and costs more in WebAssembly.
pub(crate) fn first_best<T>(
    mut items: impl Iterator<Item = T>,
    worth: impl Fn(&T) -> f64,
) -> (T, f64) {
    let mut best = items.next().expect("a hand has a choice and a hold");
    let mut best_worth = worth(&best);
    for item in items {
        let item_worth = worth(&item);
        if item_worth > best_worth {
            best = item;
            best_worth = item_worth;
        }
    }
    (best, best_worth)
}
