use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::scoring::{UPPER_BONUS, UPPER_BONUS_THRESHOLD, YACHT_BONUS};
use crate::{Category, Dice};

/// A way to score the dice: the box, its points, and whether a Yacht bonus comes with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    pub category: Category,
    pub points: u16,
    pub yacht_bonus: bool,
}

/// One player's score card: the points in each box filled, and the Yacht bonuses won.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreCard {
    scores: BTreeMap<Category, u16>,
    yacht_bonuses: u16,
}

impl ScoreCard {
    pub fn get(&self, category: Category) -> Option<u16> {
        self.scores.get(&category).copied()
    }

    pub fn is_open(&self, category: Category) -> bool {
        !self.scores.contains_key(&category)
    }

    pub fn is_complete(&self) -> bool {
        Category::all().all(|category| !self.is_open(category))
    }

    pub fn upper_sum(&self) -> u16 {
        let upper = self
            .scores
            .iter()
            .filter(|(category, _)| category.is_upper());
        upper.map(|(_, points)| points).sum()
    }

    pub fn upper_bonus(&self) -> u16 {
        if self.upper_sum() >= UPPER_BONUS_THRESHOLD {
            UPPER_BONUS
        } else {
            0
        }
    }

    pub fn lower_sum(&self) -> u16 {
        let lower = self
            .scores
            .iter()
            .filter(|(category, _)| !category.is_upper());
        lower.map(|(_, points)| points).sum()
    }

    pub fn total(&self) -> u16 {
        self.upper_sum() + self.upper_bonus() + self.lower_sum() + self.yacht_bonuses * YACHT_BONUS
    }

    /// Whether these dice are a Joker: a Yacht once the Yacht box is filled, with 50 or 0.
    pub fn is_joker(&self, dice: &Dice) -> bool {
        self.state().is_joker(dice)
    }

    /// The boxes the dice may go in, and their points, as [`crate::state::State::choices`] gives them.
    pub fn choices<'a>(&self, dice: &'a Dice) -> impl Iterator<Item = Choice> + 'a {
        self.state().choices(dice)
    }

    /// Scores a choice from [`ScoreCard::choices`].
    ///
    /// # Panics
    ///
    /// If its box is already filled.
    pub fn score(&mut self, choice: Choice) {
        assert!(
            self.is_open(choice.category),
            "{:?} is already filled",
            choice.category
        );
        self.scores.insert(choice.category, choice.points);
        self.yacht_bonuses += u16::from(choice.yacht_bonus);
    }
}
