//! What the app shows of the turn at hand: what the dice score in each box, what perfect play
//! advises, and how likely each open box is made.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::analysis::Analysis;
use crate::game::{Game, Refusal};
use crate::odds::{BoxChance, BoxOdds, Chance};
use crate::solver::StateValues;
use crate::{Category, Choice, HoldIndex, TurnState};

/// What some dice score in a box, and whether a Yacht bonus comes with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoxScore {
    pub points: u16,
    pub yacht_bonus: bool,
}

/// Where the turn is, as perfect play sees it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Advice {
    /// The final score expected from here, playing perfectly.
    pub expected: f64,
    /// The final score expected holding the dice held now: none when all five are, which is
    /// rolling none.
    pub expected_holding: Option<f64>,
    /// Which dice to hold for the next roll, by their place, those held now first: none before
    /// the first roll or after the last.
    pub best_hold: Option<[bool; 5]>,
    /// Whether scoring now is worth as much as rolling again, or more.
    pub should_stop: bool,
    /// Each box the dice may go in, with the final score expected after scoring them there: none
    /// before the first roll.
    pub choices: BTreeMap<Category, f64>,
    /// Each box perfect play may end the turn in, with its chance.
    pub aims: BTreeMap<Category, Chance>,
}

impl Game<'_> {
    /// Each box the dice on the table may go in, with what they score there: none before the
    /// first roll.
    pub fn choices(&self) -> BTreeMap<Category, BoxScore> {
        let TurnState::Rolled { dice, .. } = self.turn() else {
            return BTreeMap::new();
        };
        let score = |choice: Choice| BoxScore {
            points: choice.points,
            yacht_bonus: choice.yacht_bonus,
        };
        let choices = self.current().card.choices(&dice);
        choices
            .map(|choice| (choice.category, score(choice)))
            .collect()
    }

    /// Perfect play's advice for the turn at hand, by its values.
    pub fn advice(&self, values: &StateValues) -> Result<Advice, Refusal> {
        // A full card has nothing to analyse
        if self.is_over() {
            return Err(Refusal::Over);
        }
        let analysis = Analysis::new(values, &self.current().card);
        let state = self.turn();
        let (best_hold, choices) = match state {
            TurnState::Start => (None, BTreeMap::new()),
            TurnState::Rolled { dice, .. } => {
                let best_hold = analysis.best_hold(&state);
                let choices = analysis.choices(&dice);
                (
                    best_hold.map(|hold| dice.holding(hold.faces(), self.held())),
                    choices
                        .map(|choice| (choice.category, analysis.expected_after(choice)))
                        .collect(),
                )
            }
        };
        Ok(Advice {
            expected: analysis.expected(&state),
            expected_holding: self
                .hold()
                .map(|held| analysis.expected_holding(&state, held)),
            best_hold,
            should_stop: analysis.should_stop(&state),
            choices,
            aims: analysis.aims(&state),
        })
    }

    /// Each open box's chance of being made this turn, in the card's order. With all five dice
    /// held, rolling none, whether the dice make each box as they are.
    pub fn box_odds(&self) -> Vec<BoxChance> {
        let card = &self.current().card;
        let odds = BoxOdds::new(card);
        let state = self.turn();
        let (state, held) = match self.hold() {
            Some(held) => (state, held),
            // Holding all five is rolling none: the dice as they are
            None => {
                let as_they_are = match state {
                    TurnState::Rolled { dice, .. } => TurnState::Rolled {
                        dice,
                        rolls_left: 0,
                    },
                    TurnState::Start => TurnState::Start,
                };
                (as_they_are, HoldIndex::NOTHING)
            }
        };
        let open = Category::all().filter(|&category| card.is_open(category));
        open.map(|category| odds.chance(category, &state, held))
            .collect()
    }
}
