//! Every hand of five dice and every set of dice that can be held, with the chances of each roll.
//! Order doesn't matter to scoring, so the 252 hands stand for the 7,776 ordered rolls.

use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::sync::LazyLock;

use crate::dice::{Counts, counts};
use crate::numbered::{ByHand, ByHold, HandIndex, HoldIndex};
use crate::{Dice, Face};

/// A hand that rolling the dice not held can give: in `ways` of the 6^5 ways all five dice can fall,
/// the dice held falling in their 6 ways each too, so that a roll counts out of the same 6^5 ways
/// whatever is held.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Outcome {
    pub hand_index: HandIndex,
    pub ways: u32,
}

pub(crate) struct Rolls {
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
pub(crate) static ROLLS: LazyLock<Rolls> = LazyLock::new(Rolls::new);

impl Rolls {
    fn new() -> Rolls {
        let holds = ByHold::new(
            sorted_sets(0..=5)
                .collect::<Vec<_>>()
                .try_into()
                .expect("462 holds"),
        );
        let hands = ByHand::new(
            sorted_sets(5..=5)
                .map(|faces| Dice::new(faces.try_into().expect("five faces")))
                .collect::<Vec<_>>()
                .try_into()
                .expect("252 hands"),
        );
        let hand_index = hands
            .numbered()
            .map(|(index, dice)| (counts(&dice[..]), index))
            .collect();
        let hold_index = holds
            .numbered()
            .map(|(index, held)| (counts(held), index))
            .collect();
        let mut rolls = Rolls {
            hands,
            holds,
            hand_index,
            hold_index,
            outcomes: ByHold::from_fn(|_| Vec::new()),
            holds_of: ByHand::from_fn(|_| Vec::new()),
        };
        let outcomes = ByHold::from_fn(|index| rolls.roll(&rolls.holds[index]));
        let holds_of = ByHand::from_fn(|index| rolls.subsets(&rolls.hands[index]));
        rolls.outcomes = outcomes;
        rolls.holds_of = holds_of;
        rolls
    }

    /// The hands that rolling the dice not held gives: the held dice with each set of faces the
    /// others can show, in as many ways as those faces can fall in order, times the held dice's.
    fn roll(&self, held: &[Face]) -> Vec<Outcome> {
        let rolled = 5 - held.len();
        let sets = sorted_sets(rolled..=rolled);
        let outcome = |set: Vec<Face>| {
            let hand: [Face; 5] = [held, &set].concat().try_into().expect("five dice");
            let ways = orders(&set) * 6u32.pow(held.len() as u32);
            Outcome {
                hand_index: self.hand(&Dice::new(hand)),
                ways,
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
        let mut hold_indices: Vec<HoldIndex> = subsets.iter().map(|held| self.hold(held)).collect();
        hold_indices.sort_unstable();
        hold_indices.dedup();
        hold_indices
    }

    /// The number of five dice, in any order.
    fn hand(&self, dice: &Dice) -> HandIndex {
        self.hand_index[&counts(&dice[..])]
    }

    /// The number of up to five dice held, in any order.
    fn hold(&self, faces: &[Face]) -> HoldIndex {
        self.hold_index[&counts(faces)]
    }

    /// The hands that rolling the dice not in a hold gives.
    pub fn outcomes(&self, hold_index: HoldIndex) -> &[Outcome] {
        &self.outcomes[hold_index]
    }

    /// The different holds a hand can make.
    pub fn holds_of(&self, hand_index: HandIndex) -> &[HoldIndex] {
        &self.holds_of[hand_index]
    }
}

/// The number of five dice, in any order.
impl From<&Dice> for HandIndex {
    fn from(dice: &Dice) -> HandIndex {
        ROLLS.hand(dice)
    }
}

/// The number of up to five dice held, in any order.
impl From<&[Face]> for HoldIndex {
    fn from(faces: &[Face]) -> HoldIndex {
        ROLLS.hold(faces)
    }
}

/// The number of up to five dice held, in any order, as an array.
impl<const N: usize> From<&[Face; N]> for HoldIndex {
    fn from(faces: &[Face; N]) -> HoldIndex {
        ROLLS.hold(faces)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Face::*;

    #[test]
    fn counts_hands_and_holds() {
        assert_eq!(ROLLS.hands.iter().len(), 252);
        assert_eq!(ROLLS.holds.iter().len(), 462);
    }

    #[test]
    fn each_hold_rolls_to_every_way_five_dice_can_fall() {
        for (index, held) in ROLLS.holds.numbered() {
            let ways: u32 = ROLLS.outcomes(index).iter().map(|o| o.ways).sum();
            assert_eq!(ways, 7776, "{held:?}");
        }
    }

    #[test]
    fn rolling_one_die_gives_six_hands_alike() {
        let outcomes = ROLLS.outcomes(HoldIndex::from(&[Six, Six, Six, Six]));
        assert_eq!(outcomes.len(), 6);
        // Each in the 6^4 ways the four held can fall
        assert!(outcomes.iter().all(|o| o.ways == 1296));
    }

    #[test]
    fn a_hand_holds_each_of_its_subsets_once() {
        assert_eq!(
            ROLLS
                .holds_of(HandIndex::from(&Dice::new([One, Two, Three, Four, Six])))
                .len(),
            32
        );
        assert_eq!(
            ROLLS.holds_of(HandIndex::from(&Dice::new([Four; 5]))).len(),
            6
        );
    }

    #[test]
    fn finds_dice_in_any_order() {
        assert_eq!(
            HandIndex::from(&Dice::new([Six, One, Three, Three, Two])),
            HandIndex::from(&Dice::new([One, Two, Three, Three, Six]))
        );
        assert_eq!(ROLLS.holds[HoldIndex::from(&[Five, Two])], vec![Two, Five]);
        assert!(ROLLS.holds[HoldIndex::NOTHING].is_empty());
    }
}
