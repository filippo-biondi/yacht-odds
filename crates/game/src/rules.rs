//! The rules for scoring dice on a card, written once for every way of keeping a card: they depend
//! only on which boxes are open, on whether the Yacht box holds 50, and on the upper boxes' sum.

use crate::scoring::UPPER_BONUS_THRESHOLD;
use crate::{Category, Dice, Face};

/// A card as the rules for scoring dice see it: which boxes are open, whether the Yacht box holds
/// 50, and the upper boxes' sum. The rules follow from those three.
pub trait Rules {
    fn is_open(&self, category: Category) -> bool;

    /// Whether the Yacht box holds 50, which earns the Yacht bonuses.
    fn yacht_scored(&self) -> bool;

    /// The sum of the upper boxes, which may stop at the 63 of the upper bonus.
    fn upper_sum(&self) -> u16;

    /// Whether the upper bonus is won, or can still be, with five of the face of each upper box open.
    fn bonus_in_reach(&self) -> bool {
        let open = Face::ALL
            .into_iter()
            .filter(|&face| self.is_open(Category::Upper(face)));
        let most: u16 = open.map(|face| 5 * face.value()).sum();
        self.upper_sum() + most >= UPPER_BONUS_THRESHOLD
    }

    /// Whether these dice are a Joker: a Yacht once the Yacht box is filled, with 50 or 0.
    fn is_joker(&self, dice: &Dice) -> bool {
        dice.is_yacht() && !self.is_open(Category::Yacht)
    }

    /// Whether scoring these dice earns a Yacht bonus, in whichever box they go: a Joker, once the
    /// Yacht box holds 50.
    fn earns_yacht_bonus(&self, dice: &Dice) -> bool {
        self.is_joker(dice) && self.yacht_scored()
    }

    /// The open boxes the dice may go in, in the card's order. A Joker must go in its upper box if
    /// open; else in an open lower box; else in an open upper box.
    fn allowed(&self, dice: &Dice) -> impl Iterator<Item = Category> {
        let joker = self.is_joker(dice);
        let upper = Category::Upper(dice[0]);
        let upper_open = self.is_open(upper);
        let lower_open = Category::LOWER
            .into_iter()
            .any(|category| self.is_open(category));
        let fits = move |&category: &Category| {
            if !self.is_open(category) {
                false
            } else if !joker {
                true
            } else if upper_open {
                category == upper
            } else {
                // With no lower box open, every open box is an upper one
                !lower_open || !category.is_upper()
            }
        };
        Category::all().filter(fits)
    }

    /// What the dice score in a box: a Joker's full points in a lower box, and zero in another
    /// face's upper box.
    fn points(&self, dice: &Dice, category: Category) -> u16 {
        if self.is_joker(dice) {
            dice.joker_score(category)
        } else {
            dice.score(category)
        }
    }
}
