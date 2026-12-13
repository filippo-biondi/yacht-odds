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
