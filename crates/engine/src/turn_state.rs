//! Where a turn is: before its first roll, or the dice on the table and the rolls left.

use serde::{Deserialize, Serialize};

use crate::{Dice, HoldIndex};

/// Where a turn is: before its first roll, or with dice rolled. Which dice the player holds is
/// their choice, not where the turn is, so it goes apart to what needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum TurnState {
    /// Before the first roll: no dice yet, and three rolls to come.
    Start,
    /// Dice rolled, with 0 to 2 rolls left.
    Rolled { dice: Dice, rolls_left: usize },
}

impl TurnState {
    /// The dice held, by their place on the table, as a hold to value: nothing before the first
    /// roll, and none when all five are, as that is rolling none.
    pub(crate) fn hold(&self, held: [bool; 5]) -> Option<HoldIndex> {
        match self {
            TurnState::Start => Some(HoldIndex::NOTHING),
            TurnState::Rolled { dice, .. } => HoldIndex::of_dice(dice, held),
        }
    }
}
