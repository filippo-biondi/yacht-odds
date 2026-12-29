//! What the app shows of the turn at hand: what perfect play advises, and how likely each open box
//! is made, and the upper bonus won.

use std::collections::BTreeMap;

use game::{Category, Decision, Game, Held, Refusal, Rules, TurnState};
use serde::Serialize;

use crate::HoldIndex;
use crate::analysis::{Analysis, ValuedDecision};
use crate::odds::{BoxOdds, CardOdds, Chance};
use crate::solver::StateValues;

/// What perfect play makes of where the turn is.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct Advice {
    /// What it decides: the dice to hold for the next roll, those held now first, or the box to
    /// score them in.
    pub best: ValuedDecision,
    /// Each box it may end the turn in, with its chance.
    #[cfg_attr(feature = "web", tsify(type = "Partial<Record<Category, Chance>>"))]
    pub aims: BTreeMap<Category, Chance>,
}

/// Perfect play's advice for the turn at hand, holding these dice by their place, by its values.
pub fn advice(game: &Game, held: Held, values: &StateValues) -> Result<Advice, Refusal> {
    // A full card has no turn to analyse
    if game.is_over() {
        return Err(Refusal::Over);
    }
    let analysis = Analysis::new(values, &game.current().card);
    let state = game.turn();
    Ok(Advice {
        best: analysis.best_decision(&state, held),
        aims: analysis.aims(&state),
    })
}

/// A decision made in the turn at hand, one the rules take, with its worth by perfect play's values.
pub fn valued(
    game: &Game,
    decision: Decision,
    values: &StateValues,
) -> Result<ValuedDecision, Refusal> {
    // A full card has no turn to analyse
    if game.is_over() {
        return Err(Refusal::Over);
    }
    let analysis = Analysis::new(values, &game.current().card);
    Ok(analysis.valued(&game.turn(), decision))
}

/// The odds of each open box this turn, holding these dice by their place. With all five dice held,
/// rolling none, whether the dice make each box as they are.
pub fn box_odds(game: &Game, held: Held) -> BTreeMap<Category, BoxOdds> {
    let card = &game.current().card;
    let odds = CardOdds::new(card);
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
    open.map(|category| (category, odds.of_box(category, &state, hold)))
        .collect()
}

/// How likely the upper bonus is won, from 0 to 1: an average over the turns to come, so not a
/// count of the ways the dice can fall.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "web", derive(tsify::Tsify))]
pub struct BonusOdds {
    /// Holding the dice held now, and playing perfectly after the roll.
    pub holding: f64,
    /// Playing perfectly from here, which is for points: not for the bonus alone.
    pub perfect: f64,
}

/// The odds of the upper bonus for whoever is playing, holding these dice by their place.
pub fn bonus_odds(game: &Game, held: Held, values: &StateValues) -> Result<BonusOdds, Refusal> {
    // A full card has no turn to analyse
    if game.is_over() {
        return Err(Refusal::Over);
    }
    let analysis = Analysis::new(values, &game.current().card);
    let turn = game.turn();
    Ok(BonusOdds {
        holding: analysis.bonus_chance_holding(&turn, held),
        perfect: analysis.bonus_chance(&turn),
    })
}
