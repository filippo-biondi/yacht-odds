//! The odds of the dice: how likely a goal, such as at least three 6s, is made by the end of the
//! turn, playing for it alone. Counted exactly, as whole numbers of the ways the dice can fall.

use std::collections::BTreeMap;

use crate::state::State;
use game::{Category, Dice, Face, Rules, ScoreCard, TurnState};
use serde::Serialize;

use crate::HoldIndex;
use crate::numbered::HandIndex;
use crate::play::BestPlay;
use crate::rolls::ROLLS;

/// A chance, as so many ways out of all the ways the dice can fall. The app gets it as a number
/// from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(into = "f64")]
#[cfg_attr(feature = "web", derive(tsify::Tsify), tsify(type = "number"))]
pub struct Chance {
    pub ways: u64,
    pub out_of: u64,
}

impl Chance {
    /// The chance as a number from 0 to 1: exactly 1 only when every way makes it.
    pub fn value(self) -> f64 {
        self.ways as f64 / self.out_of as f64
    }

    /// Whether every way makes it: exact, the counts being whole numbers.
    pub fn is_sure(self) -> bool {
        self.ways == self.out_of
    }
}

impl From<Chance> for f64 {
    fn from(chance: Chance) -> f64 {
        chance.value()
    }
}

/// What a goal is: what the dice must show by the end of the turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// At least so many dice of a face, as an upper box needs.
    AtLeast { face: Face, count: u16 },
    /// Dice a card in this state can score in a box for points: a Yacht as a Joker only where the
    /// Joker may go.
    Made { category: Category, state: State },
}

impl Target {
    /// How many of its face the target needs: for an upper box only.
    pub fn at_least(self) -> Option<u16> {
        match self {
            Target::AtLeast { count, .. } => Some(count),
            Target::Made { .. } => None,
        }
    }

    pub fn is_reached_by(self, dice: &Dice) -> bool {
        match self {
            Target::AtLeast { face, count } => dice.count(face) >= count,
            Target::Made { category, state } => {
                let allowed = state.allowed(dice).any(|allowed| allowed == category);
                allowed && state.points(dice, category) > 0
            }
        }
    }
}

/// A goal the dice can be rolled for, with how many ways each hand and hold makes it by the end
/// of the turn, holding at each roll what makes it likeliest. With r rolls to come, the ways are
/// counted out of the 6^(5r) ways all five dice can fall over them, the dice held included, so
/// that every hold counts out of the same.
pub struct Goal {
    target: Target,
    /// The ways of the hands and holds, played for the most.
    play: BestPlay,
}

impl Goal {
    /// The goal of a target, its ways counted: once the last roll is done, a hand makes it in its
    /// one way, or doesn't.
    pub fn new(target: Target) -> Goal {
        let ways = |dice: &Dice| {
            if target.is_reached_by(dice) { 1.0 } else { 0.0 }
        };
        let last = ROLLS.hands.map(ways);
        Goal {
            target,
            play: BestPlay::new(last),
        }
    }

    pub fn target(&self) -> Target {
        self.target
    }

    /// The chance of making the goal this turn from where it is, holding at each roll what makes it
    /// likeliest: once the last roll is done, whether the dice make it.
    pub fn chance(&self, state: &TurnState) -> Chance {
        match state {
            TurnState::Start => chance(self.play.before_first_roll(), 3),
            TurnState::Rolled { dice, rolls_left } => chance(
                self.play.hand(*rolls_left, HandIndex::from(dice)),
                *rolls_left,
            ),
        }
    }

    /// The chance holding these dice and rolling the others: once the last roll is done, whether the
    /// dice make it, and before the first, with nothing to hold, the turn's.
    pub fn chance_holding(&self, state: &TurnState, held: HoldIndex) -> Chance {
        match state {
            TurnState::Rolled { rolls_left, .. } if *rolls_left > 0 => {
                chance(self.play.hold(*rolls_left, held), *rolls_left)
            }
            _ => self.chance(state),
        }
    }
}

/// So many ways, counted whole in an f64, out of the 6^(5r) ways five dice can fall over r rolls.
fn chance(ways: f64, rolls: usize) -> Chance {
    Chance {
        ways: ways as u64,
        out_of: 6u64.pow(5 * rolls as u32),
    }
}

/// How likely a box is made this turn, playing for it alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct BoxOdds {
    /// Holding the dice held now.
    pub holding: Chance,
    /// Holding what makes it likeliest.
    pub best: Chance,
    /// For an upper box, how many of its face make it.
    pub at_least: Option<u16>,
}

/// How likely each open box of a card is made this turn. An upper box is made by at least three
/// of its face, as the bonus needs, or four or five once three are held; a lower box, by dice the
/// card can score in it for points, so a Yacht as a Joker only where the Joker may go.
pub struct CardOdds {
    /// For each open box, its goals, the easiest first: at least 3, 4 and 5 of its face for an
    /// upper box, being made for a lower one.
    goals: BTreeMap<Category, Vec<Goal>>,
}

impl CardOdds {
    /// Counts the goals of each open box of a card.
    pub fn new(card: &ScoreCard) -> CardOdds {
        let state = State::of(card);
        let goals = |category| match category {
            Category::Upper(face) => [3, 4, 5]
                .map(|count| Goal::new(Target::AtLeast { face, count }))
                .into(),
            _ => vec![Goal::new(Target::Made { category, state })],
        };
        let open = Category::all().filter(|&category| card.is_open(category));
        CardOdds {
            goals: open.map(|category| (category, goals(category))).collect(),
        }
    }

    /// The odds of an open box this turn from where it is, holding these dice: of the box's goals,
    /// the first the dice held don't make for sure, or the last if they make even that.
    pub fn of_box(&self, category: Category, state: &TurnState, held: HoldIndex) -> BoxOdds {
        let goals = &self.goals[&category];
        let not_sure = goals
            .iter()
            .find(|goal| !goal.chance_holding(state, held).is_sure());
        let goal = not_sure.unwrap_or_else(|| goals.last().expect("a box has a goal"));
        BoxOdds {
            holding: goal.chance_holding(state, held),
            best: goal.chance(state),
            at_least: goal.target().at_least(),
        }
    }
}

/// Tests that walk every hand and hold, to check the odds against themselves.
#[cfg(test)]
mod tests {
    use super::*;
    use game::Category::LargeStraight;

    /// Dice rolled, with these rolls left.
    fn rolled(dice: &Dice, rolls_left: usize) -> TurnState {
        TurnState::Rolled {
            dice: *dice,
            rolls_left,
        }
    }

    /// Dice an empty card can score in a box for points.
    fn made_on_an_empty_card(category: Category) -> Target {
        Target::Made {
            category,
            state: State::of(&ScoreCard::default()),
        }
    }

    #[test]
    fn dice_are_as_likely_as_their_best_hold_or_as_they_are() {
        let straight = Goal::new(made_on_an_empty_card(LargeStraight));
        for (index, dice) in ROLLS.hands.numbered() {
            assert_eq!(
                straight.chance(&rolled(dice, 0)).ways,
                u64::from(dice.score(LargeStraight) > 0)
            );
            for rolls_left in 1..=2 {
                let best = ROLLS
                    .holds_of(index)
                    .iter()
                    .map(|&hold_index| {
                        straight
                            .chance_holding(&rolled(dice, rolls_left), hold_index)
                            .ways
                    })
                    // Or keeping the dice as they are, whichever way the rolls left fall
                    .chain([
                        straight.chance(&rolled(dice, 0)).ways * 6u64.pow(5 * rolls_left as u32)
                    ])
                    .max();
                assert_eq!(Some(straight.chance(&rolled(dice, rolls_left)).ways), best);
            }
        }
    }
}
