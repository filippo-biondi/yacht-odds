//! Where a turn is: before its first roll, or the dice on the table and the rolls left.

use serde::{Deserialize, Serialize};

use crate::Dice;

/// Where a turn is: before its first roll, or with dice rolled. Which dice the player holds is
/// their choice, not where the turn is, so it goes apart to what needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub enum TurnState {
    /// Before the first roll: no dice yet, and three rolls to come.
    Start,
    /// Dice rolled, with 0 to 2 rolls left.
    Rolled { dice: Dice, rolls_left: usize },
}
