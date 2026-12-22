use std::sync::LazyLock;

use engine::advice::bonus_chance;
use engine::analysis::Analysis;
use engine::solver::StateValues;
use engine::state::State;
use game::Face::*;
use game::{Face, Game, Move, Player, ScoreCard};

/// Solved once for all the tests here: a few seconds.
static VALUES: LazyLock<StateValues> = LazyLock::new(StateValues::solve);

/// Plays a game to its end by perfect play.
fn play(game: &mut Game) {
    while !game.is_over() {
        let analysis = Analysis::new(&VALUES, State::of(&game.current().card));
        let played = match analysis.best_move(&game.turn(), [false; 5]) {
            Move::Roll { held } => game.roll(held),
            Move::Score(category) => game.score(category),
        };
        played.expect("perfect play's move");
    }
}

#[test]
fn the_chance_is_how_often_perfect_play_wins_the_bonus() {
    let chance = VALUES.bonus_chance(State::of(&ScoreCard::default()));
    // The faces of a plain generator, the same on every run
    let mut seed: u64 = 1;
    let mut won = 0;
    let games = 2000;
    for _ in 0..games {
        let mut game = Game::new(vec![Player::new("Ann", None)], || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            Face::ALL[(seed >> 32) as usize % 6]
        });
        play(&mut game);
        won += u32::from(game.players()[0].card.totals().upper_bonus > 0);
    }
    let often = f64::from(won) / f64::from(games);
    // Three standard deviations of so many games
    assert!((often - chance).abs() < 0.032, "{often} for {chance}");
}

#[test]
fn the_dice_held_move_the_chance() {
    // Three sixes, a four and a five, then only sixes
    let mut first = [Six, Six, Six, Four, Five].into_iter();
    let mut game = Game::new(vec![Player::new("Ann", None)], || {
        first.next().unwrap_or(Six)
    });
    let chance = |game: &Game, held| bonus_chance(game, held, &VALUES).expect("a turn");
    let start = chance(&game, [false; 5]);
    assert_eq!(start.holding, start.perfect, "nothing to hold yet");

    game.roll([false; 5]).expect("the first roll");
    let sixes = chance(&game, [true, true, true, false, false]);
    let others = chance(&game, [false, false, false, true, true]);
    assert!(start.perfect < sixes.perfect, "{start:?} {sixes:?}");
    assert_eq!(sixes.holding, sixes.perfect, "perfect play's hold");
    assert!(others.holding < sixes.holding, "{others:?} {sixes:?}");
    // Holding all five is scoring them as they are, which loses the rolls left
    let all = chance(&game, [true; 5]);
    assert!(all.holding < all.perfect, "{all:?}");
}

#[test]
fn a_bonus_won_is_sure_and_one_lost_has_no_chance() {
    let after = |card: &str| {
        let card: ScoreCard = serde_json::from_str(card).expect("a card");
        VALUES.bonus_chance(State::of(&card))
    };
    assert_eq!(
        after(r#"{"scores":{"sixes":30,"fives":25,"fours":8},"yachtBonuses":0}"#),
        1.0
    );
    assert_eq!(
        after(r#"{"scores":{"sixes":0,"fives":0},"yachtBonuses":0}"#),
        0.0
    );
}
