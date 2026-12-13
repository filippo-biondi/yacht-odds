//! The odds of the dice: how likely a goal, such as at least three 6s, is made by the end of the
//! turn, playing for it alone. Counted exactly, as whole numbers of the ways the dice can fall.

use crate::rolls::{ByHand, ByHold, HANDS, HOLDS, Outcome, ROLLS};
use crate::{Dice, Face};

/// A chance, as so many ways out of all the ways the dice can fall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chance {
    pub ways: u64,
    pub out_of: u64,
}

impl Chance {
    /// The chance as a number from 0 to 1: exactly 1 only when every way makes it.
    pub fn value(self) -> f64 {
        self.ways as f64 / self.out_of as f64
    }
}

/// A goal the dice can be rolled for, with how many ways each hand and hold makes it by the end
/// of the turn, holding at each roll what makes it likeliest. With r rolls to come, the ways are
/// counted out of the 6^(5r) ways all five dice can fall over them, the dice held included, so
/// that every hold counts out of the same.
pub struct Goal {
    /// Whether a hand makes the goal: what the goal is.
    made: Box<dyn Fn(&Dice) -> bool>,
    /// For each hand, the ways by the rolls left: `[0]` once the last roll is done, 1 if it makes
    /// the goal, then 1 and 2.
    hand_ways: [ByHand<u64>; 3],
    /// For each hold, the ways by the rolls left before the roll: `[0]` with 1, `[1]` with 2.
    hold_ways: [ByHold<u64>; 2],
    /// The ways from the start of the turn, before the first roll: out of the 6^15 ways the dice
    /// can fall over its three rolls.
    turn_ways: u64,
}

impl Goal {
    /// The goal the hands that pass `made` make, its ways counted.
    pub fn new(made: impl Fn(&Dice) -> bool + 'static) -> Goal {
        let mut goal = Goal {
            made: Box::new(made),
            hand_ways: [[0; HANDS]; 3],
            hold_ways: [[0; HOLDS]; 2],
            turn_ways: 0,
        };
        goal.count_hands(2);
        goal.turn_ways = ways(&goal.hand_ways[2], ROLLS.outcomes(ROLLS.hold(&[])), 0);
        goal
    }

    /// Counts the ways of the hands with these rolls left, after the hands with a roll less.
    fn count_hands(&mut self, rolls_left: usize) {
        // Once the last roll is done, a hand makes the goal or doesn't
        if rolls_left == 0 {
            for (ways, dice) in self.hand_ways[0].iter_mut().zip(&ROLLS.hands) {
                *ways = u64::from((self.made)(dice));
            }
            return;
        }
        self.count_hands(rolls_left - 1);
        // A hold makes it in the ways of the hands it rolls to
        let outcome_ways = &self.hand_ways[rolls_left - 1];
        for (hold, hold_ways) in self.hold_ways[rolls_left - 1].iter_mut().enumerate() {
            *hold_ways = ways(outcome_ways, ROLLS.outcomes(hold), ROLLS.holds[hold].len());
        }
        // A hand, in those of its likeliest hold
        let hold_ways = &self.hold_ways[rolls_left - 1];
        for (hand, ways) in self.hand_ways[rolls_left].iter_mut().enumerate() {
            let each = ROLLS.holds_of(hand).iter().map(|&hold| hold_ways[hold]);
            *ways = each.max().expect("a hand holds at least none of its dice");
        }
    }

    /// The chance of making the goal this turn, from its start.
    pub fn turn(&self) -> Chance {
        chance(self.turn_ways, 3)
    }

    /// The chance with these dice and these rolls left, 0 to 2, holding what makes it likeliest.
    pub fn with_dice(&self, dice: &Dice, rolls_left: usize) -> Chance {
        chance(self.hand_ways[rolls_left][ROLLS.hand(dice)], rolls_left)
    }

    /// The chance holding these dice, with these rolls left before the roll, 1 or 2.
    pub fn holding(&self, held: &[Face], rolls_left: usize) -> Chance {
        chance(self.hold_ways[rolls_left - 1][ROLLS.hold(held)], rolls_left)
    }
}

/// The ways rolling the dice not held makes the goal, each hand it rolls to counting as many ways
/// as it falls in times its own. The dice held fall in their 6 ways each too, so that a roll
/// counts out of all five dice, whatever is held.
fn ways(outcome_ways: &[u64], outcomes: &[Outcome], held: usize) -> u64 {
    let rolled: u64 = outcomes
        .iter()
        .map(|outcome| u64::from(outcome.ways) * outcome_ways[outcome.hand])
        .sum();
    rolled * 6u64.pow(held as u32)
}

/// So many ways out of the 6^(5r) ways five dice can fall over r rolls.
fn chance(ways: u64, rolls: usize) -> Chance {
    Chance {
        ways,
        out_of: 6u64.pow(5 * rolls as u32),
    }
}
