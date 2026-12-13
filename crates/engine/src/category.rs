use serde::{Deserialize, Serialize};

use crate::dice::Face;

/// The thirteen boxes of the score card: the upper ones count a face, the lower ones score
/// patterns. Ordered as on the card, upper section first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    Upper(Face),
    ThreeOfAKind,
    FourOfAKind,
    FullHouse,
    SmallStraight,
    LargeStraight,
    Yacht,
    Chance,
}

impl Category {
    /// The lower boxes, as on the card.
    pub const LOWER: [Category; 7] = [
        Category::ThreeOfAKind,
        Category::FourOfAKind,
        Category::FullHouse,
        Category::SmallStraight,
        Category::LargeStraight,
        Category::Yacht,
        Category::Chance,
    ];

    /// Every box, as on the card: the upper box of each face, then the lower ones.
    pub const ALL: [Category; 13] = [
        Category::Upper(Face::One),
        Category::Upper(Face::Two),
        Category::Upper(Face::Three),
        Category::Upper(Face::Four),
        Category::Upper(Face::Five),
        Category::Upper(Face::Six),
        Category::ThreeOfAKind,
        Category::FourOfAKind,
        Category::FullHouse,
        Category::SmallStraight,
        Category::LargeStraight,
        Category::Yacht,
        Category::Chance,
    ];

    /// Every box, as on the card.
    pub fn all() -> impl Iterator<Item = Category> {
        Self::ALL.into_iter()
    }

    pub fn is_upper(self) -> bool {
        matches!(self, Category::Upper(_))
    }

    /// The box's place on the card, from 0 for Aces to 12 for Chance.
    pub fn place(self) -> usize {
        match self {
            Category::Upper(face) => face.value() as usize - 1,
            Category::ThreeOfAKind => 6,
            Category::FourOfAKind => 7,
            Category::FullHouse => 8,
            Category::SmallStraight => 9,
            Category::LargeStraight => 10,
            Category::Yacht => 11,
            Category::Chance => 12,
        }
    }
}
