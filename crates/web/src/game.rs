//! A game, as the app plays it: its moves, and what it's at as a plain object, to show and to save.

use engine::game::{Game, GameState, Player};
use engine::{Category, Face};
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::Values;

/// A game in play, its dice rolled at random.
#[wasm_bindgen(js_name = Game)]
pub struct WebGame {
    pub(crate) game: Game<'static>,
}

/// The game itself, as the rest of the crate reads it.
impl std::ops::Deref for WebGame {
    type Target = Game<'static>;

    fn deref(&self) -> &Game<'static> {
        &self.game
    }
}

#[wasm_bindgen(js_class = Game)]
impl WebGame {
    /// A new game of these players, the first to play first: `[{ name, bot }]`, `bot` being
    /// `"easy"`, `"medium"`, `"optimal"`, or `null` for a person.
    #[wasm_bindgen(constructor)]
    pub fn new(players: JsValue) -> Result<WebGame, JsError> {
        let players: Vec<Player> = serde_wasm_bindgen::from_value(players)?;
        Ok(WebGame {
            game: Game::new(players, random_face),
        })
    }

    /// A game picked up where it was, from what `state()` gave.
    pub fn resume(state: JsValue) -> Result<WebGame, JsError> {
        let state: GameState = serde_wasm_bindgen::from_value(state)?;
        Ok(WebGame {
            game: Game::resume(state, random_face),
        })
    }

    /// What the game is at, as a plain object, to show it and to save it.
    pub fn state(&self) -> Result<JsValue, JsError> {
        plain(self.game.state())
    }

    /// Whether every card is full.
    #[wasm_bindgen(js_name = isOver)]
    pub fn is_over(&self) -> bool {
        self.game.is_over()
    }

    /// Holds a die, or lets it go, by its place on the table, 0 to 4.
    pub fn toggle(&mut self, die: usize) -> Result<(), JsError> {
        Ok(self.game.toggle(die)?)
    }

    /// Rolls the dice not held.
    pub fn roll(&mut self) -> Result<(), JsError> {
        Ok(self.game.roll()?)
    }

    /// Scores the dice in a box, by its name, such as `"fullHouse"`, and passes the turn on.
    pub fn score(&mut self, category: String) -> Result<(), JsError> {
        let category = Category::try_from(category)?;
        Ok(self.game.score(category)?)
    }

    /// Plays the next move of the bot whose turn it is, by perfect play's values: holding dice and
    /// rolling the others, or scoring them. An error on a person's turn.
    #[wasm_bindgen(js_name = playBot)]
    pub fn play_bot(&mut self, values: &Values) -> Result<(), JsError> {
        Ok(self.game.play_bot(values, js_sys::Math::random)?)
    }

    /// Each box the dice on the table may go in, with what they score there: `{ box: { points,
    /// yachtBonus } }`.
    pub fn choices(&self) -> Result<JsValue, JsError> {
        plain(&self.game.choices())
    }

    /// Perfect play's advice for the turn at hand: `{ expected, expectedHolding, bestHold,
    /// shouldStop, choices, aims }`.
    pub fn advice(&self, values: &Values) -> Result<JsValue, JsError> {
        plain(&self.game.advice(values)?)
    }

    /// Each open box's chance of being made this turn, in the card's order: `[{ category,
    /// chanceHolding, bestChance, atLeast }]`.
    #[wasm_bindgen(js_name = boxOdds)]
    pub fn box_odds(&self) -> Result<JsValue, JsError> {
        plain(&self.game.box_odds())
    }
}

/// Something of the engine's as a plain object, as JavaScript reads it.
fn plain(value: &impl Serialize) -> Result<JsValue, JsError> {
    let plain = serde_wasm_bindgen::Serializer::json_compatible();
    Ok(value.serialize(&plain)?)
}

/// A face at random, as a die shows.
fn random_face() -> Face {
    Face::ALL[((js_sys::Math::random() * 6.0) as usize).min(5)]
}
