//! Points for the score card.

use crate::Category::{self, *};
use crate::dice::{Dice, Face};

pub const UPPER_BONUS_THRESHOLD: u16 = 63;
pub const UPPER_BONUS: u16 = 35;
pub const YACHT_SCORE: u16 = 50;
pub const YACHT_BONUS: u16 = 100;
pub const FULL_HOUSE_SCORE: u16 = 25;
pub const SMALL_STRAIGHT_SCORE: u16 = 30;
pub const LARGE_STRAIGHT_SCORE: u16 = 40;

/// What the dice score in a box as they are, with no Joker: worked out when the dice are made, which
/// [`Dice::score`] keeps.
pub(crate) fn points(category: Category, dice: &Dice) -> u16 {
    let of_a_kind = |n| Face::ALL.iter().any(|&face| dice.count(face) >= n);
    let exactly = |n| Face::ALL.iter().any(|&face| dice.count(face) == n);
    match category {
        ThreeOfAKind if of_a_kind(3) => dice.sum(),
        FourOfAKind if of_a_kind(4) => dice.sum(),
        FullHouse if exactly(3) && exactly(2) => FULL_HOUSE_SCORE,
        SmallStraight if dice.longest_run() >= 4 => SMALL_STRAIGHT_SCORE,
        LargeStraight if dice.longest_run() == 5 => LARGE_STRAIGHT_SCORE,
        Yacht if of_a_kind(5) => YACHT_SCORE,
        Chance => dice.sum(),
        Upper(face) => face.value() * dice.count(face),
        _ => 0,
    }
}

/// What a Yacht scores in a lower box as a Joker: full points, even for the straights.
pub fn joker_score(category: Category, dice: &Dice) -> u16 {
    match category {
        FullHouse => FULL_HOUSE_SCORE,
        SmallStraight => SMALL_STRAIGHT_SCORE,
        LargeStraight => LARGE_STRAIGHT_SCORE,
        _ => dice.score(category),
    }
}

/// Which of the dice score in a box: all five for a Joker, none when the dice don't make the box.
pub fn scoring_dice(category: Category, dice: &Dice, joker: bool) -> [bool; 5] {
    if joker {
        return [true; 5];
    }
    let scoring = match category {
        Upper(counted) => dice.map(|face| face == counted),
        // The dice alike, not the others they score with
        ThreeOfAKind | FourOfAKind => {
            let alike = Face::ALL.into_iter().max_by_key(|&face| dice.count(face));
            dice.map(|face| Some(face) == alike)
        }
        // The first die of each face in the run, not one that repeats it
        SmallStraight | LargeStraight => {
            std::array::from_fn(|i| dice.in_longest_run(dice[i]) && !dice[..i].contains(&dice[i]))
        }
        // The three alike and the two alike: five alike are a Yacht, not a full house
        FullHouse => dice.map(|face| matches!(dice.count(face), 2 | 3)),
        Yacht => dice.map(|face| face == dice[0]),
        Chance => [true; 5],
    };
    // Fewer than the box needs: the dice don't make it
    let needed = match category {
        Upper(_) => 1,
        ThreeOfAKind => 3,
        FourOfAKind | SmallStraight => 4,
        FullHouse | LargeStraight | Yacht | Chance => 5,
    };
    if scoring.iter().filter(|&&scores| scores).count() < needed {
        [false; 5]
    } else {
        scoring
    }
}
