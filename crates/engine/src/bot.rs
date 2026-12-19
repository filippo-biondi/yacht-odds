//! Bots that play by the values of perfect play: the optimal one always makes the best move, the
//! others a worse one the likelier the fewer points it gives away.

use serde::{Deserialize, Serialize};

use crate::analysis::Analysis;
use crate::numbered::HandIndex;
use crate::rolls::ROLLS;
use crate::{Choice, TurnState};

/// A bot, by how well it plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Bot {
    Easy,
    Medium,
    Optimal,
}

/// A move in a turn: hold these dice, by their place on the table, and roll the others, or score
/// a choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Move {
    Roll { held: [bool; 5] },
    Score(Choice),
}

impl Bot {
    /// The bot's next move from where the turn is, the dice `held` now by their place. A bot that
    /// isn't optimal draws on `random` for numbers from 0 to 1.
    pub fn next_move(
        self,
        analysis: &Analysis,
        state: &TurnState,
        held: [bool; 5],
        random: impl FnMut() -> f64,
    ) -> Move {
        let Some(temperature) = self.temperature() else {
            return analysis.best_move(state, held);
        };
        let TurnState::Rolled { dice, rolls_left } = state else {
            return Move::Roll { held: [false; 5] };
        };
        let mut moves: Vec<(Move, f64)> = analysis
            .choices(dice)
            .map(|choice| (Move::Score(choice), analysis.expected_after(choice)))
            .collect();
        if *rolls_left > 0 {
            for &hold in ROLLS.holds_of(HandIndex::from(dice)) {
                let worth = analysis.expected_holding(state, hold);
                let held = dice.holding(hold.faces(), held);
                moves.push((Move::Roll { held }, worth));
            }
        }
        pick(moves, temperature, random)
    }

    /// How many points a move may give away, more or less, for the bot to still make it: none for
    /// the optimal bot, which always makes the best.
    fn temperature(self) -> Option<f64> {
        match self {
            Bot::Easy => Some(3.0),
            Bot::Medium => Some(1.0),
            Bot::Optimal => None,
        }
    }
}

/// One of some moves, each as likely as e^(points it gives away / temperature).
fn pick(moves: Vec<(Move, f64)>, temperature: f64, mut random: impl FnMut() -> f64) -> Move {
    let best = moves
        .iter()
        .map(|(_, worth)| *worth)
        .fold(f64::NEG_INFINITY, f64::max);
    let weight = |worth: f64| ((worth - best) / temperature).exp();
    let total: f64 = moves.iter().map(|(_, worth)| weight(*worth)).sum();
    // A point along the moves' weights laid end to end, and the move it falls on
    let mut left = random() * total;
    let mut picked = None;
    for (next, worth) in moves {
        picked = Some(next);
        left -= weight(worth);
        if left <= 0.0 {
            break;
        }
    }
    // Should rounding leave a little over, the last move
    picked.expect("a bot always has a move")
}
