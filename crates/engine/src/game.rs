//! A game: the players take turns at their cards, each turn rolling up to three times and then
//! scoring the dice in a box.

use serde::{Deserialize, Serialize};

use crate::analysis::Analysis;
use crate::bot::{Bot, Move};
use crate::solver::StateValues;
use crate::{Category, Choice, Dice, Face, HoldIndex, ScoreCard, TurnState};

/// Someone at the table: a person, or a bot that plays for itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub name: String,
    pub bot: Option<Bot>,
    /// Empty if not given, as for a new player.
    #[serde(default)]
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
pub enum Step {
    /// A player rolled the dice not held, those held by their place on the table, and got these
    /// dice. Where the turn was before it comes from the steps before: the turn's start for its first
    /// roll, else the dice the roll before gave.
    Roll {
        player: usize,
        held: [bool; 5],
        dice: Dice,
    },
    /// A player scored these dice in a box.
    Score {
        player: usize,
        dice: Dice,
        choice: Choice,
    },
}

/// What a game is at, all that saving it keeps: the players, whose turn it is, where the turn is,
/// which dice are held, and the steps so far.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameState {
    players: Vec<Player>,
    /// Whose turn it is, by their place at the table.
    current: usize,
    turn: TurnState,
    /// Which of the dice on the table are held, by their place: the player's choice, not where
    /// the turn is.
    held: [bool; 5],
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
            held: [false; 5],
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

    /// Which of the dice on the table are held, by their place.
    pub fn held(&self) -> [bool; 5] {
        self.state.held
    }

    /// The dice held, to value the hold: none when all five are, as that is rolling none.
    pub(crate) fn hold(&self) -> Option<HoldIndex> {
        match self.state.turn {
            TurnState::Start => Some(HoldIndex::NOTHING),
            TurnState::Rolled { dice, .. } => HoldIndex::of_dice(&dice, self.state.held),
        }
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

    /// Holds a die, or lets it go, by its place on the table.
    pub fn toggle(&mut self, die: usize) -> Result<(), Refusal> {
        self.may_hold()?;
        self.state.held[die] = !self.state.held[die];
        Ok(())
    }

    /// Holds these dice, those already held first, and lets the others go: as a bot holds.
    pub(crate) fn set_hold(&mut self, hold: HoldIndex) -> Result<(), Refusal> {
        let dice = self.may_hold()?;
        self.state.held = dice.holding(hold.faces(), self.state.held);
        Ok(())
    }

    /// The dice on the table, to hold some: any time once they're rolled, though with no roll
    /// left, holding changes nothing.
    fn may_hold(&self) -> Result<Dice, Refusal> {
        match self.state.turn {
            _ if self.is_over() => Err(Refusal::Over),
            TurnState::Start => Err(Refusal::NotRolled),
            TurnState::Rolled { dice, .. } => Ok(dice),
        }
    }

    /// Rolls the dice not held.
    pub fn roll(&mut self) -> Result<(), Refusal> {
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
        if self.hold().is_none() {
            return Err(Refusal::AllHeld);
        }
        let (turn, held, random_face) = (self.state.turn, self.state.held, &mut self.random_face);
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
        let choice = card
            .choices(&dice)
            .find(|choice| choice.category == category)
            .ok_or(Refusal::NotAllowed(category))?;
        card.score(choice);
        self.state.log.push(Step::Score {
            player: self.state.current,
            dice,
            choice,
        });
        self.state.current = (self.state.current + 1) % self.state.players.len();
        self.state.turn = TurnState::Start;
        self.state.held = [false; 5];
        Ok(())
    }

    /// Plays the next move of the bot whose turn it is, by the values of perfect play: holding dice
    /// and rolling the others, or scoring them. A bot that isn't optimal draws on `random` for
    /// numbers from 0 to 1.
    pub fn play_bot(
        &mut self,
        values: &StateValues,
        random: impl FnMut() -> f64,
    ) -> Result<(), Refusal> {
        // A full card has nothing to analyse
        if self.is_over() {
            return Err(Refusal::Over);
        }
        let player = self.current();
        let bot = player.bot.ok_or(Refusal::NotABot)?;
        let analysis = Analysis::new(values, &player.card);
        let state = self.turn();
        match bot.next_move(&analysis, &state, random) {
            Move::Roll { held } => {
                // Before the first roll there are no dice to hold
                if state != TurnState::Start {
                    self.set_hold(held)?;
                }
                self.roll()
            }
            Move::Score(choice) => self.score(choice.category),
        }
    }
}
