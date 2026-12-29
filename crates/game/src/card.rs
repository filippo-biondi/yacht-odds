use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::scoring::{UPPER_BONUS, UPPER_BONUS_THRESHOLD, YACHT_BONUS, YACHT_SCORE};
use crate::{Category, Dice, Face, Refusal, Rules};

/// One player's score card: the points in each box filled, and the Yacht bonuses won.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct ScoreCard {
    #[cfg_attr(feature = "web", tsify(type = "Partial<Record<Category, number>>"))]
    scores: BTreeMap<Category, u16>,
    yacht_bonuses: u16,
}

/// A card's sums: of the upper boxes, with their pace for the upper bonus and whether it's still in
/// reach, the bonus, of the lower boxes, the Yacht bonuses, and the total of them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct Totals {
    pub upper: u16,
    pub pace: i16,
    pub bonus_in_reach: bool,
    pub upper_bonus: u16,
    pub lower: u16,
    pub yacht_bonus: u16,
    pub total: u16,
}

impl ScoreCard {
    pub fn get(&self, category: Category) -> Option<u16> {
        self.scores.get(&category).copied()
    }

    pub fn is_complete(&self) -> bool {
        Category::all().all(|category| !self.is_open(category))
    }

    /// How far the upper boxes filled are ahead of three of each of their faces, as three of every
    /// face make the 63 of the bonus: below 0 when behind.
    pub fn pace(&self) -> i16 {
        let filled = Face::ALL
            .into_iter()
            .filter(|&face| !self.is_open(Category::Upper(face)));
        let three_of_each: u16 = filled.map(|face| 3 * face.value()).sum();
        self.upper_sum() as i16 - three_of_each as i16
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

    /// The card's sums, as it shows them under its boxes.
    pub fn totals(&self) -> Totals {
        Totals {
            upper: self.upper_sum(),
            pace: self.pace(),
            bonus_in_reach: self.bonus_in_reach(),
            upper_bonus: self.upper_bonus(),
            lower: self.lower_sum(),
            yacht_bonus: self.yacht_bonuses * YACHT_BONUS,
            total: self.total(),
        }
    }

    /// The boxes the dice may go in, and their points.
    pub fn choices(&self, dice: &Dice) -> BTreeMap<Category, u16> {
        let allowed = self.allowed(dice);
        allowed
            .map(|category| (category, self.points(dice, category)))
            .collect()
    }

    /// Scores the dice in a box: refused if the box is filled, or a Joker must go in another.
    pub fn score(&mut self, category: Category, dice: &Dice) -> Result<(), Refusal> {
        if !self.allowed(dice).any(|allowed| allowed == category) {
            return Err(Refusal::NotAllowed(category));
        }
        let points = self.points(dice, category);
        let yacht_bonus = self.earns_yacht_bonus(dice);
        self.scores.insert(category, points);
        self.yacht_bonuses += u16::from(yacht_bonus);
        Ok(())
    }
}

impl Rules for ScoreCard {
    fn is_open(&self, category: Category) -> bool {
        !self.scores.contains_key(&category)
    }

    fn yacht_scored(&self) -> bool {
        self.get(Category::Yacht) == Some(YACHT_SCORE)
    }

    fn upper_sum(&self) -> u16 {
        let upper = self
            .scores
            .iter()
            .filter(|(category, _)| category.is_upper());
        upper.map(|(_, points)| points).sum()
    }
}
