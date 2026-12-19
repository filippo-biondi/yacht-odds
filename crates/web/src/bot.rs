//! Bots at the table: each move a bot makes, played for it.

use wasm_bindgen::prelude::*;

use crate::{Values, WebGame};

#[wasm_bindgen(js_class = Game)]
impl WebGame {
    /// Plays the next move of the bot whose turn it is, by perfect play's values: holding dice and
    /// rolling the others, or scoring them. An error on a person's turn.
    #[wasm_bindgen(js_name = playBot)]
    pub fn play_bot(&mut self, values: &Values) -> Result<(), JsError> {
        Ok(self.game.play_bot(values, js_sys::Math::random)?)
    }
}
