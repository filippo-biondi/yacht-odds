//! The dice game Yacht, by the rules of its best-known version: thirteen boxes, the upper bonus,
//! Yacht bonuses and the Joker; and a game played by them.

pub mod card;
pub mod category;
pub mod dice;
mod game;
mod log;
pub mod rules;
pub mod scoring;
pub mod turn_state;

pub use card::{ScoreCard, Totals};
pub use category::Category;
pub use dice::{Dice, Face, Held};
pub use game::{Bot, Decision, Game, GameState, Player, Refusal};
pub use log::{GameLog, RollLog, TurnLog};
pub use rules::Rules;
pub use turn_state::TurnState;
