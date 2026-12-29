//! What has happened in a game: each turn's rolls, and what the player decided with each. The game
//! is played from its state alone: the log is there to go over it again.

use serde::{Deserialize, Serialize};

use crate::{Decision, Dice};

/// The turns so far, the first first. Players take them in their order at the table, so the first
/// player's come one in every so many players.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct GameLog {
    pub turns: Vec<TurnLog>,
}

/// A turn's rolls, one to three: the last one's dice are scored, once the turn is over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct TurnLog {
    pub rolls: Vec<RollLog>,
}

/// The dice a roll gave, and what the player decided with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct RollLog {
    pub dice: Dice,
    pub decision: Decision,
}

impl GameLog {
    /// The last decision made, in the turn in play or, at its start, in the one before.
    pub fn last_decision(&self) -> Option<Decision> {
        let roll = self.turns.last()?.rolls.last()?;
        Some(roll.decision)
    }

    /// Adds what was decided with some dice: to the turn in play, or to a new one after a score.
    pub(crate) fn add(&mut self, dice: Dice, decision: Decision) {
        let roll = RollLog { dice, decision };
        match (self.last_decision(), self.turns.last_mut()) {
            (Some(Decision::Roll { .. }), Some(turn)) => turn.rolls.push(roll),
            _ => self.turns.push(TurnLog { rolls: vec![roll] }),
        }
    }
}
