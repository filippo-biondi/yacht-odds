//! The dice game Yacht, by the rules of its best-known version: thirteen boxes, the upper bonus,
//! Yacht bonuses and the Joker.

pub mod advice;
pub mod analysis;
pub mod bot;
pub mod card;
pub mod category;
pub mod dice;
pub mod game;
mod numbered;
pub mod odds;
mod play;
pub mod review;
pub mod rolls;
pub mod scoring;
pub mod solver;
pub mod state;
pub mod turn_state;

pub use card::{Choice, ScoreCard};
pub use category::Category;
pub use dice::{Dice, Face};
pub use numbered::HoldIndex;
pub use turn_state::TurnState;
