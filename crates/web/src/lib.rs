//! The engine as the browser calls it, through WebAssembly: what the app needs, in shapes
//! TypeScript takes.

mod game;

pub use game::WebGame;

use engine::ScoreCard;
use engine::solver::StateValues;
use wasm_bindgen::prelude::*;

/// Perfect play's values, loaded from the bytes the `solve` program writes.
#[wasm_bindgen]
pub struct Values(StateValues);

#[wasm_bindgen]
impl Values {
    /// The values from the bytes of `values.bin`.
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<Values, JsError> {
        let values = StateValues::from_bytes(bytes);
        values
            .map(Values)
            .ok_or_else(|| JsError::new("these bytes aren't perfect play's values"))
    }

    /// The final score perfect play expects from the start of a game: what an empty card is worth.
    #[wasm_bindgen(js_name = expectedGame)]
    pub fn expected_game(&self) -> f64 {
        self.0.get(ScoreCard::default().state())
    }
}
