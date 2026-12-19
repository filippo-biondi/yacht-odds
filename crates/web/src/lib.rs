//! The engine as the browser calls it, through WebAssembly: what the app needs, in shapes
//! TypeScript takes.

mod advice;
mod bot;
mod game;
mod odds;

pub use game::WebGame;

use engine::ScoreCard;
use engine::solver::StateValues;
use wasm_bindgen::prelude::*;

/// Perfect play's values, loaded from the bytes the `solve` program writes.
#[wasm_bindgen]
pub struct Values {
    values: StateValues,
}

/// The values themselves, as the rest of the crate reads them.
impl std::ops::Deref for Values {
    type Target = StateValues;

    fn deref(&self) -> &StateValues {
        &self.values
    }
}

#[wasm_bindgen]
impl Values {
    /// The values from the bytes of `values.bin`.
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<Values, JsError> {
        let values = StateValues::from_bytes(bytes);
        values
            .map(|values| Values { values })
            .ok_or_else(|| JsError::new("these bytes aren't perfect play's values"))
    }

    /// The final score perfect play expects from the start of a game: what an empty card is worth.
    #[wasm_bindgen(js_name = expectedGame)]
    pub fn expected_game(&self) -> f64 {
        self.values.get(ScoreCard::default().state())
    }
}
