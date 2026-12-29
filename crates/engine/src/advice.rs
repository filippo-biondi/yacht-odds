//! What the app shows of the turn at hand: what perfect play advises, and how likely each open box
//! is made, and the upper bonus won.

use std::collections::BTreeMap;

use game::{Category, Decision, Game, Held, Refusal, Rules, TurnState};
use serde::Serialize;

use crate::HoldIndex;
use crate::analysis::Analysis;
use crate::odds::{BoxChance, BoxOdds, Chance};
use crate::solver::StateValues;
use crate::state::State;

/// Where the turn is, as perfect play sees it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct Advice {
    /// The final score expected from here, playing perfectly.
    pub expected: f64,
    /// The final score expected holding the dice held now: none when all five are, which is
    /// rolling none.
    pub expected_holding: Option<f64>,
    /// The final score expected scoring the dice in each box they may go in: none before the first
    /// roll.
    #[cfg_attr(feature = "web", tsify(type = "Partial<Record<Category, number>>"))]
    pub expected_scoring: BTreeMap<Category, f64>,
    /// What perfect play decides: the dice to hold for the next roll, those held now first, or
    /// the box to score them in.
    pub best: Decision,
    /// Each box perfect play may end the turn in, with its chance.
    #[cfg_attr(feature = "web", tsify(type = "Partial<Record<Category, Chance>>"))]
    pub aims: BTreeMap<Category, Chance>,
}

/// Perfect play's advice for the turn at hand, holding these dice by their place, by its values.
pub fn advice(game: &Game, held: Held, values: &StateValues) -> Result<Advice, Refusal> {
    // A full card has nothing to analyse
    if game.is_over() {
        return Err(Refusal::Over);
    }
    let card = &game.current().card;
    let analysis = Analysis::new(values, State::of(card));
    let state = game.turn();
    // The points already on the card, with those to come
    let total = f64::from(card.total());
    let mut expected_scoring = BTreeMap::new();
    if let TurnState::Rolled { dice, .. } = state {
        for category in card.choices(&dice).into_keys() {
            let to_come = analysis.expected_scoring(&dice, category);
            expected_scoring.insert(category, total + to_come);
        }
    }
    Ok(Advice {
        expected: total + analysis.expected(&state),
        expected_holding: HoldIndex::of_turn(&state, held)
            .map(|hold| total + analysis.expected_holding(&state, hold)),
        expected_scoring,
        best: analysis.best_decision(&state, held),
        aims: analysis.aims(&state),
    })
}

/// Each open box's chance of being made this turn, holding these dice by their place, in the
/// card's order. With all five dice held, rolling none, whether the dice make each box as they are.
pub fn box_odds(game: &Game, held: Held) -> Vec<BoxChance> {
    let card = &game.current().card;
    let odds = BoxOdds::new(card);
    let state = game.turn();
    let (state, hold) = match HoldIndex::of_turn(&state, held) {
        Some(hold) => (state, hold),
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
    open.map(|category| odds.chance(category, &state, hold))
        .collect()
}

/// A chance of the upper bonus, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "web", derive(tsify::Tsify))]
pub struct BonusChance {
    /// Rolling with the dice held now, and playing perfectly after it.
    pub holding: f64,
    /// Playing perfectly from here.
    pub perfect: f64,
}

/// The chance of the upper bonus for whoever is playing, holding these dice by their place.
pub fn bonus_chance(game: &Game, held: Held, values: &StateValues) -> Result<BonusChance, Refusal> {
    // A full card has no turn to win it in
    if game.is_over() {
        return Err(Refusal::Over);
    }
    let analysis = Analysis::new(values, State::of(&game.current().card));
    let turn = game.turn();
    Ok(BonusChance {
        holding: analysis.bonus_chance_holding(&turn, held),
        perfect: analysis.bonus_chance(&turn),
    })
}
