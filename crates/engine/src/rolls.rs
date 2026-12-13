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
    pub hand: usize,
    pub ways: u32,
    pub chance: f64,
}

pub struct Rolls {
    /// The 252 hands, each with its faces sorted.
    pub hands: Vec<Dice>,
    /// The 462 sets of dice that can be held, none to all five, each sorted.
    pub holds: Vec<Vec<Face>>,
    hand_index: HashMap<Counts, usize>,
    hold_index: HashMap<Counts, usize>,
    /// For each hold, the hands that rolling the other dice gives.
    outcomes: Vec<Vec<Outcome>>,
    /// For each hand, the different holds it can make.
    holds_of: Vec<Vec<usize>>,
}

/// The tables, built on first use.
pub fn rolls() -> &'static Rolls {
    static ROLLS: LazyLock<Rolls> = LazyLock::new(Rolls::new);
    &ROLLS
}

impl Rolls {
    fn new() -> Rolls {
        let holds = sorted_sets(0..=5);
        let hands: Vec<Dice> = holds
            .iter()
            .filter_map(|faces| faces.as_slice().try_into().ok())
            .map(Dice::new)
            .collect();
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
            outcomes: Vec::new(),
            holds_of: Vec::new(),
        };
        rolls.outcomes = rolls.holds.iter().map(|held| rolls.roll(held)).collect();
        rolls.holds_of = rolls.hands.iter().map(|hand| rolls.subsets(hand)).collect();
        rolls
    }

    /// The hands that rolling the dice not held gives: the held dice with each set of faces the
    /// others can show, in as many ways as those faces can fall in order.
    fn roll(&self, held: &[Face]) -> Vec<Outcome> {
        let rolled = 5 - held.len();
        let all = 6u32.pow(rolled as u32);
        let sets = sorted_sets(rolled..=rolled).into_iter();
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
    fn subsets(&self, hand: &Dice) -> Vec<usize> {
        // Each die is held or not: 32 subsets, some alike when faces repeat
        let mut subsets = vec![Vec::new()];
        for &face in hand.iter() {
            subsets = subsets
                .into_iter()
                .flat_map(|held: Vec<Face>| [held.clone(), [held, vec![face]].concat()])
                .collect();
        }
        let mut holds: Vec<usize> = subsets.iter().map(|held| self.hold(held)).collect();
        holds.sort_unstable();
        holds.dedup();
        holds
    }

    /// The index in [`Rolls::hands`] of five dice, in any order.
    pub fn hand(&self, dice: &Dice) -> usize {
        self.hand_index[&counts(&dice[..])]
    }

    /// The index in [`Rolls::holds`] of up to five dice, in any order.
    pub fn hold(&self, faces: &[Face]) -> usize {
        self.hold_index[&counts(faces)]
    }

    /// The hands that rolling the dice not in a hold gives.
    pub fn outcomes(&self, hold: usize) -> &[Outcome] {
        &self.outcomes[hold]
    }

    /// The different holds a hand can make.
    pub fn holds_of(&self, hand: usize) -> &[usize] {
        &self.holds_of[hand]
    }
}

/// Every sorted set of faces of the sizes given, smaller sets first.
fn sorted_sets(sizes: RangeInclusive<usize>) -> Vec<Vec<Face>> {
    sizes
        .flat_map(|size| sorted_from(Face::One, size))
        .collect()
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
