//! A card's turn, analysed for perfect play: what the dice, a hold or a choice are worth, in final
//! score expected.

use crate::odds::Chance;
use crate::rolls::{ByHand, HANDS, ROLLS};
use crate::solver::{StateValues, Turn};
use crate::{Choice, Dice, Face, ScoreCard};

pub struct Analysis<'a> {
    values: &'a StateValues,
    /// The points already on the card, for expected values of the final score.
    total: f64,
    turn: Turn,
}

/// A way perfect play ends the turn: the dice it ends with, the choice it scores them in, and how
/// likely it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ending {
    pub dice: Dice,
    pub choice: Choice,
    pub chance: Chance,
}

impl<'a> Analysis<'a> {
    /// Solves the turn of a card, from the values of the states after it.
    pub fn new(values: &'a StateValues, card: &ScoreCard) -> Analysis<'a> {
        let mut turn = Turn::new(card.state());
        turn.solve(values);
        Analysis {
            values,
            total: f64::from(card.total()),
            turn,
        }
    }

    /// The final score expected from the start of the turn.
    pub fn expected(&self) -> f64 {
        self.total + self.turn.ev()
    }

    /// The final score expected with these dice and these rolls left, 0 to 2.
    pub fn expected_with(&self, dice: &Dice, rolls_left: usize) -> f64 {
        self.total + self.turn.hand_ev(rolls_left, ROLLS.hand(dice))
    }

    /// The final score expected holding these dice and rolling the others, with these rolls left
    /// before the roll, 1 or 2.
    pub fn expected_holding(&self, held: &[Face], rolls_left: usize) -> f64 {
        self.total + self.turn.hold_ev(rolls_left, ROLLS.hold(held))
    }

    /// The final score expected after scoring a choice.
    pub fn expected_after(&self, choice: Choice) -> f64 {
        self.total + self.values.choice_ev(self.turn.state(), choice)
    }

    /// The choice for these dice worth the most; of those worth the same, the first on the card.
    pub fn best_choice(&self, dice: &Dice) -> Choice {
        self.turn.best_choice(ROLLS.hand(dice))
    }

    /// Whether scoring now is worth as much as rolling again: always, with no rolls left.
    pub fn should_stop(&self, dice: &Dice, rolls_left: usize) -> bool {
        self.turn.should_stop(rolls_left, ROLLS.hand(dice))
    }

    /// The faces worth holding with these rolls left, 1 or 2; of holds worth the same, the one with
    /// fewer dice.
    pub fn best_hold(&self, dice: &Dice, rolls_left: usize) -> &'static [Face] {
        &ROLLS.holds[self.turn.best_hold(rolls_left, ROLLS.hand(dice))]
    }

    /// Where perfect play ends the turn from its start, out of the 6^15 ways the dice of its 3
    /// rolls can fall.
    pub fn endings(&self) -> Vec<Ending> {
        // The turn's first roll, of all five dice, leaves 2
        let mut hands: ByHand<u64> = [0; HANDS];
        for (hand, ways) in ROLLS.rolled_ways(ROLLS.hold(&[])) {
            hands[hand] = ways;
        }
        self.endings_from(hands, 2)
    }

    /// Where perfect play ends the turn from these dice with these rolls left, 0 to 2, out of the
    /// 6^(5 × rolls left) ways the dice can fall.
    pub fn endings_with(&self, dice: &Dice, rolls_left: usize) -> Vec<Ending> {
        let mut hands: ByHand<u64> = [0; HANDS];
        hands[ROLLS.hand(dice)] = 1;
        self.endings_from(hands, rolls_left)
    }

    /// Where perfect play ends the turn from some hands, by the ways each comes about, with these
    /// rolls left: each hand it ends with, by the hands' order.
    fn endings_from(&self, mut hands: ByHand<u64>, rolls_left: usize) -> Vec<Ending> {
        // The ways the turn ends with each hand
        let mut ended: ByHand<u64> = [0; HANDS];
        for rolls in (0..=rolls_left).rev() {
            let mut rolled: ByHand<u64> = [0; HANDS];
            let in_play = hands.into_iter().enumerate().filter(|&(_, ways)| ways > 0);
            for (hand, ways) in in_play {
                if self.turn.should_stop(rolls, hand) {
                    // In each of the ways the rolls it skips could fall
                    ended[hand] += ways * 6u64.pow(5 * rolls as u32);
                } else {
                    let hold = self.turn.best_hold(rolls, hand);
                    for (next, each) in ROLLS.rolled_ways(hold) {
                        rolled[next] += ways * each;
                    }
                }
            }
            hands = rolled;
        }
        // Every way the dice can fall ends the turn somewhere
        let out_of = ended.iter().sum();
        let ending = |(hand, ways)| Ending {
            dice: ROLLS.hands[hand],
            choice: self.turn.best_choice(hand),
            chance: Chance { ways, out_of },
        };
        let ends = ended.into_iter().enumerate().filter(|&(_, ways)| ways > 0);
        ends.map(ending).collect()
    }
}
