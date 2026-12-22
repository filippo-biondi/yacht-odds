//! The odds of Yacht and perfect play: the values of every card, what a turn's dice, holds and
//! choices are worth by them, the odds of each box, and a game's advice and review.

pub mod advice;
pub mod analysis;
pub mod endings;
mod numbered;
pub mod odds;
mod play;
pub mod review;
pub mod rolls;
pub mod solver;
pub mod state;

pub use numbered::HoldIndex;
