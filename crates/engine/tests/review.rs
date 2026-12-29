use engine::analysis::Analysis;
use engine::review::{TurnReview, review};
use game::Category::Chance;
use game::Face::{self, *};
use game::{Decision, Dice, Game, Player, TurnState};

use crate::VALUES;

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

/// A whole game of one person, gone over, with its final score: perfect play, or, if `hasty`, each
/// turn scored after its first roll in the best box for it.
fn reviewed(seed: u64, hasty: bool) -> (Vec<TurnReview>, u16) {
    let mut faces = random(seed);
    let random_face = move || Face::ALL[(faces() * 6.0) as usize];
    let mut game = Game::new(vec![Player::new("Ann", None)], random_face);
    while !game.is_over() {
        let analysis = Analysis::new(&VALUES, &game.current().card);
        let best = match game.turn() {
            TurnState::Rolled { dice, .. } if hasty => Decision::Score {
                category: analysis.best_choice(&dice),
            },
            state => analysis.best_decision(&state, game.last_held()).decision,
        };
        let played = match best {
            Decision::Roll { held } => game.roll(held),
            Decision::Score { category } => game.score(category),
        };
        played.expect("a decision the rules take");
    }
    (review(&game, &VALUES), game.players()[0].card.total())
}

#[test]
fn perfect_play_gives_nothing_away() {
    let (turns, _) = reviewed(1, false);
    assert_eq!(turns.len(), 13);
    for turn in &turns {
        for roll in &turn.rolls {
            assert_eq!(roll.made, roll.best);
        }
    }
}

#[test]
fn the_final_score_is_perfect_plays_plus_luck_less_what_was_given_away() {
    let (turns, total) = reviewed(2, true);
    let luck: f64 = turns.iter().map(|turn| turn.luck.points).sum();
    let rolls = turns.iter().flat_map(|turn| &turn.rolls);
    let given_away: f64 = rolls
        .map(|roll| roll.best.expected - roll.made.expected)
        .sum();
    assert!(given_away > 1.0, "{given_away}");
    // Within the rounding of the values the table keeps
    let made = 254.5877 + luck - given_away;
    assert!((made - f64::from(total)).abs() < 0.01, "{made} {total}");
}

#[test]
fn the_turn_in_play_is_gone_over_as_far_as_its_last_decision() {
    let mut chosen = [Six, Six, Two, Six, One].into_iter();
    let faces = move || chosen.next().unwrap_or(Six);
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    game.roll([false; 5]).expect("the first roll");
    assert!(review(&game, &VALUES).is_empty(), "nothing decided yet");
    // Rerolling the three sixes, holding the 2
    let two = [false, false, true, false, false];
    game.roll(two).expect("the second roll");
    let turns = review(&game, &VALUES);
    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].rolls.len(), 1);
    let first = turns[0].rolls[0];
    assert_eq!(first.dice, Dice::new([Six, Six, Two, Six, One]));
    assert_eq!(first.made.decision, Decision::Roll { held: two });
    let three_sixes = [true, true, false, true, false];
    assert_eq!(first.best.decision, Decision::Roll { held: three_sixes });
    assert!(first.best.expected > first.made.expected + 1.0, "{first:?}");
}

#[test]
fn stopping_too_early_shows_the_roll_that_was_best() {
    let mut chosen = [Six, Six, Two, Six, One].into_iter();
    let faces = move || chosen.next().unwrap_or(Six);
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    game.roll([false; 5]).expect("the first roll");
    game.score(Chance).expect("an open box");
    let turns = review(&game, &VALUES);
    let first = turns[0].rolls[0];
    assert_eq!(first.made.decision, Decision::Score { category: Chance });
    let three_sixes = [true, true, false, true, false];
    assert_eq!(first.best.decision, Decision::Roll { held: three_sixes });
    assert!(first.best.expected > first.made.expected + 1.0, "{first:?}");
}
