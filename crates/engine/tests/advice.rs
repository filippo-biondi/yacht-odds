use engine::advice::{advice, box_odds, valued};
use engine::analysis::Analysis;
use game::Category::*;
use game::Face::*;
use game::{Decision, Game, Player, Refusal};

use crate::VALUES;

/// A game of one person whose first roll is 1 2 3 4 5, the later ones all sixes.
fn rolled_a_straight() -> Game<'static> {
    let mut chosen = [One, Two, Three, Four, Five].into_iter();
    let faces = move || chosen.next().unwrap_or(Six);
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    game.roll([false; 5]).expect("the first roll");
    game
}

#[test]
fn the_advice_is_perfect_plays_decision() {
    let game = rolled_a_straight();
    let advice_now = advice(&game, [false; 5], &VALUES).expect("a turn to advise");
    let analysis = Analysis::new(&VALUES, &game.current().card);
    assert_eq!(
        advice_now.best,
        analysis.best_decision(&game.turn(), [false; 5])
    );
    // Scoring the straight is worth more than anything else
    let straight = Decision::Score {
        category: LargeStraight,
    };
    assert_eq!(advice_now.best.decision, straight);
    let expected = |decision| {
        let valued = valued(&game, decision, &VALUES).expect("a turn to decide in");
        valued.expected
    };
    assert_eq!(expected(straight), advice_now.best.expected);
    let rolling = expected(Decision::Roll { held: [false; 5] });
    assert!(rolling < advice_now.best.expected, "{rolling}");
    let wasted = expected(Decision::Score { category: Yacht });
    assert!(wasted < rolling, "{wasted}");
    // A game over has no turn to advise
    let mut over = Game::new(vec![Player::new("Ann", None)], || Six);
    while !over.is_over() {
        let analysis = Analysis::new(&VALUES, &over.current().card);
        let played = match analysis.best_decision(&over.turn(), [false; 5]).decision {
            Decision::Roll { held } => over.roll(held),
            Decision::Score { category } => over.score(category),
        };
        played.expect("a decision the rules take");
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
