//! Every hand of five dice and every set of dice that can be held, with the chances of each roll.
//! Order doesn't matter to scoring, so the 252 hands stand for the 7,776 ordered rolls.

use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::sync::LazyLock;

use crate::dice::{Counts, counts};
use crate::{Dice, Face};

/// A hand that rolling the dice not held can give: in `ways` of the ways the dice rolled can fall,
/// which makes its chance.
#[derive(Clone, Copy, Debug)]
pub struct Outcome {
    pub hand: HandIndex,
    pub ways: u32,
    pub chance: f64,
}

/// How many hands there are: the sets of five faces, in no order.
pub const HANDS: usize = 252;

/// How many holds there are: the sets of none to five faces, in no order.
pub const HOLDS: usize = 462;

/// A hand's number: its place in [`Rolls::hands`].
pub type HandIndex = usize;

/// A hold's number: its place in [`Rolls::holds`].
pub type HoldIndex = usize;

/// One of something for each hand, by the hand's number.
pub type ByHand<T> = [T; HANDS];

/// One of something for each hold, by the hold's number.
pub type ByHold<T> = [T; HOLDS];

pub struct Rolls {
    /// The 252 hands, each with its faces sorted.
    pub hands: ByHand<Dice>,
    /// The 462 sets of dice that can be held, none to all five, each sorted.
    pub holds: ByHold<Vec<Face>>,
    hand_index: HashMap<Counts, HandIndex>,
    hold_index: HashMap<Counts, HoldIndex>,
    /// For each hold, the hands that rolling the other dice gives.
    outcomes: ByHold<Vec<Outcome>>,
    /// For each hand, the different holds it can make.
    holds_of: ByHand<Vec<HoldIndex>>,
}

/// The tables, built on first use.
pub static ROLLS: LazyLock<Rolls> = LazyLock::new(Rolls::new);

impl Rolls {
    fn new() -> Rolls {
        let holds: ByHold<Vec<Face>> = sorted_sets(0..=5)
            .collect::<Vec<_>>()
            .try_into()
            .expect("462 holds");
        let hands: ByHand<Dice> = sorted_sets(5..=5)
            .map(|faces| Dice::new(faces.try_into().expect("five faces")))
            .collect::<Vec<_>>()
            .try_into()
            .expect("252 hands");
        let hand_index = hands
            .iter()
            .enumerate()
            .map(|(i, hand)| (counts(&hand[..]), i))
            .collect();
        let hold_index = holds
            .iter()
            .enumerate()
            .map(|(i, held)| (counts(held), i))
            .collect();
        let mut rolls = Rolls {
            hands,
            holds,
            hand_index,
            hold_index,
            outcomes: std::array::from_fn(|_| Vec::new()),
            holds_of: std::array::from_fn(|_| Vec::new()),
        };
        let outcomes = std::array::from_fn(|hold| rolls.roll(&rolls.holds[hold]));
        let holds_of = std::array::from_fn(|hand| rolls.subsets(&rolls.hands[hand]));
        rolls.outcomes = outcomes;
        rolls.holds_of = holds_of;
        rolls
    }

    /// The hands that rolling the dice not held gives: the held dice with each set of faces the
    /// others can show, in as many ways as those faces can fall in order.
    fn roll(&self, held: &[Face]) -> Vec<Outcome> {
        let rolled = 5 - held.len();
        let all = 6u32.pow(rolled as u32);
        let sets = sorted_sets(rolled..=rolled);
        let outcome = |set: Vec<Face>| {
            let hand: [Face; 5] = [held, &set].concat().try_into().expect("five dice");
            let ways = orders(&set);
            Outcome {
                hand: self.hand(&Dice::new(hand)),
                ways,
                chance: f64::from(ways) / f64::from(all),
            }
        };
        sets.map(outcome).collect()
    }

    /// The different holds a hand can make, from none of its dice to all of them.
    fn subsets(&self, hand: &Dice) -> Vec<HoldIndex> {
        // Each die is held or not: 32 subsets, some alike when faces repeat
        let mut subsets = vec![Vec::new()];
        for &face in hand.iter() {
            subsets = subsets
                .into_iter()
                .flat_map(|held: Vec<Face>| [held.clone(), [held, vec![face]].concat()])
                .collect();
        }
        let mut holds: Vec<HoldIndex> = subsets.iter().map(|held| self.hold(held)).collect();
        holds.sort_unstable();
        holds.dedup();
        holds
    }

    /// The index in [`Rolls::hands`] of five dice, in any order.
    pub fn hand(&self, dice: &Dice) -> HandIndex {
        self.hand_index[&counts(&dice[..])]
    }

    /// The index in [`Rolls::holds`] of up to five dice, in any order.
    pub fn hold(&self, faces: &[Face]) -> HoldIndex {
        self.hold_index[&counts(faces)]
    }

    /// The hands that rolling the dice not in a hold gives.
    pub fn outcomes(&self, hold: HoldIndex) -> &[Outcome] {
        &self.outcomes[hold]
    }

    /// The hands that rolling the dice not in a hold gives, each with the ways it comes about out
    /// of all five dice: the dice held fall in their 6 ways each too, so that a roll counts out of
    /// the same 6^5 ways, whatever is held.
    pub fn rolled_ways(&self, hold: HoldIndex) -> impl Iterator<Item = (HandIndex, u64)> + '_ {
        let held_ways = 6u64.pow(self.holds[hold].len() as u32);
        let ways = move |outcome: &Outcome| (outcome.hand, u64::from(outcome.ways) * held_ways);
        self.outcomes(hold).iter().map(ways)
    }

    /// The different holds a hand can make.
    pub fn holds_of(&self, hand: HandIndex) -> &[HoldIndex] {
        &self.holds_of[hand]
    }
}

/// Every sorted set of faces of the sizes given, smaller sets first.
fn sorted_sets(sizes: RangeInclusive<usize>) -> impl Iterator<Item = Vec<Face>> {
    sizes.flat_map(|size| sorted_from(Face::One, size))
}

/// Every sorted set of `size` faces, none lower than `lowest`: counting with digits that never
/// go below the one on their left, as 111, 112, ..., 116, 122, 123, ..., 666.
fn sorted_from(lowest: Face, size: usize) -> Vec<Vec<Face>> {
    if size == 0 {
        return vec![Vec::new()];
    }
    let starting = |first: Face| {
        let rest = sorted_from(first, size - 1);
        rest.into_iter()
            .map(move |rest| [vec![first], rest].concat())
    };
    Face::ALL
        .into_iter()
        .filter(|&face| face >= lowest)
        .flat_map(starting)
        .collect()
}

/// In how many orders some dice can fall: n! for n dice, divided by the orders of the dice alike
/// among themselves.
fn orders(faces: &[Face]) -> u32 {
    let factorial = |n: u16| (1..=u32::from(n)).product::<u32>();
    let alike: u32 = counts(faces).into_iter().map(factorial).product();
    factorial(faces.len() as u16) / alike
}
