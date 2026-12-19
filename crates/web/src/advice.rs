//! Advice for the turn at hand: what perfect play expects from it, the best hold and choice, and
//! what each box is worth and how likely the turn ends in it.

use std::collections::BTreeMap;

use engine::analysis::Analysis;
use engine::game::Refusal;
use engine::odds::Chance;
use engine::{Category, Choice, TurnState};
use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::{Values, WebGame};

/// Where the turn is, as perfect play sees it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Advice {
    /// The final score expected from here, playing perfectly.
    expected: f64,
    /// The final score expected holding the dice held now: none when all five are, which is
    /// rolling none.
    expected_holding: Option<f64>,
    /// Which dice to hold for the next roll, by their place, those held now first: none before
    /// the first roll or after the last.
    best_hold: Option<[bool; 5]>,
    /// Whether scoring now is worth as much as rolling again, or more.
    should_stop: bool,
    /// Each box the dice may go in, with what they score there and the final score expected
    /// after it: none before the first roll.
    choices: BTreeMap<Category, ChoiceWorth>,
    /// Each box perfect play may end the turn in, with its chance.
    aims: BTreeMap<Category, Chance>,
}

/// What the dice score in a box, a Yacht bonus with it or not, and the final score expected after.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChoiceWorth {
    points: u16,
    yacht_bonus: bool,
    expected: f64,
}

#[wasm_bindgen]
impl Values {
    /// Advice for the turn at hand in a game, as a plain object: `{ expected, expectedHolding,
    /// bestHold, shouldStop, choices, aims }`.
    pub fn advice(&self, game: &WebGame) -> Result<JsValue, JsError> {
        // A full card has nothing to analyse
        if game.is_over() {
            return Err(Refusal::Over.into());
        }
        let analysis = Analysis::new(self, &game.current().card);
        let state = game.turn();
        let (best_hold, choices) = match state {
            TurnState::Start => (None, BTreeMap::new()),
            TurnState::Rolled { dice, .. } => {
                let best_hold = analysis.best_hold(&state);
                let worth = |choice: Choice| ChoiceWorth {
                    points: choice.points,
                    yacht_bonus: choice.yacht_bonus,
                    expected: analysis.expected_after(choice),
                };
                let choices = analysis.choices(&dice);
                (
                    best_hold.map(|hold| dice.holding(hold.faces(), game.held())),
                    choices
                        .map(|choice| (choice.category, worth(choice)))
                        .collect(),
                )
            }
        };
        let advice = Advice {
            expected: analysis.expected(&state),
            expected_holding: game
                .hold()
                .map(|held| analysis.expected_holding(&state, held)),
            best_hold,
            should_stop: analysis.should_stop(&state),
            choices,
            aims: analysis.aims(&state),
        };
        let plain = serde_wasm_bindgen::Serializer::json_compatible();
        Ok(advice.serialize(&plain)?)
    }
}
