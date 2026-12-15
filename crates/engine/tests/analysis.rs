use std::sync::LazyLock;

use engine::Category::*;
use engine::Face::*;
use engine::analysis::Analysis;
use engine::odds::Chance;
use engine::solver::StateValues;
use engine::{Choice, Dice, Face, HoldIndex, ScoreCard, TurnState};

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

/// Dice rolled, with these rolls left.
fn rolled(dice: &Dice, rolls_left: usize) -> TurnState {
    TurnState::Rolled {
        dice: *dice,
        rolls_left,
    }
}

#[test]
fn an_empty_card_expects_perfect_plays_average() {
    let expected = Analysis::new(&VALUES, &ScoreCard::default()).expected(&TurnState::Start);
    assert!((expected - 254.5877).abs() < 1e-4, "{expected}");
}

#[test]
fn the_points_on_the_card_count_in_the_final_score() {
    let card = midgame();
    let analysis = Analysis::new(&VALUES, &card);
    let to_come = VALUES.get(card.state());
    // The table keeps the value as an f32; the analysis works it out again in f64
    assert!(
        (analysis.expected(&TurnState::Start) - f64::from(card.total()) - to_come).abs() < 1e-4
    );
}

#[test]
fn a_yacht_on_the_first_roll_goes_in_the_yacht_box_at_once() {
    let analysis = Analysis::new(&VALUES, &ScoreCard::default());
    let dice = Dice::new([Five; 5]);
    assert_eq!(analysis.best_choice(&dice).category, Yacht);
    assert!(analysis.should_stop(&rolled(&dice, 2)));
}

#[test]
fn three_alike_early_are_held_for_more() {
    let analysis = Analysis::new(&VALUES, &ScoreCard::default());
    let dice = Dice::new([Four, One, Four, Six, Four]);
    assert_eq!(
        analysis.best_hold(&rolled(&dice, 2)).map(HoldIndex::faces),
        Some(&[Four, Four, Four][..])
    );
    assert!(!analysis.should_stop(&rolled(&dice, 2)));
}

#[test]
fn before_the_first_roll_and_after_the_last_there_is_nothing_to_hold() {
    let analysis = Analysis::new(&VALUES, &midgame());
    assert!(!analysis.should_stop(&TurnState::Start));
    assert_eq!(analysis.best_hold(&TurnState::Start), None);
    let last = rolled(&Dice::new([One, Two, Three, Four, Six]), 0);
    assert!(analysis.should_stop(&last));
    assert_eq!(analysis.best_hold(&last), None);
}

#[test]
fn after_the_last_roll_the_turn_ends_in_the_best_choice() {
    let analysis = Analysis::new(&VALUES, &midgame());
    let dice = Dice::new([Four; 5]);
    let endings = analysis.endings(&rolled(&dice, 0));
    assert!(endings.chance(&dice).is_sure());
    let aims = endings.aims();
    assert_eq!(aims.len(), 1);
    assert!(aims[&analysis.best_choice(&dice).category].is_sure());
}

#[test]
fn the_aims_share_every_way_the_turn_can_go() {
    let aims = Analysis::new(&VALUES, &midgame())
        .endings(&TurnState::Start)
        .aims();
    let ways: u64 = aims.values().map(|chance| chance.ways).sum();
    assert_eq!(ways, 6u64.pow(15));
}

#[test]
fn rolling_the_fifth_alike_is_as_lucky_as_one_in_six() {
    let analysis = Analysis::new(&VALUES, &midgame());
    let before = rolled(&Dice::new([Six, Six, One, Six, Six]), 1);
    let luck = analysis.roll_luck(
        &before,
        HoldIndex::new(&[Six; 4]).expect("four dice"),
        &Dice::new([Six; 5]),
    );
    assert!(luck.points > 0.0, "{luck:?}");
    // Only the Yacht does as well, in the 6^4 ways the four held fall
    assert_eq!(
        luck.as_good,
        Chance {
            ways: 1296,
            out_of: 7776
        }
    );
    assert!(luck.as_bad.is_sure());
}

#[test]
fn a_yacht_on_the_first_roll_is_as_lucky_as_a_turn_gets() {
    let analysis = Analysis::new(&VALUES, &ScoreCard::default());
    let first = analysis.roll_luck(&TurnState::Start, HoldIndex::NOTHING, &Dice::new([Five; 5]));
    let luck = analysis.turn_luck(&[first]);
    assert!((luck.points - first.points).abs() < 1e-12);
    assert!(luck.as_bad.is_sure());
    // Only the turns that end in a Yacht, of any face, do as well
    let endings = analysis.endings(&TurnState::Start);
    let yachts: u64 = Face::ALL
        .iter()
        .map(|&face| endings.chance(&Dice::new([face; 5])).ways)
        .sum();
    assert_eq!(luck.as_good.ways, yachts);
}

#[test]
fn a_turn_without_luck_lies_between_the_luckiest_and_the_unluckiest() {
    let luck = Analysis::new(&VALUES, &midgame()).turn_luck(&[]);
    assert_eq!(luck.points, 0.0);
    assert!(
        !luck.as_good.is_sure() && !luck.as_bad.is_sure(),
        "{luck:?}"
    );
    // Each way does as well, better or worse
    assert!(luck.as_good.ways + luck.as_bad.ways >= luck.as_good.out_of);
}
