//! Where perfect play ends a turn, following its choices from the dice at hand or from some held.

use std::collections::BTreeMap;

use game::{Category, Dice, Held, TurnState};

use crate::numbered::{ByHand, HandIndex, HoldIndex};
use crate::odds::Chance;
use crate::rolls::ROLLS;
use crate::solver::{SolvedTurn, StateValues};
use crate::state::State;

/// Where perfect play ends the turn: for each hand, the box it scores it in and the ways it ends
/// with it, all out of the same ways the dice can fall.
pub struct Endings {
    /// The state of the turn.
    state: State,
    categories: ByHand<Category>,
    pub(crate) ways: ByHand<u64>,
    pub(crate) out_of: u64,
}

impl SolvedTurn {
    /// Where perfect play ends the turn from where it is, out of the 6^(5r) ways the dice of the r
    /// rolls to come can fall.
    pub(crate) fn endings(&self, state: &TurnState) -> Endings {
        match state {
            TurnState::Start => self.endings_from(rolling(HoldIndex::NOTHING), 2),
            TurnState::Rolled { dice, rolls_left } => self.endings_from(only(dice), *rolls_left),
        }
    }

    /// Where the turn ends rolling once with these dice held, by their place, and playing perfectly
    /// after it: with all five held, or with no roll left, scoring the dice as they are.
    pub(crate) fn endings_holding(&self, state: &TurnState, held: Held) -> Endings {
        let TurnState::Rolled { dice, rolls_left } = state else {
            return self.endings(state);
        };
        match HoldIndex::of_turn(state, held) {
            Some(hold) if *rolls_left > 0 => self.endings_from(rolling(hold), rolls_left - 1),
            _ => self.endings_from(only(dice), 0),
        }
    }

    /// Where perfect play ends the turn from some hands, by the ways each comes about, with these
    /// rolls left.
    fn endings_from(&self, mut ways: ByHand<u64>, rolls_left: usize) -> Endings {
        for rolls_left in (1..=rolls_left).rev() {
            self.play_roll(&mut ways, rolls_left);
        }
        Endings {
            state: self.state(),
            categories: ByHand::from_fn(|hand| self.best_choice(hand)),
            ways,
            // Every way the dice can fall ends the turn somewhere
            out_of: ways.iter().sum(),
        }
    }

    /// Plays a roll, with these left, 1 or 2: from the hands before it to those after it, by the ways
    /// each comes about. A hand perfect play scores rather than roll stays as it is, in each of the
    /// ways the roll could fall: with fewer rolls left, it's still the one to score.
    fn play_roll(&self, hands: &mut ByHand<u64>, rolls_left: usize) {
        // One hand rolls into others, so all of them are read from a copy while the new ones add up
        let before = *hands;
        *hands = ByHand::filled(0);
        for (hand, &ways) in before.numbered().filter(|&(_, &ways)| ways > 0) {
            // Each of the ways to come to this hand goes on in each of the ways this roll can fall
            if self.should_stop(rolls_left, hand) {
                hands[hand] += ways * 6u64.pow(5);
            } else {
                for outcome in ROLLS.outcomes(self.best_hold(rolls_left, hand)) {
                    hands[outcome.hand_index] += ways * u64::from(outcome.ways);
                }
            }
        }
    }
}

/// The hands a hold gives, rolling the other dice, by the ways each comes about.
fn rolling(hold: HoldIndex) -> ByHand<u64> {
    let mut hands = ByHand::filled(0);
    for outcome in ROLLS.outcomes(hold) {
        hands[outcome.hand_index] = u64::from(outcome.ways);
    }
    hands
}

/// These dice alone, for sure.
fn only(dice: &Dice) -> ByHand<u64> {
    let mut hands = ByHand::filled(0);
    hands[HandIndex::from(dice)] = 1;
    hands
}

impl Endings {
    /// How likely the turn ends with these dice, in any order.
    pub fn chance(&self, dice: &Dice) -> Chance {
        Chance {
            ways: self.ways[HandIndex::from(dice)],
            out_of: self.out_of,
        }
    }

    /// The chance of the upper bonus after the turn, by those of the states it ends in.
    pub(crate) fn bonus_chance(&self, values: &StateValues) -> f64 {
        let sum: f64 = self
            .ways
            .numbered()
            .filter(|&(_, &ways)| ways > 0)
            .map(|(hand, &ways)| {
                let (next, _) = self.state.score(&ROLLS.hands[hand], self.categories[hand]);
                ways as f64 * values.bonus_chance(next)
            })
            .sum();
        sum / self.out_of as f64
    }

    /// The boxes the turn can end in, each with its chance, whatever the dice and points.
    pub(crate) fn aims(&self) -> BTreeMap<Category, Chance> {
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
