use game::Category::*;
use game::Face::*;
use game::{
    Bot, Decision, Dice, Face, Game, GameLog, GameState, Player, Refusal, RollLog, ScoreCard,
    TurnLog, TurnState,
};

/// No die held, by their place, as before the first roll.
const NONE_HELD: [bool; 5] = [false; 5];

/// Numbers from 0 to 1, the same ones each run for a seed.
fn random(seed: u64) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        // Xorshift: plenty for dice
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Faces at random, the same ones each run for a seed.
fn faces(seed: u64) -> impl FnMut() -> Face {
    let mut random = random(seed);
    move || Face::ALL[(random() * 6.0) as usize]
}

#[test]
fn a_turn_rolls_three_times_at_most_then_scores_once() {
    let mut game = Game::new(vec![Player::new("Ann", None)], faces(1));
    assert_eq!(game.score(Chance), Err(Refusal::NotRolled));
    // Before the first roll there's nothing to hold
    let first_held = [true, false, false, false, false];
    assert_eq!(game.roll(first_held), Err(Refusal::NotRolled));
    for _ in 0..3 {
        assert_eq!(game.roll(NONE_HELD), Ok(()));
    }
    assert_eq!(game.roll(NONE_HELD), Err(Refusal::NoRollLeft));
    assert_eq!(game.score(Chance), Ok(()));
    assert_eq!(game.turn(), TurnState::Start);
    // The next turn, Chance is filled
    game.roll(NONE_HELD).expect("a new turn");
    assert_eq!(game.score(Chance), Err(Refusal::NotAllowed(Chance)));
}

#[test]
fn the_held_dice_stay_as_the_others_roll() {
    let mut chosen = [One, Two, Three, Four, Five, Six, Six, Six].into_iter();
    let faces = move || chosen.next().expect("a face chosen");
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    game.roll(NONE_HELD).expect("the first roll");
    game.roll([true, false, true, false, false])
        .expect("the second roll");
    let dice = Dice::new([One, Six, Three, Six, Six]);
    assert_eq!(
        game.turn(),
        TurnState::Rolled {
            dice,
            rolls_left: 1
        }
    );
    // Holding all five, none would roll
    assert_eq!(game.roll([true; 5]), Err(Refusal::AllHeld));
    // The game keeps the dice held for the last roll, until the turn is scored
    assert_eq!(game.last_held(), [true, false, true, false, false]);
    game.score(Chance).expect("an open box");
    assert_eq!(game.last_held(), NONE_HELD);
}

#[test]
fn the_log_keeps_what_was_decided_with_each_roll() {
    let mut chosen = [One, Two, Three, Four, Five, Six, Six, Six].into_iter();
    let faces = move || chosen.next().expect("a face chosen");
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    // Nothing is decided by a move refused, nor by the first roll
    assert_eq!(game.score(Chance), Err(Refusal::NotRolled));
    game.roll(NONE_HELD).expect("the first roll");
    assert!(game.log().turns.is_empty());
    let held = [true, false, true, false, false];
    game.roll(held).expect("the second roll");
    game.score(Chance).expect("an open box");
    let rolls = vec![
        RollLog {
            dice: Dice::new([One, Two, Three, Four, Five]),
            decision: Decision::Roll { held },
        },
        RollLog {
            dice: Dice::new([One, Six, Three, Six, Six]),
            decision: Decision::Score { category: Chance },
        },
    ];
    assert_eq!(game.log().turns, [TurnLog { rolls }]);
}

#[test]
fn the_log_gives_the_cards_of_the_state() {
    let players = vec![Player::new("Ann", None), Player::new("Bob", None)];
    let mut game = Game::new(players, faces(8));
    while !game.is_over() {
        game.roll(NONE_HELD).expect("the first roll");
        game.roll([true, false, false, true, false])
            .expect("the second roll");
        let (&category, _) = game.choices().first_key_value().expect("an open box");
        game.score(category).expect("an open box");
    }
    let mut cards = [ScoreCard::default(), ScoreCard::default()];
    for (number, turn) in game.log().turns.iter().enumerate() {
        let last = turn.rolls.last().expect("a roll");
        let Decision::Score { category } = last.decision else {
            panic!("a turn not scored")
        };
        cards[number % 2]
            .score(category, &last.dice)
            .expect("an open box");
    }
    for (card, player) in cards.iter().zip(game.players()) {
        assert_eq!(*card, player.card);
    }
}

#[test]
fn a_game_saved_picks_up_where_it_was() {
    let players = vec![
        Player::new("Ann", None),
        Player::new("Bob", Some(Bot::Easy)),
    ];
    let mut game = Game::new(players, faces(5));
    game.roll(NONE_HELD).expect("the first roll");
    game.roll([false, true, false, false, false])
        .expect("the second roll");
    game.score(Chance).expect("an open box");
    game.roll(NONE_HELD).expect("Bob's first roll");
    let saved = serde_json::to_string(&(game.state(), game.log())).expect("saved");
    let (state, log): (GameState, GameLog) = serde_json::from_str(&saved).expect("loaded");
    let mut resumed = Game::resume(state, log, faces(6));
    assert_eq!(resumed.state(), game.state());
    assert_eq!(resumed.log(), game.log());
    resumed
        .roll([true, false, false, false, false])
        .expect("Bob's second roll");
}

#[test]
fn the_dice_score_in_each_box_they_may_go_in() {
    let mut chosen = [One, Two, Three, Four, Five].into_iter();
    let faces = move || chosen.next().unwrap_or(Six);
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    assert!(game.choices().is_empty(), "nothing rolled yet");
    game.roll(NONE_HELD).expect("the first roll");
    let choices = game.choices();
    assert_eq!(choices.len(), 13);
    assert_eq!(choices[&LargeStraight], 40);
    assert_eq!(choices[&Chance], 15);
    assert_eq!(choices[&FourOfAKind], 0);
}

#[test]
fn the_highest_totals_win_together_on_a_tie() {
    let players = vec![Player::new("Ann", None), Player::new("Bob", None)];
    let mut game = Game::new(players, faces(7));
    assert_eq!(game.winners(), [0, 1], "a tie at nothing");
    game.roll(NONE_HELD).expect("Ann's first roll");
    game.score(Chance).expect("an open box");
    assert_eq!(game.winners(), [0]);
}
