//! The odds of the dice: how likely a goal, such as at least three 6s, is made by the end of the
//! turn, playing for it alone. Counted exactly, as whole numbers of the ways the dice can fall.

use std::collections::BTreeMap;

use crate::play::BestPlay;
use crate::rolls::ROLLS;
use crate::state::State;
use crate::{Category, Dice, Face, ScoreCard};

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

    /// Whether every way makes it: exact, the counts being whole numbers.
    pub fn is_sure(self) -> bool {
        self.ways == self.out_of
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
            Target::Made { category, state } => state
                .choices(dice)
                .any(|choice| choice.category == category && choice.points > 0),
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
        let ways = |dice: Dice| {
            if target.is_reached_by(&dice) {
                1.0
            } else {
                0.0
            }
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

    /// The chance of making the goal this turn, from its start.
    pub fn chance(&self) -> Chance {
        chance(self.play.before_first_roll(), 3)
    }

    /// The chance holding the dice held, with these rolls left, 0 to 2: once the last roll is done,
    /// whether the dice make it.
    pub fn chance_holding(&self, dice: &Dice, held: &[Face], rolls_left: usize) -> Chance {
        match rolls_left {
            0 => chance(self.play.hand(0, ROLLS.hand(dice)), 0),
            _ => chance(self.play.hold(rolls_left, ROLLS.hold(held)), rolls_left),
        }
    }

    /// The chance holding what makes it likeliest, with these rolls left, 0 to 2.
    pub fn chance_with(&self, dice: &Dice, rolls_left: usize) -> Chance {
        chance(self.play.hand(rolls_left, ROLLS.hand(dice)), rolls_left)
    }
}

/// So many ways, counted whole in an f64, out of the 6^(5r) ways five dice can fall over r rolls.
fn chance(ways: f64, rolls: usize) -> Chance {
    Chance {
        ways: ways as u64,
        out_of: 6u64.pow(5 * rolls as u32),
    }
}

/// A box's chance of being made this turn, playing for it alone: holding the dice held now, and
/// holding what makes it likeliest. For an upper box, how many of its face that means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoxChance {
    pub category: Category,
    pub chance_holding: Chance,
    pub best_chance: Chance,
    pub at_least: Option<u16>,
}

/// How likely each open box of a card is made this turn. An upper box is made by at least three
/// of its face, as the bonus needs, or four or five once three are held; a lower box, by dice the
/// card can score in it for points, so a Yacht as a Joker only where the Joker may go.
pub struct BoxOdds {
    /// For each open box, its goals, the easiest first: at least 3, 4 and 5 of its face for an
    /// upper box, being made for a lower one.
    goals: BTreeMap<Category, Vec<Goal>>,
}

impl BoxOdds {
    /// Counts the goals of each open box of a card.
    pub fn new(card: &ScoreCard) -> BoxOdds {
        let state = card.state();
        let goals = |category| match category {
            Category::Upper(face) => [3, 4, 5]
                .map(|count| Goal::new(Target::AtLeast { face, count }))
                .into(),
            _ => vec![Goal::new(Target::Made { category, state })],
        };
        let open = Category::all().filter(|&category| card.is_open(category));
        BoxOdds {
            goals: open.map(|category| (category, goals(category))).collect(),
        }
    }

    /// The chance of making an open box this turn, from its start: of the box's goals, the easiest,
    /// as nothing is held yet.
    pub fn turn_chance(&self, category: Category) -> BoxChance {
        let goal = &self.goals[&category][0];
        BoxChance {
            category,
            chance_holding: goal.chance(),
            best_chance: goal.chance(),
            at_least: goal.target().at_least(),
        }
    }

    /// The chance of making an open box from these dice, held as they are, with these rolls left,
    /// 0 to 2: of the box's goals, the first the dice held don't make for sure, or the last if they
    /// make even that.
    pub fn chance(
        &self,
        category: Category,
        dice: &Dice,
        held: &[Face],
        rolls_left: usize,
    ) -> BoxChance {
        let goals = &self.goals[&category];
        let not_sure = goals
            .iter()
            .find(|goal| !goal.chance_holding(dice, held, rolls_left).is_sure());
        let goal = not_sure.unwrap_or_else(|| goals.last().expect("a box has a goal"));
        BoxChance {
            category,
            chance_holding: goal.chance_holding(dice, held, rolls_left),
            best_chance: goal.chance_with(dice, rolls_left),
            at_least: goal.target().at_least(),
        }
    }
}
