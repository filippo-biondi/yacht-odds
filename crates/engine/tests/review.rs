use std::sync::LazyLock;

use engine::Category::Chance;
use engine::Face::{self, *};
use engine::bot::{Bot, Move};
use engine::game::{Game, Player};
use engine::review::TurnReview;
use engine::solver::StateValues;

/// Solved once for all the tests here: a few seconds.
static VALUES: LazyLock<StateValues> = LazyLock::new(StateValues::solve);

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

/// A whole game of one bot, gone over, with its final score.
fn reviewed(bot: Bot, seed: u64) -> (Vec<TurnReview>, u16) {
    let mut faces = random(seed);
    let random_face = move || Face::ALL[(faces() * 6.0) as usize];
    let mut game = Game::new(vec![Player::new("Bot", Some(bot))], random_face);
    let mut random = random(seed + 1);
    while !game.is_over() {
        game.play_bot(&VALUES, &mut random).expect("a bot's move");
    }
    (game.review(&VALUES), game.players()[0].card.total())
}

#[test]
fn perfect_play_gives_nothing_away() {
    let (turns, _) = reviewed(Bot::Optimal, 1);
    assert_eq!(turns.len(), 13);
    for turn in &turns {
        let end = turn.end.expect("a turn scored");
        assert!(end.choice_given_away.abs() < 1e-9, "{turn:?}");
        assert_eq!(Move::Score(end.choice), end.best);
        for roll in &turn.rolls {
            assert!(roll.given_away.abs() < 1e-9, "{roll:?}");
            assert_eq!(Move::Roll { held: roll.held }, roll.best);
        }
    }
}

#[test]
fn the_final_score_is_perfect_plays_plus_luck_less_what_was_given_away() {
    let (turns, total) = reviewed(Bot::Easy, 2);
    let ends = turns.iter().map(|turn| turn.end.expect("a turn scored"));
    let luck: f64 = ends.clone().map(|end| end.luck.points).sum();
    let rolls = turns.iter().flat_map(|turn| &turn.rolls);
    let given_away: f64 = ends.map(|end| end.choice_given_away).sum::<f64>()
        + rolls.map(|roll| roll.given_away).sum::<f64>();
    assert!(given_away > 1.0, "{given_away}");
    // Within the rounding of the values the table keeps
    let made = 254.5877 + luck - given_away;
    assert!((made - f64::from(total)).abs() < 0.01, "{made} {total}");
}

#[test]
fn the_turn_in_play_is_gone_over_as_far_as_it_went() {
    let mut chosen = [Six, Six, Two, Six, One].into_iter();
    let faces = move || chosen.next().unwrap_or(Six);
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    assert!(game.review(&VALUES).is_empty(), "nothing rolled yet");
    game.roll().expect("the first roll");
    // Rerolling the three sixes, holding the 2
    game.toggle(2).expect("a roll is left");
    game.roll().expect("the second roll");
    let turns = game.review(&VALUES);
    assert_eq!(turns.len(), 1);
    let turn = &turns[0];
    assert_eq!(turn.end, None, "not scored yet");
    assert_eq!(turn.rolls.len(), 2);
    let second = turn.rolls[1];
    assert_eq!(second.held, [false, false, true, false, false]);
    let three_sixes = [true, true, false, true, false];
    assert_eq!(second.best, Move::Roll { held: three_sixes });
    assert!(second.given_away > 1.0, "{second:?}");
}

#[test]
fn stopping_too_early_shows_the_roll_that_was_best() {
    let mut chosen = [Six, Six, Two, Six, One].into_iter();
    let faces = move || chosen.next().unwrap_or(Six);
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    game.roll().expect("the first roll");
    game.score(Chance).expect("an open box");
    let turns = game.review(&VALUES);
    let end = turns[0].end.expect("a turn scored");
    let three_sixes = [true, true, false, true, false];
    assert_eq!(end.best, Move::Roll { held: three_sixes });
    assert!(end.choice_given_away > 1.0, "{end:?}");
}
