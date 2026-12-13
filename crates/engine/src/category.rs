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

    /// Every box, as on the card.
    pub fn all() -> impl Iterator<Item = Category> {
        Face::ALL
            .map(Category::Upper)
            .into_iter()
            .chain(Self::LOWER)
    }

    pub fn is_upper(self) -> bool {
        matches!(self, Category::Upper(_))
    }
}
