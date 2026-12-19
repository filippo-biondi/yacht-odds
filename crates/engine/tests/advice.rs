use std::sync::LazyLock;

use engine::Category::*;
use engine::Face::*;
use engine::advice::BoxScore;
use engine::bot::Bot;
use engine::game::{Game, Player, Refusal};
use engine::solver::StateValues;

/// Solved once for all the tests here: a few seconds.
static VALUES: LazyLock<StateValues> = LazyLock::new(StateValues::solve);

/// A game of one person whose first roll is 1 2 3 4 5, the later ones all sixes.
fn rolled_a_straight() -> Game<'static> {
    let mut chosen = [One, Two, Three, Four, Five].into_iter();
    let faces = move || chosen.next().unwrap_or(Six);
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    game.roll().expect("the first roll");
    game
}

#[test]
fn the_dice_score_in_each_box_they_may_go_in() {
    let choices = rolled_a_straight().choices();
    assert_eq!(choices.len(), 13);
    let score = |points| BoxScore {
        points,
        yacht_bonus: false,
    };
    assert_eq!(choices[&LargeStraight], score(40));
    assert_eq!(choices[&Chance], score(15));
    assert_eq!(choices[&FourOfAKind], score(0));
}

#[test]
fn the_advice_weighs_each_box_and_hold() {
    let game = rolled_a_straight();
    let advice = game.advice(&VALUES).expect("a turn to advise");
    assert!(advice.choices.keys().eq(game.choices().keys()));
    for (category, expected) in &advice.choices {
        assert!(*expected <= advice.expected + 1e-9, "{category:?}");
    }
    if !advice.should_stop {
        assert!(advice.best_hold.is_some());
    }
    // A game over has no turn to advise
    let mut over = Game::new(vec![Player::new("Bot", Some(Bot::Optimal))], || Six);
    while !over.is_over() {
        over.play_bot(&VALUES, || 0.5).expect("a bot's move");
    }
    assert_eq!(over.advice(&VALUES), Err(Refusal::Over));
}

#[test]
fn each_open_box_has_its_odds() {
    let mut game = Game::new(vec![Player::new("Ann", None)], || Six);
    let odds = game.box_odds();
    assert_eq!(odds.len(), 13);
    assert_eq!(odds[12].category, Chance);
    assert!(odds[12].chance_holding.is_sure());
    // Holding all five, the odds are of the dice as they are: each made or not
    game.roll().expect("the first roll");
    for die in 0..5 {
        game.toggle(die).expect("a roll is left");
    }
    for chance in game.box_odds() {
        assert_eq!(chance.chance_holding.out_of, 1, "{chance:?}");
    }
}
