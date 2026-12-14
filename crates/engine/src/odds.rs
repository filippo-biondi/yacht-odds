//! The odds of the dice: how likely a goal, such as at least three 6s, is made by the end of the
//! turn, playing for it alone. Counted exactly, as whole numbers of the ways the dice can fall.

use std::collections::BTreeMap;

use crate::rolls::{ByHand, ByHold, HANDS, HOLDS, HoldIndex, ROLLS};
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
    /// The goal of a target, its ways counted.
    pub fn new(target: Target) -> Goal {
        let mut goal = Goal {
            target,
            hand_ways: [[0; HANDS]; 3],
            hold_ways: [[0; HOLDS]; 2],
            turn_ways: 0,
        };
        goal.count_hands(2);
        goal.turn_ways = ways(&goal.hand_ways[2], ROLLS.hold(&[]));
        goal
    }

    /// Counts the ways of the hands with these rolls left, after the hands with a roll less.
    fn count_hands(&mut self, rolls_left: usize) {
        // Once the last roll is done, a hand makes the goal or doesn't
        if rolls_left == 0 {
            for (ways, dice) in self.hand_ways[0].iter_mut().zip(&ROLLS.hands) {
                *ways = u64::from(self.target.is_reached_by(dice));
            }
            return;
        }
        self.count_hands(rolls_left - 1);
        self.count_holds(rolls_left);
        // A hand, in those of its likeliest hold
        let hold_ways = &self.hold_ways[rolls_left - 1];
        for (hand, ways) in self.hand_ways[rolls_left].iter_mut().enumerate() {
            let each = ROLLS.holds_of(hand).iter().map(|&hold| hold_ways[hold]);
            *ways = each.max().expect("a hand holds at least none of its dice");
        }
    }

    /// Counts the ways of the holds with these rolls left before the roll: a hold makes the goal in
    /// the ways of the hands it rolls to, which have a roll less.
    fn count_holds(&mut self, rolls_left: usize) {
        let outcome_ways = &self.hand_ways[rolls_left - 1];
        for (hold, hold_ways) in self.hold_ways[rolls_left - 1].iter_mut().enumerate() {
            *hold_ways = ways(outcome_ways, hold);
        }
    }

    pub fn target(&self) -> Target {
        self.target
    }

    /// The chance of making the goal this turn, from its start.
    pub fn chance(&self) -> Chance {
        chance(self.turn_ways, 3)
    }

    /// The chance holding the dice held, with these rolls left, 0 to 2: once the last roll is done,
    /// whether the dice make it.
    pub fn chance_holding(&self, dice: &Dice, held: &[Face], rolls_left: usize) -> Chance {
        match rolls_left {
            0 => chance(self.hand_ways[0][ROLLS.hand(dice)], 0),
            _ => chance(self.hold_ways[rolls_left - 1][ROLLS.hold(held)], rolls_left),
        }
    }

    /// The chance holding what makes it likeliest, with these rolls left, 0 to 2.
    pub fn chance_with(&self, dice: &Dice, rolls_left: usize) -> Chance {
        chance(self.hand_ways[rolls_left][ROLLS.hand(dice)], rolls_left)
    }
}

/// The ways holding a hold and rolling the other dice makes the goal, each hand it rolls to
/// counting as many ways as it comes about times its own.
fn ways(outcome_ways: &[u64], hold: HoldIndex) -> u64 {
    let rolled = ROLLS.rolled_ways(hold);
    rolled.map(|(hand, ways)| ways * outcome_ways[hand]).sum()
}

/// So many ways out of the 6^(5r) ways five dice can fall over r rolls.
fn chance(ways: u64, rolls: usize) -> Chance {
    Chance {
        ways,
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
