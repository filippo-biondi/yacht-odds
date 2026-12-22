use std::sync::LazyLock;

use engine::advice::{advice, box_odds};
use engine::analysis::Analysis;
use engine::solver::StateValues;
use engine::state::State;
use game::Category::*;
use game::Face::*;
use game::{Game, Move, Player, Refusal};

/// Solved once for all the tests here: a few seconds.
static VALUES: LazyLock<StateValues> = LazyLock::new(StateValues::solve);

/// A game of one person whose first roll is 1 2 3 4 5, the later ones all sixes.
fn rolled_a_straight() -> Game<'static> {
    let mut chosen = [One, Two, Three, Four, Five].into_iter();
    let faces = move || chosen.next().unwrap_or(Six);
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    game.roll([false; 5]).expect("the first roll");
    game
}

#[test]
fn the_advice_is_perfect_plays_move_and_final_score() {
    let game = rolled_a_straight();
    let advice_now = advice(&game, [false; 5], &VALUES).expect("a turn to advise");
    let analysis = Analysis::new(&VALUES, State::of(&game.current().card));
    assert_eq!(
        advice_now.best,
        analysis.best_move(&game.turn(), [false; 5])
    );
    // Nothing on the card yet: the final score is all to come
    assert_eq!(advice_now.expected, analysis.expected(&game.turn()));
    // Rerolling them all is worth no more than the best move
    let holding_none = advice_now.expected_holding.expect("dice to roll");
    assert!(holding_none <= advice_now.expected + 1e-9, "{holding_none}");
    // Of the boxes, all open, the best is worth what the best move is: scoring the straight
    assert_eq!(advice_now.expected_scoring.len(), 13);
    assert_eq!(
        advice_now.expected_scoring[&LargeStraight],
        advice_now.expected
    );
    let worst = advice_now.expected_scoring[&Yacht];
    assert!(worst < advice_now.expected, "{worst}");
    // A game over has no turn to advise
    let mut over = Game::new(vec![Player::new("Ann", None)], || Six);
    while !over.is_over() {
        let analysis = Analysis::new(&VALUES, State::of(&over.current().card));
        let played = match analysis.best_move(&over.turn(), [false; 5]) {
            Move::Roll { held } => over.roll(held),
            Move::Score(category) => over.score(category),
        };
        played.expect("perfect play's move");
    }
    assert_eq!(advice(&over, [false; 5], &VALUES), Err(Refusal::Over));
}

#[test]
fn each_open_box_has_its_odds() {
    let mut game = Game::new(vec![Player::new("Ann", None)], || Six);
    let odds = box_odds(&game, [false; 5]);
    assert_eq!(odds.len(), 13);
    assert_eq!(odds[12].category, Chance);
    assert!(odds[12].chance_holding.is_sure());
    // Holding all five, the odds are of the dice as they are: each made or not
    game.roll([false; 5]).expect("the first roll");
    for chance in box_odds(&game, [true; 5]) {
        assert_eq!(chance.chance_holding.out_of, 1, "{chance:?}");
    }
}
