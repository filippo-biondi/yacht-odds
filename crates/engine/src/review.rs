//! A game gone over, roll by roll: how lucky each was, and what each decision was worth against
//! perfect play's.

use game::{Decision, Dice, Game, RollLog, ScoreCard, TurnLog, TurnState};
use serde::Serialize;

use crate::HoldIndex;
use crate::analysis::{Analysis, Luck, ValuedDecision};
use crate::solver::StateValues;

/// A turn gone over: its rolls, but for dice not decided on yet, and their luck together.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct TurnReview {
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
    pub made: ValuedDecision,
    pub best: ValuedDecision,
}

/// A player's turns so far gone over, by perfect play's values.
pub fn review(game: &Game, player: usize, values: &StateValues) -> Vec<TurnReview> {
    let mut card = ScoreCard::default();
    let mut rounds = Vec::new();
    for turn in game.turns_of(player) {
        rounds.push(Analysis::new(values, &card).review_turn(turn));
        if let Some(RollLog {
            dice,
            decision: Decision::Score { category },
        }) = turn.rolls.last()
        {
            let scored = card.score(*category, dice);
            scored.expect("a box the game allowed");
        }
    }
    rounds
}

impl Analysis<'_> {
    /// A turn of the card gone over, roll by roll.
    fn review_turn(&self, turn: &TurnLog) -> TurnReview {
        let mut before = TurnState::Start;
        let mut held = [false; 5];
        let mut rolls: Vec<RollReview> = Vec::new();
        // Each roll, with those left after it
        for (&RollLog { dice, decision }, rolls_left) in turn.rolls.iter().zip([2, 1, 0]) {
            let hold = HoldIndex::of_turn(&before, held).expect("four dice held at most");
            let state = TurnState::Rolled { dice, rolls_left };
            rolls.push(RollReview {
                dice,
                luck: self.roll_luck(&before, hold, &dice),
                made: self.valued(&state, decision),
                best: self.best_decision(&state, held),
            });
            before = state;
            if let Decision::Roll { held: next } = decision {
                held = next;
            }
        }
        let lucks: Vec<Luck> = rolls.iter().map(|roll| roll.luck).collect();
        TurnReview {
            rolls,
            luck: self.turn_luck(&lucks),
        }
    }
}
