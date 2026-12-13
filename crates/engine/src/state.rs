//! What perfect play depends on in a score card, as a state: about a million of them, each
//! numbered, so that the solver can keep a value for each.

use crate::scoring::{UPPER_BONUS_THRESHOLD, YACHT_SCORE};
use crate::{Category, ScoreCard};

/// A set of boxes, such as those filled on a card: a bit for each, by the box's place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Boxes(u16);

impl Boxes {
    pub fn contains(self, category: Category) -> bool {
        self.0 & 1 << category.place() != 0
    }

    /// The set with one more box.
    #[must_use]
    pub fn with(self, category: Category) -> Boxes {
        Boxes(self.0 | 1 << category.place())
    }
}

/// A card as perfect play sees it: the boxes filled, the upper subtotal up to the bonus's 63, as
/// more doesn't count, and whether the Yacht box holds 50, which earns the Yacht bonuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct State {
    pub filled: Boxes,
    pub upper: u16,
    pub yacht_scored: bool,
}

impl State {
    /// How many states there are: each set of the 13 boxes, each subtotal from 0 to 63, with or
    /// without the Yacht scored.
    pub const COUNT: usize = (1 << 13) * 64 * 2;

    /// The state's number, from 0 to [`State::COUNT`] - 1, each its own.
    pub fn number(self) -> usize {
        (usize::from(self.filled.0) * 64 + usize::from(self.upper)) * 2
            + usize::from(self.yacht_scored)
    }
}

impl ScoreCard {
    /// The card's state.
    pub fn state(&self) -> State {
        let filled = Category::all()
            .filter(|&category| !self.is_open(category))
            .fold(Boxes::default(), Boxes::with);
        State {
            filled,
            upper: self.upper_sum().min(UPPER_BONUS_THRESHOLD),
            yacht_scored: self.get(Category::Yacht) == Some(YACHT_SCORE),
        }
    }
}
