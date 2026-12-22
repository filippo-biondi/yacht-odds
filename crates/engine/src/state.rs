//! What perfect play depends on in a score card, as a state: about a million of them, each
//! numbered, so that the solver can keep a value for each.

use game::scoring::{UPPER_BONUS, UPPER_BONUS_THRESHOLD, YACHT_BONUS, YACHT_SCORE};
use game::{Category, Dice, Face, Rules, ScoreCard};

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

    /// How many boxes are in the set.
    pub fn count(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Every set of the 13 boxes, from none to all.
    pub fn every() -> impl Iterator<Item = Boxes> {
        (0..1 << 13).map(Boxes)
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

    /// A card's state.
    pub fn of(card: &ScoreCard) -> State {
        let filled = Category::all()
            .filter(|&category| !card.is_open(category))
            .fold(Boxes::default(), Boxes::with);
        State {
            filled,
            upper: card.upper_sum().min(UPPER_BONUS_THRESHOLD),
            yacht_scored: card.get(Category::Yacht) == Some(YACHT_SCORE),
        }
    }

    /// Whether the upper bonus is won.
    pub fn bonus_won(self) -> bool {
        self.upper == UPPER_BONUS_THRESHOLD
    }

    /// Whether the upper bonus is won, or can still be, with five of the face of each upper box open.
    pub fn bonus_in_reach(self) -> bool {
        let open = Face::ALL
            .into_iter()
            .filter(|&face| self.is_open(Category::Upper(face)));
        let most: u16 = open.map(|face| 5 * face.value()).sum();
        self.upper + most >= UPPER_BONUS_THRESHOLD
    }

    /// The state's number, from 0 to [`State::COUNT`] - 1, each its own.
    pub fn number(self) -> usize {
        (usize::from(self.filled.0) * 64 + usize::from(self.upper)) * 2
            + usize::from(self.yacht_scored)
    }

    /// The state of a number.
    pub(crate) fn numbered(number: usize) -> State {
        State {
            filled: Boxes((number / (64 * 2)) as u16),
            upper: (number / 2 % 64) as u16,
            yacht_scored: number % 2 == 1,
        }
    }

    /// The state scoring the dice in a box leads to, one they may go in, and the points it adds to
    /// the card: theirs, a Yacht bonus, and the upper bonus if it completes it.
    pub fn score(self, dice: &Dice, category: Category) -> (State, u16) {
        let points = self.points(dice, category);
        let mut next = State {
            filled: self.filled.with(category),
            ..self
        };
        let mut gain = points + u16::from(self.earns_yacht_bonus(dice)) * YACHT_BONUS;
        if category.is_upper() {
            next.upper = (self.upper + points).min(UPPER_BONUS_THRESHOLD);
            if self.upper < UPPER_BONUS_THRESHOLD && next.upper == UPPER_BONUS_THRESHOLD {
                gain += UPPER_BONUS;
            }
        }
        if category == Category::Yacht && points == YACHT_SCORE {
            next.yacht_scored = true;
        }
        (next, gain)
    }

    /// Every state a turn is played in, by how many boxes are filled, 0 to 12: a full card has no
    /// turn left. The upper subtotal goes up to what the upper boxes filled can hold, five dice of
    /// their face each, and a Yacht can be scored only once its box is filled.
    pub fn by_filled() -> Vec<Vec<State>> {
        let mut layers = vec![Vec::new(); 13];
        for filled in Boxes::every().filter(|boxes| boxes.count() < 13) {
            let upper_faces = Face::ALL
                .into_iter()
                .filter(|&face| filled.contains(Category::Upper(face)));
            let most = upper_faces
                .map(|face| 5 * face.value())
                .sum::<u16>()
                .min(UPPER_BONUS_THRESHOLD);
            let yacht = if filled.contains(Category::Yacht) {
                vec![false, true]
            } else {
                vec![false]
            };
            for upper in 0..=most {
                for &yacht_scored in &yacht {
                    layers[filled.count()].push(State {
                        filled,
                        upper,
                        yacht_scored,
                    });
                }
            }
        }
        layers
    }
}

/// Solves some states, none of which needs another's result, on all cores: the results in the
/// states' order.
pub(crate) fn solve_each<T: Send>(states: &[State], solve: impl Fn(State) -> T + Sync) -> Vec<T> {
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        states.par_iter().map(|&state| solve(state)).collect()
    }
    #[cfg(not(feature = "parallel"))]
    states.iter().map(|&state| solve(state)).collect()
}

impl Rules for State {
    fn is_open(&self, category: Category) -> bool {
        !self.filled.contains(category)
    }

    fn yacht_scored(&self) -> bool {
        self.yacht_scored
    }
}
