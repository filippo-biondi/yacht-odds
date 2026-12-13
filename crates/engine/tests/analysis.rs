use std::sync::LazyLock;

use engine::Category::*;
use engine::Face::*;
use engine::analysis::Analysis;
use engine::rolls::ROLLS;
use engine::solver::StateValues;
use engine::{Choice, Dice, ScoreCard};

/// Solved once for all the tests here: a few seconds.
static VALUES: LazyLock<StateValues> = LazyLock::new(StateValues::solve);

/// A card some turns into a game.
fn midgame() -> ScoreCard {
    let mut card = ScoreCard::default();
    for (category, points) in [
        (Upper(Six), 24),
        (FullHouse, 25),
        (Chance, 21),
        (Upper(Two), 6),
    ] {
        card.score(Choice {
            category,
            points,
            yacht_bonus: false,
        });
    }
    card
}

#[test]
fn an_empty_card_expects_perfect_plays_average() {
    let expected = Analysis::new(&VALUES, &ScoreCard::default()).expected();
    assert!((expected - 254.5877).abs() < 1e-4, "{expected}");
}

#[test]
fn the_points_on_the_card_count_in_the_final_score() {
    let card = midgame();
    let analysis = Analysis::new(&VALUES, &card);
    let to_come = VALUES.get(card.state());
    // The table keeps the value as an f32; the analysis works it out again in f64
    assert!((analysis.expected() - f64::from(card.total()) - to_come).abs() < 1e-4);
}

#[test]
fn dice_after_the_last_roll_are_worth_their_best_choice() {
    let card = midgame();
    let analysis = Analysis::new(&VALUES, &card);
    for dice in &ROLLS.hands {
        let best = card
            .choices(dice)
            .into_iter()
            .map(|choice| analysis.expected_after(choice))
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            (analysis.expected_with(dice, 0) - best).abs() < 1e-9,
            "{dice:?}"
        );
    }
}

#[test]
fn dice_with_rolls_left_are_worth_their_best_hold() {
    let analysis = Analysis::new(&VALUES, &midgame());
    for rolls_left in 1..=2 {
        for (hand, dice) in ROLLS.hands.iter().enumerate() {
            let best = ROLLS
                .holds_of(hand)
                .iter()
                .map(|&hold| analysis.expected_holding(&ROLLS.holds[hold], rolls_left))
                .fold(f64::NEG_INFINITY, f64::max);
            assert!((analysis.expected_with(dice, rolls_left) - best).abs() < 1e-9);
        }
    }
}

#[test]
fn a_turn_is_worth_its_first_roll_on_average() {
    let analysis = Analysis::new(&VALUES, &midgame());
    let first_roll = ROLLS.outcomes(ROLLS.hold(&[])).iter();
    let average: f64 = first_roll
        .map(|outcome| outcome.chance * analysis.expected_with(&ROLLS.hands[outcome.hand], 2))
        .sum();
    assert!((analysis.expected() - average).abs() < 1e-9);
    // And holding all five is the same as not rolling
    let dice = Dice::new([Three, Three, Three, Five, Five]);
    assert!(
        (analysis.expected_holding(&dice[..], 1) - analysis.expected_with(&dice, 0)).abs() < 1e-9
    );
}
