//! The hands, the holds and the states by number, and tables of one thing for each, which only the right kind
//! of number reads: a hold's number can't stand for a hand's.

use std::ops::{Index, IndexMut};

use game::Face;
use serde::{Deserialize, Serialize};

use crate::state::State;

/// How many hands there are: the sets of five faces, in no order.
pub const HANDS: usize = 252;

/// How many holds there are: the sets of none to four faces, in no order. Holding all five is
/// rolling none, which is scoring the dice as they are.
pub const HOLDS: usize = 210;

/// A kind of number that tells apart the things of a set, such as the hands.
pub trait Number: Copy {
    /// How many things there are.
    const COUNT: usize;

    /// An array of one thing for each, `[T; COUNT]`: Rust can't yet make it from `COUNT` in
    /// generic code, so each kind of number names its own. Or on the heap, where there are many.
    type Array<T>: AsRef<[T]> + AsMut<[T]>;

    /// The array of what a function gives for each place, from 0.
    fn array<T>(thing: impl FnMut(usize) -> T) -> Self::Array<T>;

    /// The number of the thing at this place, from 0.
    fn at(place: usize) -> Self;

    /// The thing's place, from 0.
    fn place(self) -> usize;

    /// The number of every thing of the set, in order.
    fn all() -> impl Iterator<Item = Self> {
        (0..Self::COUNT).map(Self::at)
    }
}

/// A hand's number: its place among the 252 hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HandIndex(usize);

/// Dice held to roll the others, none to four of them, as holding all five is rolling none: the
/// hold's number, its place among the 210 holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "Vec<Face>", into = "Vec<Face>")]
pub struct HoldIndex(usize);

impl Number for HandIndex {
    const COUNT: usize = HANDS;
    type Array<T> = [T; HANDS];

    fn array<T>(thing: impl FnMut(usize) -> T) -> [T; HANDS] {
        std::array::from_fn(thing)
    }

    fn at(place: usize) -> HandIndex {
        HandIndex(place)
    }

    fn place(self) -> usize {
        self.0
    }
}

impl Number for State {
    const COUNT: usize = State::COUNT;
    // A million things are too many for the stack
    type Array<T> = Box<[T]>;

    fn array<T>(thing: impl FnMut(usize) -> T) -> Box<[T]> {
        (0..State::COUNT).map(thing).collect()
    }

    fn at(place: usize) -> State {
        State::numbered(place)
    }

    fn place(self) -> usize {
        self.number()
    }
}

impl HoldIndex {
    /// Holding no dice, to roll all five: the first hold, as smaller holds come first.
    pub const NOTHING: HoldIndex = HoldIndex(0);
}

impl Number for HoldIndex {
    const COUNT: usize = HOLDS;
    type Array<T> = [T; HOLDS];

    fn array<T>(thing: impl FnMut(usize) -> T) -> [T; HOLDS] {
        std::array::from_fn(thing)
    }

    fn at(place: usize) -> HoldIndex {
        HoldIndex(place)
    }

    fn place(self) -> usize {
        self.0
    }
}

/// One thing for each of a set, such as each hand, read by the set's kind of number.
pub struct Table<N: Number, T> {
    things: N::Array<T>,
}

/// One thing for each hand, by the hand's number.
pub type ByHand<T> = Table<HandIndex, T>;

/// One thing for each hold, by the hold's number.
pub type ByHold<T> = Table<HoldIndex, T>;

/// One thing for each state, by the state's number.
pub type ByState<T> = Table<State, T>;

impl<N: Number, T> Table<N, T> {
    /// The table of these things, in their numbers' order.
    pub fn new(things: N::Array<T>) -> Self {
        Table { things }
    }

    /// The table of what a function gives for each number.
    pub fn from_fn(mut thing: impl FnMut(N) -> T) -> Self {
        Table::new(N::array(|place| thing(N::at(place))))
    }

    /// The table of the same thing for each number.
    pub fn filled(thing: T) -> Self
    where
        T: Copy,
    {
        Table::new(N::array(|_| thing))
    }

    /// The table of what a function gives for each thing.
    pub fn map<U>(&self, mut thing: impl FnMut(&T) -> U) -> Table<N, U> {
        Table::from_fn(|number| thing(&self[number]))
    }

    /// The things, in their numbers' order.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.things.as_ref().iter()
    }

    /// The things with their numbers.
    pub fn numbered(&self) -> impl Iterator<Item = (N, &T)> {
        N::all().zip(self.things.as_ref())
    }

    /// The things with their numbers, to change them.
    pub fn numbered_mut(&mut self) -> impl Iterator<Item = (N, &mut T)> {
        N::all().zip(self.things.as_mut())
    }
}

impl<N: Number, T> Clone for Table<N, T>
where
    N::Array<T>: Clone,
{
    fn clone(&self) -> Self {
        Table::new(self.things.clone())
    }
}

impl<N: Number, T> Copy for Table<N, T> where N::Array<T>: Copy {}

impl<N: Number, T> Index<N> for Table<N, T> {
    type Output = T;

    fn index(&self, number: N) -> &T {
        &self.things.as_ref()[number.place()]
    }
}

impl<N: Number, T> IndexMut<N> for Table<N, T> {
    fn index_mut(&mut self, number: N) -> &mut T {
        &mut self.things.as_mut()[number.place()]
    }
}

impl<'a, N: Number, T> IntoIterator for &'a Table<N, T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
