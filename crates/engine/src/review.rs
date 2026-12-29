//! A game gone over, roll by roll: how lucky each was, and how many points of final score expected
//! each decision gave away against perfect play.

use game::{Decision, Dice, Game, RollLog, ScoreCard, TurnLog, TurnState};
use serde::Serialize;

use crate::HoldIndex;
use crate::analysis::{Analysis, Luck};
use crate::solver::StateValues;
use crate::state::State;

/// A turn gone over: whose it is, its rolls, and their luck together.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct TurnReview {
    pub player: usize,
    pub rolls: Vec<RollReview>,
    pub luck: Luck,
}

/// A roll gone over: the dice it gave and their luck, what the player decided with them, and what
/// perfect play decided there instead.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct RollReview {
    pub dice: Dice,
    pub luck: Luck,
    pub made: Decision,
    pub best: Decision,
    /// The points of final score expected that the decision made gave away: none for the best one.
    pub given_away: f64,
}

/// Each turn so far gone over, in order, by perfect play's values: the one in play as far as its
/// last decision.
pub fn review(game: &Game, values: &StateValues) -> Vec<TurnReview> {
    let players = game.players().len();
    // Each player's card before the turn, as perfect play sees it
    let mut states = vec![State::of(&ScoreCard::default()); players];
    let mut reviews = Vec::new();
    for (number, turn) in game.log().turns.iter().enumerate() {
        let player = number % players;
        let analysis = Analysis::new(values, states[player]);
        let rolls = review_rolls(&analysis, turn);
        let lucks: Vec<Luck> = rolls.iter().map(|roll| roll.luck).collect();
        reviews.push(TurnReview {
            player,
            rolls,
            luck: analysis.turn_luck(&lucks),
        });
        if let Some(RollLog {
            dice,
            decision: Decision::Score { category },
        }) = turn.rolls.last()
        {
            // The points it adds aren't the state's: only what is to come counts
            (states[player], _) = states[player].score(dice, *category);
        }
    }
    reviews
}

/// A turn's rolls gone over.
fn review_rolls(analysis: &Analysis, turn: &TurnLog) -> Vec<RollReview> {
    let mut before = TurnState::Start;
    let mut held = [false; 5];
    let mut rolls = Vec::new();
    // Each roll, with those left after it
    for (&RollLog { dice, decision }, rolls_left) in turn.rolls.iter().zip([2, 1, 0]) {
        let hold = HoldIndex::of_turn(&before, held).expect("four dice held at most");
        let state = TurnState::Rolled { dice, rolls_left };
        rolls.push(RollReview {
            dice,
            luck: analysis.roll_luck(&before, hold, &dice),
            made: decision,
            best: analysis.best_decision(&state, held),
            given_away: analysis.expected(&state) - analysis.expected_after(&state, decision),
        });
        before = state;
        if let Decision::Roll { held: next } = decision {
            held = next;
        }
    }
    rolls
}
