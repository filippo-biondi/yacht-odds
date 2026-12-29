//! A game, as the app plays it: its moves, where it is and what has happened, to show and to save,
//! typed as the game's and the engine's own types.

use std::collections::BTreeMap;

use engine::HoldIndex;
use engine::advice::{Advice, BonusOdds, advice, bonus_odds, box_odds, valued};
use engine::analysis::{Analysis, Luck, ValuedDecision};
use engine::review::{TurnReview, review};
use game::{
    Bot, Category, Decision, Dice, Face, Game, GameLog, GameState, Held, Player, ScoreCard, Totals,
    TurnState,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tsify::{Ts, Tsify};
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
    /// A new game of these players, the first to play first.
    #[wasm_bindgen(constructor)]
    pub fn new(players: Vec<Ts<Player>>) -> Result<WebGame, JsError> {
        Ok(WebGame {
            game: Game::new(from_each(players)?, random_face),
        })
    }

    /// A new game whose dice show these faces, one after another, and only then others at random:
    /// for a turn known beforehand.
    #[wasm_bindgen(js_name = withFaces)]
    pub fn with_faces(players: Vec<Ts<Player>>, faces: Vec<Ts<Face>>) -> Result<WebGame, JsError> {
        let mut faces = from_each(faces)?.into_iter();
        Ok(WebGame {
            game: Game::new(from_each(players)?, move || {
                faces.next().unwrap_or_else(random_face)
            }),
        })
    }

    /// A game picked up where it was, from what `state()` and `log()` gave.
    pub fn resume(state: Ts<GameState>, log: Ts<GameLog>) -> Result<WebGame, JsError> {
        Ok(WebGame {
            game: Game::resume(state.to_rust()?, log.to_rust()?, random_face),
        })
    }

    /// Where the game is, to show it and to save it.
    pub fn state(&self) -> Result<Ts<GameState>, JsError> {
        Ok(self.game.state().into_ts()?)
    }

    /// What has happened so far, to save it.
    pub fn log(&self) -> Result<Ts<GameLog>, JsError> {
        Ok(self.game.log().into_ts()?)
    }

    /// Whether every card is full.
    #[wasm_bindgen(js_name = isOver)]
    pub fn is_over(&self) -> bool {
        self.game.is_over()
    }

    /// Rolls the dice not held, those held by their place on the table: all false before the first
    /// roll.
    pub fn roll(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Held")] held: JsValue,
    ) -> Result<(), JsError> {
        Ok(self.game.roll(dice_held(held)?)?)
    }

    /// Scores the dice in a box and passes the turn on.
    pub fn score(&mut self, category: Ts<Category>) -> Result<(), JsError> {
        Ok(self.game.score(category.to_rust()?)?)
    }

    /// What the bot whose turn it is decides next, by perfect play's values, for the app to show
    /// and then do with `roll` or `score`: an error on a person's turn.
    #[wasm_bindgen(js_name = botDecision)]
    pub fn bot_decision(&self, values: &Values) -> Result<Ts<Decision>, JsError> {
        let next = bot::next_decision(&self.game, values, js_sys::Math::random)?;
        Ok(next.into_ts()?)
    }

    /// The players with the highest total, by their place at the table: more than one on a tie.
    pub fn winners(&self) -> Vec<usize> {
        self.game.winners()
    }

    /// Each player's card's sums, in their order at the table.
    pub fn totals(&self) -> Result<Vec<Ts<Totals>>, JsError> {
        let totals: Vec<Totals> = self
            .players()
            .iter()
            .map(|player| player.card.totals())
            .collect();
        each(&totals)
    }

    /// Each box the dice on the table may go in, with the points they score there.
    #[wasm_bindgen(unchecked_return_type = "Partial<Record<Category, number>>")]
    pub fn choices(&self) -> Result<JsValue, JsError> {
        by_box(&self.game.choices())
    }

    /// Perfect play's advice for the turn at hand, holding these dice by their place.
    pub fn advice(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Held")] held: JsValue,
        values: &Values,
    ) -> Result<Ts<Advice>, JsError> {
        Ok(advice(&self.game, dice_held(held)?, values)?.into_ts()?)
    }

    /// A decision made in the turn at hand, one the rules take, with its worth by perfect play's
    /// values.
    pub fn valued(
        &self,
        decision: Ts<Decision>,
        values: &Values,
    ) -> Result<Ts<ValuedDecision>, JsError> {
        Ok(valued(&self.game, decision.to_rust()?, values)?.into_ts()?)
    }

    /// The odds of each open box this turn, holding these dice by their place.
    #[wasm_bindgen(js_name = boxOdds, unchecked_return_type = "Partial<Record<Category, BoxOdds>>")]
    pub fn box_odds(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Held")] held: JsValue,
    ) -> Result<JsValue, JsError> {
        by_box(&box_odds(&self.game, dice_held(held)?))
    }

    /// The odds of the upper bonus for whoever is playing, holding these dice by their place.
    #[wasm_bindgen(js_name = bonusOdds)]
    pub fn bonus_odds(
        &self,
        #[wasm_bindgen(unchecked_param_type = "Held")] held: JsValue,
        values: &Values,
    ) -> Result<Ts<BonusOdds>, JsError> {
        let odds = bonus_odds(&self.game, dice_held(held)?, values)?;
        Ok(odds.into_ts()?)
    }

    /// A player's turns so far gone over, by perfect play's values.
    pub fn review(&self, player: usize, values: &Values) -> Result<Vec<Ts<TurnReview>>, JsError> {
        each(&review(&self.game, player, values))
    }
}

/// A player for a new game, with an empty card: a person, or a bot by how well it plays.
#[wasm_bindgen(js_name = newPlayer)]
pub fn new_player(name: &str, bot: Option<Ts<Bot>>) -> Result<Ts<Player>, JsError> {
    let bot = match bot {
        Some(bot) => Some(bot.to_rust()?),
        None => None,
    };
    Ok(Player::new(name, bot).into_ts()?)
}

/// How lucky a roll was, by perfect play's values: from where the turn of a card was before it,
/// holding these dice by their place, to the dice it gave.
#[wasm_bindgen(js_name = rollLuck)]
pub fn roll_luck(
    card: Ts<ScoreCard>,
    before: Ts<TurnState>,
    #[wasm_bindgen(unchecked_param_type = "Held")] held: JsValue,
    dice: Ts<Dice>,
    values: &Values,
) -> Result<Ts<Luck>, JsError> {
    let before = before.to_rust()?;
    let hold = HoldIndex::of_turn(&before, dice_held(held)?)
        .ok_or_else(|| JsError::new("holding all five dice rolls none"))?;
    let analysis = Analysis::new(values, &card.to_rust()?);
    Ok(analysis
        .roll_luck(&before, hold, &dice.to_rust()?)
        .into_ts()?)
}

/// Each of some values that came from JavaScript.
fn from_each<T: Tsify<JsType: Clone> + DeserializeOwned>(
    values: Vec<Ts<T>>,
) -> Result<Vec<T>, JsError> {
    let mut each = Vec::new();
    for value in values {
        each.push(value.to_rust()?);
    }
    Ok(each)
}

/// Each of some values, as JavaScript reads them.
fn each<T: Tsify + Serialize>(values: &[T]) -> Result<Vec<Ts<T>>, JsError> {
    let mut each = Vec::new();
    for value in values {
        each.push(value.into_ts()?);
    }
    Ok(each)
}

/// A value for each of some boxes, as a plain object by the boxes' names.
fn by_box<T: Serialize>(values: &BTreeMap<Category, T>) -> Result<JsValue, JsError> {
    let plain = serde_wasm_bindgen::Serializer::json_compatible();
    Ok(values.serialize(&plain)?)
}

/// The dice held, by their place on the table, from five booleans.
fn dice_held(held: JsValue) -> Result<Held, JsError> {
    Ok(serde_wasm_bindgen::from_value(held)?)
}

/// A face at random, as a die shows.
fn random_face() -> Face {
    Face::ALL[((js_sys::Math::random() * 6.0) as usize).min(5)]
}
