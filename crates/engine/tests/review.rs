use std::sync::LazyLock;

use engine::analysis::Analysis;
use engine::bot::{Bot, Move};
use engine::game::{Game, Player};
use engine::review::{TurnReview, review};
use engine::solver::StateValues;
use engine::{Face, TurnState};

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
        let analysis = Analysis::new(&VALUES, &game.current().card);
        loop {
            match bot.next_move(&analysis, &game.turn(), &mut random) {
                Move::Roll { held } => {
                    // Before the first roll there are no dice to hold
                    if game.turn() != TurnState::Start {
                        game.set_hold(held).expect("a roll is left");
                    }
                    game.roll().expect("a roll is left");
                }
                Move::Score(choice) => {
                    game.score(choice.category).expect("an open box");
                    break;
                }
            }
        }
    }
    (review(&VALUES, game.log()), game.players()[0].card.total())
}

#[test]
fn perfect_play_gives_nothing_away() {
    let (turns, _) = reviewed(Bot::Optimal, 1);
    assert_eq!(turns.len(), 13);
    for turn in &turns {
        assert!(turn.choice_given_away.abs() < 1e-9, "{turn:?}");
        assert_eq!(turn.choice, turn.best_choice);
        for roll in &turn.rolls {
            assert!(roll.given_away.abs() < 1e-9, "{roll:?}");
            assert_eq!(Some(roll.held), roll.best_hold);
        }
    }
}

#[test]
fn the_final_score_is_perfect_plays_plus_luck_less_what_was_given_away() {
    let (turns, total) = reviewed(Bot::Easy, 2);
    let luck: f64 = turns.iter().map(|turn| turn.luck.points).sum();
    let rolls = turns.iter().flat_map(|turn| &turn.rolls);
    let given_away: f64 = turns.iter().map(|turn| turn.choice_given_away).sum::<f64>()
        + rolls.map(|roll| roll.given_away).sum::<f64>();
    assert!(given_away > 1.0, "{given_away}");
    // Within the rounding of the values the table keeps
    let made = 254.5877 + luck - given_away;
    assert!((made - f64::from(total)).abs() < 0.01, "{made} {total}");
}
