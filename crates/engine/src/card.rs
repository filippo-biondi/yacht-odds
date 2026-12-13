use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::scoring::{self, UPPER_BONUS, UPPER_BONUS_THRESHOLD, YACHT_BONUS, YACHT_SCORE};
use crate::{Category, Dice};

/// A way to score the dice: the box, its points, and whether a Yacht bonus comes with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
        dice.is_yacht() && !self.is_open(Category::Yacht)
    }

    /// The boxes the dice may go in, and their points: a Joker's at full points in a lower box,
    /// and for zero in another face's upper box.
    pub fn choices(&self, dice: &Dice) -> Vec<Choice> {
        let joker = self.is_joker(dice);
        let choice = |category| Choice {
            category,
            points: if joker {
                scoring::joker_score(category, dice)
            } else {
                scoring::score(category, dice)
            },
            yacht_bonus: joker && self.get(Category::Yacht) == Some(YACHT_SCORE),
        };
        self.allowed(dice).into_iter().map(choice).collect()
    }

    /// The open boxes the dice may go in. A Joker must go in its upper box if open; else in an
    /// open lower box; else in an open upper box.
    fn allowed(&self, dice: &Dice) -> Vec<Category> {
        let open: Vec<Category> = Category::all()
            .filter(|&category| self.is_open(category))
            .collect();
        if !self.is_joker(dice) {
            return open;
        }
        let upper = Category::Upper(dice[0]);
        if self.is_open(upper) {
            return vec![upper];
        }
        let lower: Vec<Category> = open
            .iter()
            .copied()
            .filter(|category| !category.is_upper())
            .collect();
        // With no lower box open, every open box is an upper one
        if lower.is_empty() { open } else { lower }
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
