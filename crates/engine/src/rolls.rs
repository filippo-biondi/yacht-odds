//! Every hand of five dice and every set of dice that can be held, with the chances of each roll.
//! Order doesn't matter to scoring, so the 252 hands stand for the 7,776 ordered rolls.

use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::sync::LazyLock;

use game::dice::{Counts, counts};
use game::{Dice, Face, TurnState};

use crate::numbered::{ByHand, ByHold, HandIndex, HoldIndex};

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
    /// The 210 sets of dice that can be held to roll the others, none to four, each sorted.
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
            sorted_sets(0..=4, ANY)
                .collect::<Vec<_>>()
                .try_into()
                .expect("210 holds"),
        );
        let hands = ByHand::new(
            sorted_sets(5..=5, ANY)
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
        let sets = sorted_sets(rolled..=rolled, ANY);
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

    /// The different holds a hand can make, from none of its dice to four of them, in the order
    /// they're numbered: smaller ones first.
    fn subsets(&self, hand: &Dice) -> Vec<HoldIndex> {
        let held = sorted_sets(0..=4, counts(&hand[..]));
        held.map(|held| self.hold(&held)).collect()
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

impl HoldIndex {
    /// These dice held, in any order: none for five or more, as holding all five is rolling none.
    pub fn new(faces: &[Face]) -> Option<HoldIndex> {
        (faces.len() < 5).then(|| ROLLS.hold(faces))
    }

    /// The dice held among these, by their place on the table: none if all five are.
    pub fn of_dice(dice: &Dice, held: [bool; 5]) -> Option<HoldIndex> {
        let faces: Vec<Face> = (0..5)
            .filter(|&die| held[die])
            .map(|die| dice[die])
            .collect();
        HoldIndex::new(&faces)
    }

    /// The dice held where a turn is, by their place on the table: nothing before the first roll,
    /// and none when all five are.
    pub fn of_turn(state: &TurnState, held: [bool; 5]) -> Option<HoldIndex> {
        match state {
            TurnState::Start => Some(HoldIndex::NOTHING),
            TurnState::Rolled { dice, .. } => HoldIndex::of_dice(dice, held),
        }
    }

    /// The faces held, sorted.
    pub fn faces(self) -> &'static [Face] {
        &ROLLS.holds[self]
    }
}

/// More dice held than a hold can have, so many: four at most, as holding all five is rolling none.
#[derive(Debug, PartialEq, Eq)]
pub struct TooManyHeld(pub usize);

impl std::fmt::Display for TooManyHeld {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        let held = self.0;
        write!(formatter, "{held} dice held: a hold has four at most")
    }
}

impl std::error::Error for TooManyHeld {}

/// A hold as its faces, as it's saved.
impl TryFrom<Vec<Face>> for HoldIndex {
    type Error = TooManyHeld;

    fn try_from(faces: Vec<Face>) -> Result<HoldIndex, TooManyHeld> {
        HoldIndex::new(&faces).ok_or(TooManyHeld(faces.len()))
    }
}

impl From<HoldIndex> for Vec<Face> {
    fn from(hold: HoldIndex) -> Vec<Face> {
        hold.faces().to_vec()
    }
}

/// As many of each face as five dice can have: no limit to the sets of them.
const ANY: Counts = [5; 6];

/// Every sorted set of faces of the sizes given, smaller sets first, with no more of each face than
/// `available` has.
fn sorted_sets(sizes: RangeInclusive<usize>, available: Counts) -> impl Iterator<Item = Vec<Face>> {
    sizes.flat_map(move |size| sorted_from(Face::One, size, available))
}

/// Every sorted set of `size` faces, none lower than `lowest` and no more of each than `available`
/// has: counting with digits that never go below the one on their left, as 111, 112, ..., 116,
/// 122, 123, ..., 666.
fn sorted_from(lowest: Face, size: usize, available: Counts) -> Vec<Vec<Face>> {
    if size == 0 {
        return vec![Vec::new()];
    }
    let place = |face: Face| face.value() as usize - 1;
    let starting = |first: Face| {
        let mut left = available;
        left[place(first)] -= 1;
        let rest = sorted_from(first, size - 1, left);
        rest.into_iter()
            .map(move |rest| [vec![first], rest].concat())
    };
    Face::ALL
        .into_iter()
        .filter(|&face| face >= lowest && available[place(face)] > 0)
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
    use game::Face::*;

    #[test]
    fn counts_hands_and_holds() {
        assert_eq!(ROLLS.hands.iter().len(), 252);
        assert_eq!(ROLLS.holds.iter().len(), 210);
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
        let outcomes =
            ROLLS.outcomes(HoldIndex::new(&[Six, Six, Six, Six]).expect("four dice at most"));
        assert_eq!(outcomes.len(), 6);
        // Each in the 6^4 ways the four held can fall
        assert!(outcomes.iter().all(|o| o.ways == 1296));
    }

    #[test]
    fn a_hand_holds_each_of_its_subsets_but_all_five_once() {
        assert_eq!(
            ROLLS
                .holds_of(HandIndex::from(&Dice::new([One, Two, Three, Four, Six])))
                .len(),
            31
        );
        assert_eq!(
            ROLLS.holds_of(HandIndex::from(&Dice::new([Four; 5]))).len(),
            5
        );
    }

    #[test]
    fn holding_all_five_is_rolling_none() {
        assert_eq!(HoldIndex::new(&[Six; 5]), None);
        assert_eq!(
            HoldIndex::new(&[Five, Two]).map(HoldIndex::faces),
            Some(&[Two, Five][..])
        );
    }

    #[test]
    fn finds_dice_in_any_order() {
        assert_eq!(
            HandIndex::from(&Dice::new([Six, One, Three, Three, Two])),
            HandIndex::from(&Dice::new([One, Two, Three, Three, Six]))
        );
        assert_eq!(
            ROLLS.holds[HoldIndex::new(&[Five, Two]).expect("four dice at most")],
            vec![Two, Five]
        );
        assert!(ROLLS.holds[HoldIndex::NOTHING].is_empty());
    }
}
