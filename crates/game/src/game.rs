//! A game: the players take turns at their cards, each turn rolling up to three times and then
//! scoring the dice in a box.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Category, Dice, Face, Held, ScoreCard, TurnState};

/// A bot, by how well it plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub enum Bot {
    Easy,
    Medium,
    Optimal,
}

/// A move in a turn: hold these dice, by their place on the table, and roll the others, or score
/// the dice in a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub enum Move {
    Roll { held: Held },
    Score(Category),
}

/// Someone at the table: a person, or a bot that plays for itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct Player {
    pub name: String,
    pub bot: Option<Bot>,
    pub card: ScoreCard,
}

impl Player {
    /// A player with an empty card.
    pub fn new(name: &str, bot: Option<Bot>) -> Player {
        Player {
            name: name.to_owned(),
            bot,
            card: ScoreCard::default(),
        }
    }
}

/// Why the game didn't take a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Every card is full.
    Over,
    /// The dice aren't rolled yet this turn.
    NotRolled,
    /// No roll is left this turn.
    NoRollLeft,
    /// All five dice are held, so none would roll.
    AllHeld,
    /// The dice can't go in this box: it's filled, or a Joker must go in another.
    NotAllowed(Category),
    /// It's a person's turn: there's no bot to play for.
    NotABot,
}

/// Why, as the player is told.
impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Refusal::Over => write!(formatter, "the game is over"),
            Refusal::NotRolled => write!(formatter, "the dice aren't rolled yet"),
            Refusal::NoRollLeft => write!(formatter, "no roll is left this turn"),
            Refusal::AllHeld => write!(formatter, "all five dice are held, so none would roll"),
            Refusal::NotABot => write!(formatter, "it's a person's turn"),
            Refusal::NotAllowed(category) => {
                let name = <&str>::from(*category);
                write!(formatter, "the dice can't go in {name}")
            }
        }
    }
}

impl std::error::Error for Refusal {}

/// A step of the game, as it happened: enough to go over each turn again, roll by roll.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub enum Step {
    /// A player rolled the dice not held, those held by their place on the table, and got these
    /// dice. Where the turn was before it comes from the steps before: the turn's start for its first
    /// roll, else the dice the roll before gave.
    Roll {
        player: usize,
        held: Held,
        dice: Dice,
    },
    /// A player scored these dice in a box.
    Score {
        player: usize,
        dice: Dice,
        category: Category,
    },
}

/// What a game is at, all that saving it keeps: the players, whose turn it is, where the turn is,
/// the dice held for its last roll, and the steps so far. The dice held for the next roll are the
/// player's choice until they roll, not the game's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "web",
    derive(tsify::Tsify),
    tsify(hashmap_as_object, missing_as_null)
)]
pub struct GameState {
    players: Vec<Player>,
    /// Whose turn it is, by their place at the table.
    current: usize,
    turn: TurnState,
    /// The dice held for the turn's last roll, by their place: none before its first.
    last_held: Held,
    /// Every step so far, the first first.
    log: Vec<Step>,
}

/// A game in play: what it's at, and where its dice's faces come from, for as long as that lasts.
pub struct Game<'a> {
    state: GameState,
    /// Each face a rolled die shows: at random in play, chosen in tests.
    random_face: Box<dyn FnMut() -> Face + 'a>,
}

impl<'a> Game<'a> {
    /// A game of these players, the first to play first, each rolled die showing the next of
    /// `random_face`.
    pub fn new(players: Vec<Player>, random_face: impl FnMut() -> Face + 'a) -> Game<'a> {
        let state = GameState {
            players,
            current: 0,
            turn: TurnState::Start,
            last_held: [false; 5],
            log: Vec::new(),
        };
        Game::resume(state, random_face)
    }

    /// A game saved, picked up again where it was, each rolled die showing the next of
    /// `random_face`.
    pub fn resume(state: GameState, random_face: impl FnMut() -> Face + 'a) -> Game<'a> {
        Game {
            state,
            random_face: Box::new(random_face),
        }
    }

    /// What the game is at, to save it.
    pub fn state(&self) -> &GameState {
        &self.state
    }

    pub fn players(&self) -> &[Player] {
        &self.state.players
    }

    /// The player whose turn it is.
    pub fn current(&self) -> &Player {
        &self.state.players[self.state.current]
    }

    pub fn turn(&self) -> TurnState {
        self.state.turn
    }

    /// The dice held for the turn's last roll, by their place: none before its first.
    pub fn last_held(&self) -> Held {
        self.state.last_held
    }

    /// Every step so far, the first first.
    pub fn log(&self) -> &[Step] {
        &self.state.log
    }

    /// Whether every card is full.
    pub fn is_over(&self) -> bool {
        self.state
            .players
            .iter()
            .all(|player| player.card.is_complete())
    }

    /// The players with the highest total, by their place at the table: more than one on a tie.
    pub fn winners(&self) -> Vec<usize> {
        let total = |player: &Player| player.card.total();
        let best = self.state.players.iter().map(total).max().unwrap_or(0);
        let mut winners = Vec::new();
        for (place, player) in self.state.players.iter().enumerate() {
            if total(player) == best {
                winners.push(place);
            }
        }
        winners
    }

    /// Rolls the dice not held, those held by their place on the table: none before the first roll.
    pub fn roll(&mut self, held: Held) -> Result<(), Refusal> {
        if self.is_over() {
            return Err(Refusal::Over);
        }
        let rolls_left = match self.state.turn {
            TurnState::Start => 3,
            TurnState::Rolled { rolls_left, .. } => rolls_left,
        };
        if rolls_left == 0 {
            return Err(Refusal::NoRollLeft);
        }
        if self.state.turn == TurnState::Start && held != [false; 5] {
            return Err(Refusal::NotRolled);
        }
        if held == [true; 5] {
            return Err(Refusal::AllHeld);
        }
        let (turn, random_face) = (self.state.turn, &mut self.random_face);
        let dice = Dice::new(std::array::from_fn(|die| match turn {
            TurnState::Rolled { dice, .. } if held[die] => dice[die],
            _ => random_face(),
        }));
        self.state.log.push(Step::Roll {
            player: self.state.current,
            held,
            dice,
        });
        self.state.turn = TurnState::Rolled {
            dice,
            rolls_left: rolls_left - 1,
        };
        self.state.last_held = held;
        Ok(())
    }

    /// Scores the dice in a box, and passes the turn to the next player.
    pub fn score(&mut self, category: Category) -> Result<(), Refusal> {
        if self.is_over() {
            return Err(Refusal::Over);
        }
        let TurnState::Rolled { dice, .. } = self.state.turn else {
            return Err(Refusal::NotRolled);
        };
        let card = &mut self.state.players[self.state.current].card;
        card.score(category, &dice)?;
        self.state.log.push(Step::Score {
            player: self.state.current,
            dice,
            category,
        });
        self.state.current = (self.state.current + 1) % self.state.players.len();
        self.state.turn = TurnState::Start;
        self.state.last_held = [false; 5];
        Ok(())
    }

    /// Each box the dice on the table may go in, with what they score there: none before the
    /// first roll.
    pub fn choices(&self) -> BTreeMap<Category, u16> {
        match self.turn() {
            TurnState::Start => BTreeMap::new(),
            TurnState::Rolled { dice, .. } => self.current().card.choices(&dice),
        }
    }
}
