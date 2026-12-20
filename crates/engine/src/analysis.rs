//! A card's turn, analysed for perfect play: what the dice, a hold or a choice are worth, in final
//! score expected.

use std::collections::BTreeMap;

use game::{Category, Dice, Move, Rules, TurnState};
use serde::Serialize;

use crate::numbered::{ByHand, HandIndex, HoldIndex};
use crate::odds::Chance;
use crate::rolls::ROLLS;
use crate::solver::{StateValues, Turn};
use crate::state::State;

pub struct Analysis<'a> {
    values: &'a StateValues,
    turn: Turn,
}

/// Where perfect play ends the turn: for each hand, the ways it ends with it and the box it scores
/// it in, all out of the same ways the dice can fall.
pub struct Endings {
    ways: ByHand<u64>,
    categories: ByHand<Category>,
    out_of: u64,
}

/// How lucky a roll or a turn was: how many points of final score expected it gained or lost, and
/// of the ways the dice could fall, those that do as well or better, and those that do as badly or
/// worse.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct Luck {
    pub points: f64,
    pub as_good: Chance,
    pub as_bad: Chance,
}

impl<'a> Analysis<'a> {
    /// Solves the turn of a card by its state, from the values of the states after it.
    pub fn new(values: &'a StateValues, state: State) -> Analysis<'a> {
        Analysis {
            values,
            turn: Turn::new(state, values),
        }
    }

    /// The points expected to come, this turn and the next ones, from where the turn is, playing
    /// perfectly from there: the final score expected, less the points already on the card.
    pub fn expected(&self, state: &TurnState) -> f64 {
        match state {
            TurnState::Start => self.turn.ev(),
            TurnState::Rolled { dice, rolls_left } => {
                self.turn.hand_ev(*rolls_left, HandIndex::from(dice))
            }
        }
    }

    /// The points expected to come holding these dice and rolling the others: once the last roll is
    /// done, the dice's, and before the first, with nothing to hold, the turn's.
    pub fn expected_holding(&self, state: &TurnState, held: HoldIndex) -> f64 {
        match state {
            TurnState::Rolled { rolls_left, .. } if *rolls_left > 0 => {
                self.turn.hold_ev(*rolls_left, held)
            }
            _ => self.expected(state),
        }
    }

    /// The points expected to come scoring the dice in a box, one they may go in: theirs and the
    /// bonuses they bring, and those of the turns after.
    pub fn expected_scoring(&self, dice: &Dice, category: Category) -> f64 {
        self.values.scoring(self.turn.state(), dice, category)
    }

    /// The box for these dice worth the most; of those worth the same, the first on the card.
    pub fn best_choice(&self, dice: &Dice) -> Category {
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
    pub fn best_hold(&self, state: &TurnState) -> Option<HoldIndex> {
        match state {
            TurnState::Rolled { dice, rolls_left } if *rolls_left > 0 => {
                let hold_index = self.turn.best_hold(*rolls_left, HandIndex::from(dice));
                Some(hold_index)
            }
            _ => None,
        }
    }

    /// The move perfect play makes from where the turn is, its dice held by their place: of the
    /// dice alike, those `held` now first.
    pub fn best_move(&self, state: &TurnState, held: [bool; 5]) -> Move {
        match state {
            TurnState::Start => Move::Roll { held: [false; 5] },
            TurnState::Rolled { dice, .. } => match self.best_hold(state) {
                Some(hold) if !self.should_stop(state) => Move::Roll {
                    held: dice.holding(hold.faces(), held),
                },
                _ => Move::Score(self.best_choice(dice)),
            },
        }
    }

    /// Every move from where the turn is, with the final score expected after it: each choice,
    /// and each hold while a roll is left, its dice held by their place, those `held` now first.
    /// Before the first roll, only rolling them all.
    pub fn moves(&self, state: &TurnState, held: [bool; 5]) -> Vec<(Move, f64)> {
        let TurnState::Rolled { dice, rolls_left } = state else {
            return vec![(Move::Roll { held: [false; 5] }, self.expected(state))];
        };
        let card = self.turn.state();
        let score = |category| {
            (
                Move::Score(category),
                self.values.scoring(card, dice, category),
            )
        };
        let mut moves: Vec<(Move, f64)> = card.allowed(dice).map(score).collect();
        if *rolls_left > 0 {
            for &hold in ROLLS.holds_of(HandIndex::from(dice)) {
                let worth = self.expected_holding(state, hold);
                let held = dice.holding(hold.faces(), held);
                moves.push((Move::Roll { held }, worth));
            }
        }
        moves
    }

    /// How lucky a roll was, from where the turn was before it, holding these dice, to the dice it
    /// gave. Before the first roll, nothing is held.
    ///
    /// # Panics
    ///
    /// If no roll was left before it.
    pub fn roll_luck(&self, before: &TurnState, held: HoldIndex, dice: &Dice) -> Luck {
        match before {
            TurnState::Start => self.luck(self.turn.ev(), HoldIndex::NOTHING, dice, 2),
            TurnState::Rolled { rolls_left, .. } => {
                assert!(*rolls_left > 0, "no roll is left to be lucky in");
                let worth = self.turn.hold_ev(*rolls_left, held);
                self.luck(worth, held, dice, rolls_left - 1)
            }
        }
    }

    /// How lucky rolling a hold was, from what it was worth before and the dice it gave, with these
    /// rolls left after it: against every hand the roll could give, out of the 6^5 ways.
    fn luck(&self, before: f64, hold_index: HoldIndex, dice: &Dice, rolls_left: usize) -> Luck {
        let gained = |hand_index| self.turn.hand_ev(rolls_left, hand_index) - before;
        let outcomes = ROLLS.outcomes(hold_index).iter();
        let others = outcomes.map(|outcome| (gained(outcome.hand_index), u64::from(outcome.ways)));
        luck_among(gained(HandIndex::from(dice)), others, 6u64.pow(5))
    }

    /// How lucky a turn was, from the luck of its rolls: the points they gained or lost together,
    /// against the turns perfect play can have, which gain the value it ends with less the one it
    /// starts with, out of the 6^15 ways the dice of three rolls can fall.
    pub fn turn_luck(&self, rolls: &[Luck]) -> Luck {
        let points = rolls.iter().map(|roll| roll.points).sum();
        let endings = self.endings(&TurnState::Start);
        let start = self.turn.ev();
        let ends = endings.ways.numbered().filter(|&(_, &ways)| ways > 0);
        let others =
            ends.map(|(hand_index, &ways)| (self.turn.hand_ev(0, hand_index) - start, ways));
        luck_among(points, others, endings.out_of)
    }

    /// The boxes perfect play may end the turn in from where it is, each with its chance, whatever
    /// the dice and points.
    pub fn aims(&self, state: &TurnState) -> BTreeMap<Category, Chance> {
        self.endings(state).aims()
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
            categories: ByHand::from_fn(|hand_index| self.turn.best_choice(hand_index)),
            // Every way the dice can fall ends the turn somewhere
            out_of: ended.iter().sum(),
        }
    }
}

/// The luck of gaining these points, against what else could have been gained, each in so many of
/// all the ways.
fn luck_among(points: f64, others: impl Iterator<Item = (f64, u64)>, out_of: u64) -> Luck {
    let (mut as_good, mut as_bad) = (0, 0);
    for (gained, ways) in others {
        // Within rounding of the values, gaining the same counts as both
        if gained >= points - 1e-9 {
            as_good += ways;
        }
        if gained <= points + 1e-9 {
            as_bad += ways;
        }
    }
    Luck {
        points,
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

impl Endings {
    /// How likely the turn ends with these dice, in any order.
    pub fn chance(&self, dice: &Dice) -> Chance {
        Chance {
            ways: self.ways[HandIndex::from(dice)],
            out_of: self.out_of,
        }
    }

    /// The boxes the turn can end in, each with its chance, whatever the dice and points.
    fn aims(&self) -> BTreeMap<Category, Chance> {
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

/// Tests that walk every hand, hold or roll, to check the analysis against itself.
#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use super::*;
    use crate::numbered::HoldIndex;
    use game::Category::{FullHouse, Upper};
    use game::Face::*;
    use game::ScoreCard;

    /// Solved once for all the tests here: a few seconds.
    static VALUES: LazyLock<StateValues> = LazyLock::new(StateValues::solve);

    /// A card some turns into a game.
    fn midgame() -> ScoreCard {
        let scores = BTreeMap::from([
            (Upper(Six), 24),
            (FullHouse, 25),
            (Category::Chance, 21),
            (Upper(Two), 6),
        ]);
        let saved = serde_json::json!({ "scores": scores, "yachtBonuses": 0 });
        serde_json::from_value(saved).expect("a card")
    }

    /// Dice rolled, with these rolls left.
    fn rolled(dice: &Dice, rolls_left: usize) -> TurnState {
        TurnState::Rolled {
            dice: *dice,
            rolls_left,
        }
    }

    #[test]
    fn dice_after_the_last_roll_are_worth_their_best_choice() {
        let card = midgame();
        let analysis = Analysis::new(&VALUES, State::of(&card));
        for dice in &ROLLS.hands {
            let best = card
                .choices(dice)
                .keys()
                .map(|&category| analysis.expected_scoring(dice, category))
                .fold(f64::NEG_INFINITY, f64::max);
            assert!(
                (analysis.expected(&rolled(dice, 0)) - best).abs() < 1e-9,
                "{dice:?}"
            );
        }
    }

    #[test]
    fn dice_with_rolls_left_are_worth_their_best_hold_or_scoring_now() {
        let analysis = Analysis::new(&VALUES, State::of(&midgame()));
        for rolls_left in 1..=2 {
            for (index, dice) in ROLLS.hands.numbered() {
                let best = ROLLS
                    .holds_of(index)
                    .iter()
                    .map(|&hold_index| {
                        analysis.expected_holding(&rolled(dice, rolls_left), hold_index)
                    })
                    // Or scoring now
                    .chain([analysis.expected(&rolled(dice, 0))])
                    .fold(f64::NEG_INFINITY, f64::max);
                assert!((analysis.expected(&rolled(dice, rolls_left)) - best).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn a_turn_is_worth_its_first_roll_on_average() {
        let analysis = Analysis::new(&VALUES, State::of(&midgame()));
        let first_roll = ROLLS.outcomes(HoldIndex::NOTHING).iter();
        let average: f64 = first_roll
            .map(|outcome| {
                f64::from(outcome.ways)
                    * analysis.expected(&rolled(&ROLLS.hands[outcome.hand_index], 2))
            })
            .sum::<f64>()
            / 7776.0;
        assert!((analysis.expected(&TurnState::Start) - average).abs() < 1e-9);
    }

    #[test]
    fn the_best_hold_and_choice_are_worth_what_the_dice_are() {
        let card = midgame();
        let analysis = Analysis::new(&VALUES, State::of(&card));
        for dice in &ROLLS.hands {
            let best = analysis.expected_scoring(dice, analysis.best_choice(dice));
            assert!((best - analysis.expected(&rolled(dice, 0))).abs() < 1e-9);
            for rolls_left in 1..=2 {
                let state = rolled(dice, rolls_left);
                let held = analysis.best_hold(&state).expect("a roll is left");
                let rolling = analysis.expected_holding(&state, held);
                let worth = rolling.max(analysis.expected(&rolled(dice, 0)));
                assert!((worth - analysis.expected(&rolled(dice, rolls_left))).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn the_turn_ends_where_perfect_play_expects_on_average() {
        let analysis = Analysis::new(&VALUES, State::of(&midgame()));
        let dice = Dice::new([Two, Five, Five, Three, Five]);
        let all = |rolls: u32| 6u64.pow(5 * rolls);
        for (endings, out_of, expected) in [
            (
                analysis.endings(&TurnState::Start),
                all(3),
                analysis.expected(&TurnState::Start),
            ),
            (
                analysis.endings(&rolled(&dice, 2)),
                all(2),
                analysis.expected(&rolled(&dice, 2)),
            ),
            (
                analysis.endings(&rolled(&dice, 1)),
                all(1),
                analysis.expected(&rolled(&dice, 1)),
            ),
        ] {
            let ways: u64 = ROLLS
                .hands
                .iter()
                .map(|dice| endings.chance(dice).ways)
                .sum();
            assert_eq!(ways, out_of, "every way ends somewhere");
            let average: f64 = ROLLS
                .hands
                .iter()
                .map(|dice| endings.chance(dice).value() * analysis.expected(&rolled(dice, 0)))
                .sum();
            assert!((average - expected).abs() < 1e-6, "{average} {expected}");
        }
    }

    /// A roll's luck on average over every way it can fall, holding these dice.
    fn average_luck(held: HoldIndex, luck: impl Fn(&Dice) -> Luck) -> f64 {
        let mut average = 0.0;
        for outcome in ROLLS.outcomes(held) {
            let luck = luck(&ROLLS.hands[outcome.hand_index]);
            average += f64::from(outcome.ways) * luck.points / 7776.0;
            // Each way does as well, better or worse
            assert!(luck.as_good.ways + luck.as_bad.ways >= 7776, "{luck:?}");
        }
        average
    }

    #[test]
    fn luck_averages_nothing_over_every_way_a_roll_can_fall() {
        let analysis = Analysis::new(&VALUES, State::of(&midgame()));
        let first = average_luck(HoldIndex::NOTHING, |dice| {
            analysis.roll_luck(&TurnState::Start, HoldIndex::NOTHING, dice)
        });
        assert!(first.abs() < 1e-9, "{first}");
        let held = HoldIndex::new(&[Five, Five]).expect("two dice");
        let before = rolled(&Dice::new([Five, One, Five, Two, Three]), 2);
        let average = average_luck(held, |dice| analysis.roll_luck(&before, held, dice));
        assert!(average.abs() < 1e-9, "{average}");
    }
}
