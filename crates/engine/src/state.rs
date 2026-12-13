//! What perfect play depends on in a score card, as a state: about a million of them, each
//! numbered, so that the solver can keep a value for each.

use crate::scoring::{self, UPPER_BONUS, UPPER_BONUS_THRESHOLD, YACHT_BONUS, YACHT_SCORE};
use crate::{Category, Choice, Dice, ScoreCard};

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

impl State {
    pub fn is_open(self, category: Category) -> bool {
        !self.filled.contains(category)
    }

    /// Whether these dice are a Joker: a Yacht once the Yacht box is filled, with 50 or 0.
    pub fn is_joker(self, dice: &Dice) -> bool {
        dice.is_yacht() && !self.is_open(Category::Yacht)
    }

    /// The boxes the dice may go in, and their points: a Joker's at full points in a lower box,
    /// and for zero in another face's upper box.
    pub fn choices(self, dice: &Dice) -> Vec<Choice> {
        let joker = self.is_joker(dice);
        let choice = |category| Choice {
            category,
            points: if joker {
                scoring::joker_score(category, dice)
            } else {
                scoring::score(category, dice)
            },
            yacht_bonus: joker && self.yacht_scored,
        };
        self.allowed(dice).into_iter().map(choice).collect()
    }

    /// The open boxes the dice may go in. A Joker must go in its upper box if open; else in an
    /// open lower box; else in an open upper box.
    fn allowed(self, dice: &Dice) -> Vec<Category> {
        let open: Vec<Category> = Category::all()
            .filter(|&category| self.is_open(category))
            .collect();
        if !self.is_joker(dice) {
            return open;
        }
        let upper = Category::Upper(dice[0]);
        if self.is_open(upper) {
            return vec![upper];
        }
        let lower: Vec<Category> = open
            .iter()
            .copied()
            .filter(|category| !category.is_upper())
            .collect();
        // With no lower box open, every open box is an upper one
        if lower.is_empty() { open } else { lower }
    }

    /// The state a choice leads to, and the points it adds to the card: its own, a Yacht bonus,
    /// and the upper bonus if it completes it.
    pub fn after(self, choice: Choice) -> (State, u16) {
        let mut next = State {
            filled: self.filled.with(choice.category),
            ..self
        };
        let mut gain = choice.points + u16::from(choice.yacht_bonus) * YACHT_BONUS;
        if choice.category.is_upper() {
            next.upper = (self.upper + choice.points).min(UPPER_BONUS_THRESHOLD);
            if self.upper < UPPER_BONUS_THRESHOLD && next.upper == UPPER_BONUS_THRESHOLD {
                gain += UPPER_BONUS;
            }
        }
        if choice.category == Category::Yacht && choice.points == YACHT_SCORE {
            next.yacht_scored = true;
        }
        (next, gain)
    }
}
