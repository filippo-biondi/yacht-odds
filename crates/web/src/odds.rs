//! The odds of each open box of the card at hand: how likely it's made this turn, playing for it
//! alone.

use engine::odds::BoxOdds;
use engine::{Category, HoldIndex, TurnState};
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::WebGame;

#[wasm_bindgen(js_class = Game)]
impl WebGame {
    /// Each open box's chance of being made this turn, in the card's order, as plain objects:
    /// `{ category, chanceHolding, bestChance, atLeast }`. With all five dice held, rolling none,
    /// whether the dice make each box as they are.
    #[wasm_bindgen(js_name = boxOdds)]
    pub fn box_odds(&self) -> Result<JsValue, JsError> {
        let card = &self.current().card;
        let odds = BoxOdds::new(card);
        let state = self.turn();
        let (state, held) = match self.hold() {
            Some(held) => (state, held),
            // Holding all five is rolling none: the dice as they are
            None => {
                let as_they_are = match state {
                    TurnState::Rolled { dice, .. } => TurnState::Rolled {
                        dice,
                        rolls_left: 0,
                    },
                    TurnState::Start => TurnState::Start,
                };
                (as_they_are, HoldIndex::NOTHING)
            }
        };
        let open = Category::all().filter(|&category| card.is_open(category));
        let chances: Vec<_> = open
            .map(|category| odds.chance(category, &state, held))
            .collect();
        let plain = serde_wasm_bindgen::Serializer::json_compatible();
        Ok(chances.serialize(&plain)?)
    }
}
