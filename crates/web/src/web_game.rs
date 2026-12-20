//! A game, as the app plays it: its moves, and what it's at as a plain object, to show and to save.

use engine::advice::{advice, box_odds};
use engine::review::review;
use game::{Category, Face, Game, GameState, Player};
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

    /// Rolls the dice not held, those held by their place on the table: `[true, false, ...]`, all
    /// false before the first roll.
    pub fn roll(&mut self, held: JsValue) -> Result<(), JsError> {
        Ok(self.game.roll(dice_held(held)?)?)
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
        Ok(bot::play(&mut self.game, values, js_sys::Math::random)?)
    }

    /// Each box the dice on the table may go in, with the points they score there: `{ box: points }`.
    pub fn choices(&self) -> Result<JsValue, JsError> {
        plain(&self.game.choices())
    }

    /// Perfect play's advice for the turn at hand, holding these dice by their place: `{ expected,
    /// expectedHolding, best, aims }`, `best` being `{ roll: { held } }` or `{ score: box }`.
    pub fn advice(&self, held: JsValue, values: &Values) -> Result<JsValue, JsError> {
        plain(&advice(&self.game, dice_held(held)?, values)?)
    }

    /// Each open box's chance of being made this turn, holding these dice by their place, in the
    /// card's order: `[{ category, chanceHolding, bestChance, atLeast }]`.
    #[wasm_bindgen(js_name = boxOdds)]
    pub fn box_odds(&self, held: JsValue) -> Result<JsValue, JsError> {
        plain(&box_odds(&self.game, dice_held(held)?))
    }

    /// Each turn so far gone over, in order, the one in play last as far as it went, by perfect
    /// play's values: `[{ player, rolls: [{ held, best, givenAway, luck }], end }]`, `end` being
    /// `{ category, best, choiceGivenAway, luck }` once the turn is scored, else `null`.
    pub fn review(&self, values: &Values) -> Result<JsValue, JsError> {
        plain(&review(&self.game, values))
    }
}

/// Something of the game's or the engine's as a plain object, as JavaScript reads it.
fn plain(value: &impl Serialize) -> Result<JsValue, JsError> {
    let plain = serde_wasm_bindgen::Serializer::json_compatible();
    Ok(value.serialize(&plain)?)
}

/// The dice held, by their place on the table, from five booleans.
fn dice_held(held: JsValue) -> Result<[bool; 5], JsError> {
    Ok(serde_wasm_bindgen::from_value(held)?)
}

/// A face at random, as a die shows.
fn random_face() -> Face {
    Face::ALL[((js_sys::Math::random() * 6.0) as usize).min(5)]
}
