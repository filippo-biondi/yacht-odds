//! A card's turn, analysed for perfect play: what the dice, a hold or a choice are worth, in final
//! score expected.

use std::collections::BTreeMap;

use crate::odds::Chance;
use crate::rolls::{ByHand, HANDS, HoldIndex, ROLLS};
use crate::solver::{StateValues, Turn};
use crate::{Category, Choice, Dice, Face, ScoreCard};

pub struct Analysis<'a> {
    values: &'a StateValues,
    /// The points already on the card, for expected values of the final score.
    total: f64,
    turn: Turn,
}

/// Where perfect play ends the turn: for each hand, the ways it ends with it and the box it scores
/// it in, all out of the same ways the dice can fall.
pub struct Endings {
    ways: ByHand<u64>,
    categories: ByHand<Category>,
    out_of: u64,
}

/// How lucky a roll was: how many points of final score expected it gained or lost, and of the
/// ways the dice could fall, those that do as well or better, and those that do as badly or worse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RollLuck {
    pub points: f64,
    pub as_good: Chance,
    pub as_bad: Chance,
}

impl<'a> Analysis<'a> {
    /// Solves the turn of a card, from the values of the states after it.
    pub fn new(values: &'a StateValues, card: &ScoreCard) -> Analysis<'a> {
        let turn = Turn::new(card.state(), values);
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

    /// The choice for these dice worth the most; of those worth the same, the first on the card.
    pub fn best_choice(&self, dice: &Dice) -> Choice {
        self.turn.best_choice(ROLLS.hand(dice))
    }

    /// Whether scoring now is worth as much as rolling again: always, with no rolls left.
    pub fn should_stop(&self, dice: &Dice, rolls_left: usize) -> bool {
        self.turn.should_stop(rolls_left, ROLLS.hand(dice))
    }

    /// The faces worth holding with these rolls left, 1 or 2; of holds worth the same, the one with
    /// fewer dice.
    pub fn best_hold(&self, dice: &Dice, rolls_left: usize) -> &'static [Face] {
        &ROLLS.holds[self.turn.best_hold(rolls_left, ROLLS.hand(dice))]
    }

    /// How lucky the turn's first roll was, giving these dice.
    pub fn first_roll_luck(&self, dice: &Dice) -> RollLuck {
        self.luck(self.turn.ev(), ROLLS.hold(&[]), dice, 2)
    }

    /// How lucky a roll was, holding these dice with these rolls left before it, 1 or 2, and giving
    /// these dice, the held ones among them.
    pub fn roll_luck(&self, held: &[Face], rolls_left: usize, dice: &Dice) -> RollLuck {
        let hold = ROLLS.hold(held);
        let before = self.turn.hold_ev(rolls_left, hold);
        self.luck(before, hold, dice, rolls_left - 1)
    }

    /// How lucky rolling a hold was, from what it was worth before and the dice it gave, with these
    /// rolls left after it.
    fn luck(&self, before: f64, hold: HoldIndex, dice: &Dice, rolls_left: usize) -> RollLuck {
        let after = self.turn.hand_ev(rolls_left, ROLLS.hand(dice));
        let (mut as_good, mut as_bad) = (0, 0);
        for outcome in ROLLS.outcomes(hold) {
            let worth = self.turn.hand_ev(rolls_left, outcome.hand);
            // Within rounding of the values, dice worth the same count as both
            if worth >= after - 1e-9 {
                as_good += u64::from(outcome.ways);
            }
            if worth <= after + 1e-9 {
                as_bad += u64::from(outcome.ways);
            }
        }
        let out_of = 6u64.pow(5);
        RollLuck {
            points: after - before,
            as_good: Chance {
                ways: as_good,
                out_of,
            },
            as_bad: Chance {
                ways: as_bad,
                out_of,
            },
        }
    }

    /// Where perfect play ends the turn from its start, out of the 6^15 ways the dice of its 3
    /// rolls can fall.
    pub fn endings(&self) -> Endings {
        // The turn's first roll, of all five dice, leaves 2
        let mut hands: ByHand<u64> = [0; HANDS];
        for outcome in ROLLS.outcomes(ROLLS.hold(&[])) {
            hands[outcome.hand] = u64::from(outcome.ways);
        }
        self.endings_from(hands, 2)
    }

    /// Where perfect play ends the turn from these dice with these rolls left, 0 to 2, out of the
    /// 6^(5 × rolls left) ways the dice can fall.
    pub fn endings_with(&self, dice: &Dice, rolls_left: usize) -> Endings {
        let mut hands: ByHand<u64> = [0; HANDS];
        hands[ROLLS.hand(dice)] = 1;
        self.endings_from(hands, rolls_left)
    }

    /// Where perfect play ends the turn from some hands, by the ways each comes about, with these
    /// rolls left.
    fn endings_from(&self, mut hands: ByHand<u64>, rolls_left: usize) -> Endings {
        // The ways the turn ends with each hand
        let mut ended: ByHand<u64> = [0; HANDS];
        for rolls in (0..=rolls_left).rev() {
            let mut rolled: ByHand<u64> = [0; HANDS];
            let in_play = hands.into_iter().enumerate().filter(|&(_, ways)| ways > 0);
            for (hand, ways) in in_play {
                if self.turn.should_stop(rolls, hand) {
                    // In each of the ways the rolls it skips could fall
                    ended[hand] += ways * 6u64.pow(5 * rolls as u32);
                } else {
                    let hold = self.turn.best_hold(rolls, hand);
                    for outcome in ROLLS.outcomes(hold) {
                        rolled[outcome.hand] += ways * u64::from(outcome.ways);
                    }
                }
            }
            hands = rolled;
        }
        Endings {
            ways: ended,
            categories: std::array::from_fn(|hand| self.turn.best_choice(hand).category),
            // Every way the dice can fall ends the turn somewhere
            out_of: ended.iter().sum(),
        }
    }
}

impl Endings {
    /// How likely the turn ends with these dice, in any order.
    pub fn chance(&self, dice: &Dice) -> Chance {
        Chance {
            ways: self.ways[ROLLS.hand(dice)],
            out_of: self.out_of,
        }
    }

    /// The boxes the turn can end in, each with its chance, whatever the dice and points.
    pub fn aims(&self) -> BTreeMap<Category, Chance> {
        let mut aims = BTreeMap::new();
        let ends = self
            .categories
            .iter()
            .zip(self.ways)
            .filter(|&(_, ways)| ways > 0);
        for (&category, ways) in ends {
            let no_ways = Chance {
                ways: 0,
                out_of: self.out_of,
            };
            aims.entry(category).or_insert(no_ways).ways += ways;
        }
        aims
    }
}
