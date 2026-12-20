//! The dice: five of them, each showing a face.

use serde::{Deserialize, Serialize};

use crate::{Category, scoring};

/// The face a die shows, numbered by its pips.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(into = "u8", try_from = "u8")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(type = "1 | 2 | 3 | 4 | 5 | 6")
)]
pub enum Face {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
}

impl Face {
    /// Every face, by its pips.
    pub const ALL: [Face; 6] = [
        Face::One,
        Face::Two,
        Face::Three,
        Face::Four,
        Face::Five,
        Face::Six,
    ];

    /// The pips on the face, which is what it scores.
    pub fn value(self) -> u16 {
        self as u16
    }
}

/// A number of pips that no face shows.
#[derive(Debug, PartialEq, Eq)]
pub struct NotAFace(pub u8);

impl std::fmt::Display for NotAFace {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "no face shows {} pips", self.0)
    }
}

impl std::error::Error for NotAFace {}

/// A face as its pips, as it's saved.
impl From<Face> for u8 {
    fn from(face: Face) -> u8 {
        face as u8
    }
}

impl TryFrom<u8> for Face {
    type Error = NotAFace;

    fn try_from(pips: u8) -> Result<Face, NotAFace> {
        Face::ALL
            .into_iter()
            .find(|face| face.value() == u16::from(pips))
            .ok_or(NotAFace(pips))
    }
}

/// How many of some dice show each face, in the faces' order: the dice, in no order.
pub type Counts = [u16; 6];

pub fn counts(faces: &[Face]) -> Counts {
    let mut counts = [0; 6];
    for face in faces {
        counts[face.value() as usize - 1] += 1;
    }
    counts
}

/// Which of the five dice are held, by their place on the table.
#[cfg_attr(feature = "web", tsify::declare)]
pub type Held = [bool; 5];

/// The five dice, in the order they lie on the table: an array of faces, which also knows how
/// many of each it holds and its longest run, worked out once for every box to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "[Face; 5]", into = "[Face; 5]")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(type = "[Face, Face, Face, Face, Face]")
)]
pub struct Dice {
    faces: [Face; 5],
    /// How many dice show each face, in the faces' order.
    counts: Counts,
    longest_run: u16,
    /// The pips of the first face of the longest run.
    run_start: u16,
    /// What the dice score in each box, by the box's place, with no Joker.
    points: [u16; 13],
    /// Whether all five show the same face.
    yacht: bool,
    /// What the dice score in each box as a Joker, by the box's place.
    joker_points: [u16; 13],
}

impl Dice {
    pub fn new(faces: [Face; 5]) -> Dice {
        let counts = counts(&faces);
        let (mut run, mut longest_run, mut run_start) = (0, 0, 0);
        for (pips, &count) in (1..).zip(&counts) {
            run = if count > 0 { run + 1 } else { 0 };
            if run > longest_run {
                (longest_run, run_start) = (run, pips + 1 - run);
            }
        }
        let mut dice = Dice {
            faces,
            counts,
            longest_run,
            run_start,
            points: [0; 13],
            yacht: counts.contains(&5),
            joker_points: [0; 13],
        };
        for category in Category::all() {
            dice.points[category.place()] = scoring::points(category, &dice);
        }
        for category in Category::all() {
            dice.joker_points[category.place()] = match category {
                Category::FullHouse => scoring::FULL_HOUSE_SCORE,
                Category::SmallStraight => scoring::SMALL_STRAIGHT_SCORE,
                Category::LargeStraight => scoring::LARGE_STRAIGHT_SCORE,
                _ => dice.score(category),
            };
        }
        dice
    }

    /// What the dice score in a box as they are, with no Joker.
    pub fn score(&self, category: Category) -> u16 {
        self.points[category.place()]
    }

    /// What the dice, a Yacht, score in a box as a Joker: full points in a lower box, even for the
    /// straights.
    pub fn joker_score(&self, category: Category) -> u16 {
        self.joker_points[category.place()]
    }

    /// How many dice show a face.
    pub fn count(&self, face: Face) -> u16 {
        self.counts[face.value() as usize - 1]
    }

    /// The most faces in a row that the dice show, such as 4 for 2 3 4 5 5: a straight's length.
    pub fn longest_run(&self) -> u16 {
        self.longest_run
    }

    /// Whether a face is in the longest run of faces in a row, as 3 is in 2 3 4 5 5.
    pub fn in_longest_run(&self, face: Face) -> bool {
        face.value() >= self.run_start && face.value() < self.run_start + self.longest_run
    }

    /// The pips of all the dice.
    pub fn sum(&self) -> u16 {
        self.iter().map(|face| face.value()).sum()
    }

    /// Which of the dice to hold to keep these faces: of the dice alike, those already held first,
    /// then from the left.
    pub fn holding(&self, faces: &[Face], held: Held) -> Held {
        let mut wanted = counts(faces);
        let mut holding = [false; 5];
        let already = (0..5).filter(|&i| held[i]);
        let others = (0..5).filter(|&i| !held[i]);
        for i in already.chain(others) {
            let wanted = &mut wanted[self[i].value() as usize - 1];
            if *wanted > 0 {
                *wanted -= 1;
                holding[i] = true;
            }
        }
        holding
    }

    /// Whether all five dice show the same face.
    pub fn is_yacht(&self) -> bool {
        self.yacht
    }
}

/// The dice read as their faces: `dice[0]`, `dice.iter()`.
impl std::ops::Deref for Dice {
    type Target = [Face; 5];

    fn deref(&self) -> &[Face; 5] {
        &self.faces
    }
}

impl From<[Face; 5]> for Dice {
    fn from(faces: [Face; 5]) -> Dice {
        Dice::new(faces)
    }
}

impl From<Dice> for [Face; 5] {
    fn from(dice: Dice) -> [Face; 5] {
        dice.faces
    }
}
