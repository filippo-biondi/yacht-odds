use serde::{Deserialize, Serialize};

use crate::dice::Face;

/// The thirteen boxes of the score card: the upper ones count a face, the lower ones score
/// patterns. Ordered as on the card, upper section first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(into = "&'static str", try_from = "String")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(
        type = "\"ones\" | \"twos\" | \"threes\" | \"fours\" | \"fives\" | \"sixes\" | \"threeOfAKind\" | \"fourOfAKind\" | \"fullHouse\" | \"smallStraight\" | \"largeStraight\" | \"yacht\" | \"chance\""
    )
)]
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

/// Each box's name, as it's saved, by the box's place.
const NAMES: [&str; 13] = [
    "ones",
    "twos",
    "threes",
    "fours",
    "fives",
    "sixes",
    "threeOfAKind",
    "fourOfAKind",
    "fullHouse",
    "smallStraight",
    "largeStraight",
    "yacht",
    "chance",
];

/// A name that no box has.
#[derive(Debug, PartialEq, Eq)]
pub struct NotABox(pub String);

impl std::fmt::Display for NotABox {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        let name = &self.0;
        write!(formatter, "no box is called {name}")
    }
}

impl std::error::Error for NotABox {}

/// A box as its name, as it's saved: a string, so that it can name a box in a saved card.
impl From<Category> for &'static str {
    fn from(category: Category) -> &'static str {
        NAMES[category.place()]
    }
}

impl TryFrom<String> for Category {
    type Error = NotABox;

    fn try_from(name: String) -> Result<Category, NotABox> {
        let named = |&category: &Category| <&str>::from(category) == name;
        Category::all().find(named).ok_or(NotABox(name))
    }
}
