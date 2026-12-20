//! A game gone over, turn by turn: how lucky each roll was, and how many points of final score
//! expected each decision gave away against perfect play.

use game::{Category, Game, Held, Move, ScoreCard, Step, TurnState};
use serde::Serialize;

use crate::analysis::{Analysis, Luck};

use crate::HoldIndex;
use crate::solver::StateValues;
use crate::state::State;

/// A roll gone over: the dice held for it, by their place on the dice before, the move perfect
/// play made there instead, what the hold gave away against it, and the roll's luck.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct RollReview {
    pub held: Held,
    pub best: Move,
    /// The points of final score expected that rolling, holding these dice, gave away: none for
    /// the best move.
    pub given_away: f64,
    pub luck: Luck,
}

/// A turn gone over: whose it is, its rolls so far, and how it ended once it's scored.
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
    /// None while the turn is in play.
    pub end: Option<TurnEnd>,
}

/// How a turn ended: the box scored, the move perfect play made there instead, what scoring gave
/// away against it, and the turn's luck, from all its rolls.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct TurnEnd {
    pub category: Category,
    /// A roll when stopping was too early.
    pub best: Move,
    /// The points of final score expected that scoring gave away: none for the best move, so
    /// also what stopping too early gave away.
    pub choice_given_away: f64,
    pub luck: Luck,
}

/// Each turn so far gone over, in order, the one in play last, by perfect play's values.
pub fn review(game: &Game, values: &StateValues) -> Vec<TurnReview> {
    // Each player's card before the turn, as perfect play sees it
    let mut states = vec![State::of(&ScoreCard::default()); game.players().len()];
    let mut reviews = Vec::new();
    // Each turn's steps: its rolls, then its score once it's scored
    for steps in game
        .log()
        .split_inclusive(|step| matches!(step, Step::Score { .. }))
    {
        let review = review_turn(values, &states, steps);
        if let Some(&Step::Score {
            player,
            dice,
            category,
        }) = steps.last()
        {
            // The points it adds aren't the state's: only what is to come counts
            let (next, _) = states[player].score(&dice, category);
            states[player] = next;
        }
        reviews.push(review);
    }
    reviews
}

/// A turn gone over, from the state of each player's card before it and its steps: its rolls, then
/// its score once it's scored.
fn review_turn(values: &StateValues, states: &[State], steps: &[Step]) -> TurnReview {
    let (Step::Roll { player, .. } | Step::Score { player, .. }) = steps[0];
    let analysis = Analysis::new(values, states[player]);
    let mut before = TurnState::Start;
    let mut held_before = [false; 5];
    let mut rolls = Vec::new();
    let mut end = None;
    for step in steps {
        let best = analysis.best_move(&before, held_before);
        match *step {
            Step::Roll { held, dice, .. } => {
                // The game rolls nothing with all five held, so none is logged
                let hold = HoldIndex::of_turn(&before, held).expect("four dice held at most");
                rolls.push(RollReview {
                    held,
                    best,
                    given_away: analysis.expected(&before)
                        - analysis.expected_holding(&before, hold),
                    luck: analysis.roll_luck(&before, hold, &dice),
                });
                let rolls_left = match before {
                    TurnState::Start => 2,
                    TurnState::Rolled { rolls_left, .. } => rolls_left - 1,
                };
                before = TurnState::Rolled { dice, rolls_left };
                held_before = held;
            }
            Step::Score { dice, category, .. } => {
                let lucks: Vec<Luck> = rolls.iter().map(|roll| roll.luck).collect();
                end = Some(TurnEnd {
                    category,
                    best,
                    choice_given_away: analysis.expected(&before)
                        - analysis.expected_scoring(&dice, category),
                    luck: analysis.turn_luck(&lucks),
                });
            }
        }
    }
    TurnReview { player, rolls, end }
}
