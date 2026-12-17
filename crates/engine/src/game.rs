//! A game: the players take turns at their cards, each turn rolling up to three times and then
//! scoring the dice in a box.

use crate::bot::Bot;
use crate::{Category, Choice, Dice, Face, HoldIndex, ScoreCard, TurnState};

/// Someone at the table: a person, or a bot that plays for itself.
#[derive(Clone, Debug, PartialEq, Eq)]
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
}

/// A step of the game, as it happened: enough to go over each turn again, roll by roll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// A player rolled the dice not held and got these dice. Where the turn was before it comes from
    /// the steps before: the turn's start for its first roll, else the dice the roll before gave.
    Roll {
        player: usize,
        held: HoldIndex,
        dice: Dice,
    },
    /// A player scored these dice in a box.
    Score {
        player: usize,
        dice: Dice,
        choice: Choice,
    },
}

/// A game in play: the players, whose turn it is, where the turn is, which dice are held, the
/// steps so far, and where the dice's faces come from, for as long as that lasts.
pub struct Game<'a> {
    players: Vec<Player>,
    /// Whose turn it is, by their place at the table.
    current: usize,
    turn: TurnState,
    /// Which of the dice on the table are held, by their place: the player's choice, not where
    /// the turn is.
    held: [bool; 5],
    /// Every step so far, the first first.
    log: Vec<Step>,
    /// Each face a rolled die shows: at random in play, chosen in tests.
    random_face: Box<dyn FnMut() -> Face + 'a>,
}

impl<'a> Game<'a> {
    /// A game of these players, the first to play first, each rolled die showing the next of
    /// `random_face`.
    pub fn new(players: Vec<Player>, random_face: impl FnMut() -> Face + 'a) -> Game<'a> {
        Game {
            players,
            current: 0,
            turn: TurnState::Start,
            held: [false; 5],
            log: Vec::new(),
            random_face: Box::new(random_face),
        }
    }

    pub fn players(&self) -> &[Player] {
        &self.players
    }

    /// The player whose turn it is.
    pub fn current(&self) -> &Player {
        &self.players[self.current]
    }

    pub fn turn(&self) -> TurnState {
        self.turn
    }

    /// Which of the dice on the table are held, by their place.
    pub fn held(&self) -> [bool; 5] {
        self.held
    }

    /// The dice held, to value the hold: none when all five are, as that is rolling none.
    pub fn hold(&self) -> Option<HoldIndex> {
        match self.turn {
            TurnState::Start => Some(HoldIndex::NOTHING),
            TurnState::Rolled { dice, .. } => HoldIndex::of_dice(&dice, self.held),
        }
    }

    /// Every step so far, the first first.
    pub fn log(&self) -> &[Step] {
        &self.log
    }

    /// Whether every card is full.
    pub fn is_over(&self) -> bool {
        self.players.iter().all(|player| player.card.is_complete())
    }

    /// Holds a die, or lets it go, by its place on the table.
    pub fn toggle(&mut self, die: usize) -> Result<(), Refusal> {
        self.may_hold()?;
        self.held[die] = !self.held[die];
        Ok(())
    }

    /// Holds these dice, those already held first, and lets the others go: as a bot holds.
    pub fn set_hold(&mut self, hold: HoldIndex) -> Result<(), Refusal> {
        let dice = self.may_hold()?;
        self.held = dice.holding(hold.faces(), self.held);
        Ok(())
    }

    /// The dice on the table, to hold some: any time once they're rolled, though with no roll
    /// left, holding changes nothing.
    fn may_hold(&self) -> Result<Dice, Refusal> {
        match self.turn {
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
        let rolls_left = match self.turn {
            TurnState::Start => 3,
            TurnState::Rolled { rolls_left, .. } => rolls_left,
        };
        if rolls_left == 0 {
            return Err(Refusal::NoRollLeft);
        }
        let Some(hold) = self.hold() else {
            return Err(Refusal::AllHeld);
        };
        let (turn, held, random_face) = (self.turn, self.held, &mut self.random_face);
        let dice = Dice::new(std::array::from_fn(|die| match turn {
            TurnState::Rolled { dice, .. } if held[die] => dice[die],
            _ => random_face(),
        }));
        self.log.push(Step::Roll {
            player: self.current,
            held: hold,
            dice,
        });
        self.turn = TurnState::Rolled {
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
        let TurnState::Rolled { dice, .. } = self.turn else {
            return Err(Refusal::NotRolled);
        };
        let card = &mut self.players[self.current].card;
        let choice = card
            .choices(&dice)
            .find(|choice| choice.category == category)
            .ok_or(Refusal::NotAllowed(category))?;
        card.score(choice);
        self.log.push(Step::Score {
            player: self.current,
            dice,
            choice,
        });
        self.current = (self.current + 1) % self.players.len();
        self.turn = TurnState::Start;
        self.held = [false; 5];
        Ok(())
    }
}
