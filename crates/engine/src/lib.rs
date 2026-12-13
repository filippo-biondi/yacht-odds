//! The dice game Yacht, by the rules of its best-known version: thirteen boxes, the upper bonus,
//! Yacht bonuses and the Joker.

pub mod category;
pub mod dice;
pub mod scoring;

pub use category::Category;
pub use dice::{Dice, Face};
