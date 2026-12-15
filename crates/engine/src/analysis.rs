//! A card's turn, analysed for perfect play: what the dice, a hold or a choice are worth, in final
//! score expected.

use std::collections::BTreeMap;

use crate::numbered::{ByHand, HandIndex, HoldIndex};
use crate::odds::Chance;
use crate::rolls::ROLLS;
use crate::solver::{StateValues, Turn};
use crate::{Category, Choice, Dice, Face, ScoreCard, TurnState};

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

    /// The final score expected from where the turn is, playing perfectly from there.
    pub fn expected(&self, state: &TurnState) -> f64 {
        let to_come = match state {
            TurnState::Start => self.turn.ev(),
            TurnState::Rolled { dice, rolls_left } => {
                self.turn.hand_ev(*rolls_left, HandIndex::from(dice))
            }
        };
        self.total + to_come
    }

    /// The final score expected holding these dice and rolling the others: once the last roll is
    /// done, the dice's, and before the first, with nothing to hold, the turn's.
    pub fn expected_holding(&self, state: &TurnState, held: &[Face]) -> f64 {
        match state {
            TurnState::Rolled { rolls_left, .. } if *rolls_left > 0 => {
                self.total + self.turn.hold_ev(*rolls_left, HoldIndex::from(held))
            }
            _ => self.expected(state),
        }
    }

    /// The final score expected after scoring a choice.
    pub fn expected_after(&self, choice: Choice) -> f64 {
        self.total + self.values.choice_ev(self.turn.state(), choice)
    }

    /// The choice for these dice worth the most; of those worth the same, the first on the card.
    pub fn best_choice(&self, dice: &Dice) -> Choice {
        self.turn.best_choice(HandIndex::from(dice))
    }

    /// Whether scoring the dice now is worth as much as rolling again: never before the first roll,
    /// always after the last.
    pub fn should_stop(&self, state: &TurnState) -> bool {
        match state {
            TurnState::Start => false,
            TurnState::Rolled { dice, rolls_left } => {
                self.turn.should_stop(*rolls_left, HandIndex::from(dice))
            }
        }
    }

    /// The faces worth holding for the next roll; of holds worth the same, the one with fewer dice.
    /// None before the first roll, with no dice to hold, and after the last, with no roll to come.
    pub fn best_hold(&self, state: &TurnState) -> Option<&'static [Face]> {
        match state {
            TurnState::Rolled { dice, rolls_left } if *rolls_left > 0 => {
                let hold_index = self.turn.best_hold(*rolls_left, HandIndex::from(dice));
                Some(&ROLLS.holds[hold_index])
            }
            _ => None,
        }
    }

    /// How lucky a roll was, from where the turn was before it, holding these dice, to the dice it
    /// gave. Before the first roll, nothing is held.
    ///
    /// # Panics
    ///
    /// If no roll was left before it.
    pub fn roll_luck(&self, before: &TurnState, held: &[Face], dice: &Dice) -> RollLuck {
        match before {
            TurnState::Start => self.luck(self.turn.ev(), HoldIndex::NOTHING, dice, 2),
            TurnState::Rolled { rolls_left, .. } => {
                assert!(*rolls_left > 0, "no roll is left to be lucky in");
                let hold_index = HoldIndex::from(held);
                let worth = self.turn.hold_ev(*rolls_left, hold_index);
                self.luck(worth, hold_index, dice, rolls_left - 1)
            }
        }
    }

    /// How lucky rolling a hold was, from what it was worth before and the dice it gave, with these
    /// rolls left after it.
    fn luck(&self, before: f64, hold_index: HoldIndex, dice: &Dice, rolls_left: usize) -> RollLuck {
        let after = self.turn.hand_ev(rolls_left, HandIndex::from(dice));
        let (mut as_good, mut as_bad) = (0, 0);
        for outcome in ROLLS.outcomes(hold_index) {
            let worth = self.turn.hand_ev(rolls_left, outcome.hand_index);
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

    /// Where perfect play ends the turn from where it is, out of the 6^(5r) ways the dice of the r
    /// rolls to come can fall.
    pub fn endings(&self, state: &TurnState) -> Endings {
        let mut hands: ByHand<u64> = ByHand::filled(0);
        match state {
            TurnState::Start => {
                // The turn's first roll, of all five dice, leaves 2
                for outcome in ROLLS.outcomes(HoldIndex::NOTHING) {
                    hands[outcome.hand_index] = u64::from(outcome.ways);
                }
                self.endings_from(hands, 2)
            }
            TurnState::Rolled { dice, rolls_left } => {
                hands[HandIndex::from(dice)] = 1;
                self.endings_from(hands, *rolls_left)
            }
        }
    }

    /// Where perfect play ends the turn from some hands, by the ways each comes about, with these
    /// rolls left.
    fn endings_from(&self, mut hands: ByHand<u64>, rolls_left: usize) -> Endings {
        // The ways the turn ends with each hand
        let mut ended: ByHand<u64> = ByHand::filled(0);
        for rolls in (0..=rolls_left).rev() {
            let mut rolled: ByHand<u64> = ByHand::filled(0);
            let in_play = hands.numbered().filter(|&(_, &ways)| ways > 0);
            for (hand_index, &ways) in in_play {
                if self.turn.should_stop(rolls, hand_index) {
                    // In each of the ways the rolls it skips could fall
                    ended[hand_index] += ways * 6u64.pow(5 * rolls as u32);
                } else {
                    let hold_index = self.turn.best_hold(rolls, hand_index);
                    for outcome in ROLLS.outcomes(hold_index) {
                        rolled[outcome.hand_index] += ways * u64::from(outcome.ways);
                    }
                }
            }
            hands = rolled;
        }
        Endings {
            ways: ended,
            categories: ByHand::from_fn(|hand_index| self.turn.best_choice(hand_index).category),
            // Every way the dice can fall ends the turn somewhere
            out_of: ended.iter().sum(),
        }
    }
}

impl Endings {
    /// How likely the turn ends with these dice, in any order.
    pub fn chance(&self, dice: &Dice) -> Chance {
        Chance {
            ways: self.ways[HandIndex::from(dice)],
            out_of: self.out_of,
        }
    }

    /// The boxes the turn can end in, each with its chance, whatever the dice and points.
    pub fn aims(&self) -> BTreeMap<Category, Chance> {
        let mut aims = BTreeMap::new();
        let ends = self.ways.numbered().filter(|&(_, &ways)| ways > 0);
        for (hand_index, &ways) in ends {
            let category = self.categories[hand_index];
            let no_ways = Chance {
                ways: 0,
                out_of: self.out_of,
            };
            aims.entry(category).or_insert(no_ways).ways += ways;
        }
        aims
    }
}
