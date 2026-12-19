//! A game gone over, turn by turn: how lucky each roll was, and how many points of final score
//! expected each decision gave away against perfect play.

use std::collections::BTreeMap;

use crate::analysis::{Analysis, Luck};
use crate::game::Step;
use crate::solver::StateValues;
use crate::{Choice, Dice, HoldIndex, ScoreCard, TurnState};

/// A roll gone over: the dice held for it, the best move there was before it, what the hold gave
/// away against that move, and the roll's luck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RollReview {
    pub held: HoldIndex,
    /// The best hold to roll from where the turn was, or none when scoring the dice was better.
    pub best_hold: Option<HoldIndex>,
    /// The points of final score expected that rolling, holding these dice, gave away: none for
    /// the best move.
    pub given_away: f64,
    pub luck: Luck,
}

/// A turn gone over: whose it was, its rolls, the choice that ended it, the best choice for those
/// dice, what scoring them gave away, and the turn's luck.
#[derive(Clone, Debug, PartialEq)]
pub struct TurnReview {
    pub player: usize,
    pub rolls: Vec<RollReview>,
    pub choice: Choice,
    pub best_choice: Choice,
    /// The points of final score expected that scoring gave away: none for the best move, so
    /// also what stopping too early gave away.
    pub choice_given_away: f64,
    pub luck: Luck,
}

/// Each turn of a game's log gone over, in order: a turn not yet scored is left out. Each
/// player's card is taken from the scores before, starting empty.
pub fn review(values: &StateValues, log: &[Step]) -> Vec<TurnReview> {
    let mut cards: BTreeMap<usize, ScoreCard> = BTreeMap::new();
    let mut reviews = Vec::new();
    let mut turn_start = 0;
    for (index, step) in log.iter().enumerate() {
        if let Step::Score {
            player,
            dice,
            choice,
        } = *step
        {
            let card = cards.entry(player).or_default();
            let rolls = &log[turn_start..index];
            reviews.push(review_turn(values, card, player, rolls, dice, choice));
            card.score(choice);
            turn_start = index + 1;
        }
    }
    reviews
}

/// A turn gone over, from the player's card before it, its rolls, and the dice and choice that
/// ended it.
fn review_turn(
    values: &StateValues,
    card: &ScoreCard,
    player: usize,
    rolls: &[Step],
    dice: Dice,
    choice: Choice,
) -> TurnReview {
    let analysis = Analysis::new(values, card);
    let mut before = TurnState::Start;
    let mut roll_reviews = Vec::new();
    for step in rolls {
        let Step::Roll { held, dice, .. } = *step else {
            continue;
        };
        // The game rolls nothing with all five held, so none is logged
        let held = match before {
            TurnState::Start => HoldIndex::NOTHING,
            TurnState::Rolled { dice, .. } => {
                HoldIndex::of_dice(&dice, held).expect("four dice held at most")
            }
        };
        let best_hold = match before {
            TurnState::Start => Some(HoldIndex::NOTHING),
            _ if analysis.should_stop(&before) => None,
            _ => analysis.best_hold(&before),
        };
        roll_reviews.push(RollReview {
            held,
            best_hold,
            given_away: analysis.expected(&before) - analysis.expected_holding(&before, held),
            luck: analysis.roll_luck(&before, held, &dice),
        });
        let rolls_left = match before {
            TurnState::Start => 2,
            TurnState::Rolled { rolls_left, .. } => rolls_left - 1,
        };
        before = TurnState::Rolled { dice, rolls_left };
    }
    let lucks: Vec<Luck> = roll_reviews.iter().map(|roll| roll.luck).collect();
    TurnReview {
        player,
        rolls: roll_reviews,
        choice,
        best_choice: analysis.best_choice(&dice),
        choice_given_away: analysis.expected(&before) - analysis.expected_after(choice),
        luck: analysis.turn_luck(&lucks),
    }
}
