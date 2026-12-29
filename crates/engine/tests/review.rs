use engine::analysis::Analysis;
use engine::review::{TurnReview, review};
use game::Category::{Chance, Upper};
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
    (review(&game, 0, &VALUES), game.players()[0].card.total())
}

#[test]
fn perfect_play_gives_nothing_away() {
    let (rounds, _) = reviewed(1, false);
    assert_eq!(rounds.len(), 13);
    for roll in rounds.iter().flat_map(|turn| &turn.rolls) {
        assert_eq!(roll.made, roll.best);
    }
}

#[test]
fn the_final_score_is_perfect_plays_plus_luck_less_what_was_given_away() {
    let (rounds, total) = reviewed(2, true);
    let (mut luck, mut given_away) = (0.0, 0.0);
    for turn in &rounds {
        luck += turn.luck.points;
        for roll in &turn.rolls {
            given_away += roll.best.expected - roll.made.expected;
        }
    }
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
    assert!(review(&game, 0, &VALUES).is_empty(), "nothing decided yet");
    // Rerolling the three sixes, holding the 2
    let two = [false, false, true, false, false];
    game.roll(two).expect("the second roll");
    let rounds = review(&game, 0, &VALUES);
    assert_eq!(rounds.len(), 1);
    assert_eq!(rounds[0].rolls.len(), 1);
    let first = rounds[0].rolls[0];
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
    let rounds = review(&game, 0, &VALUES);
    let first = rounds[0].rolls[0];
    assert_eq!(first.made.decision, Decision::Score { category: Chance });
    let three_sixes = [true, true, false, true, false];
    assert_eq!(first.best.decision, Decision::Roll { held: three_sixes });
    assert!(first.best.expected > first.made.expected + 1.0, "{first:?}");
}

#[test]
fn each_player_has_a_review_of_their_own() {
    let mut chosen = [[One; 5], [Two; 5], [Three; 5], [Four; 5]]
        .into_iter()
        .flatten();
    let faces = move || chosen.next().expect("a face chosen");
    let players = vec![Player::new("Ann", None), Player::new("Bob", None)];
    let mut game = Game::new(players, faces);
    for face in [One, Two, Three, Four] {
        game.roll([false; 5]).expect("the first roll");
        game.score(Upper(face)).expect("an open box");
    }
    for (player, faces) in [(0, [One, Three]), (1, [Two, Four])] {
        let rounds = review(&game, player, &VALUES);
        let dice: Vec<Dice> = rounds.iter().map(|turn| turn.rolls[0].dice).collect();
        assert_eq!(dice, faces.map(|face| Dice::new([face; 5])));
    }
}
