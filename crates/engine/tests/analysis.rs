use std::sync::LazyLock;

use engine::Category::*;
use engine::Face::*;
use engine::analysis::{Analysis, RollLuck};
use engine::numbered::HoldIndex;
use engine::odds::Chance;
use engine::rolls::ROLLS;
use engine::solver::StateValues;
use engine::{Choice, Dice, Face, ScoreCard, TurnState};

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
fn dice_after_the_last_roll_are_worth_their_best_choice() {
    let card = midgame();
    let analysis = Analysis::new(&VALUES, &card);
    for dice in &ROLLS.hands {
        let best = card
            .choices(dice)
            .map(|choice| analysis.expected_after(choice))
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            (analysis.expected(&rolled(dice, 0)) - best).abs() < 1e-9,
            "{dice:?}"
        );
    }
}

#[test]
fn dice_with_rolls_left_are_worth_their_best_hold() {
    let analysis = Analysis::new(&VALUES, &midgame());
    for rolls_left in 1..=2 {
        for (index, dice) in ROLLS.hands.numbered() {
            let best = ROLLS
                .holds_of(index)
                .iter()
                .map(|&hold_index| {
                    analysis.expected_holding(&rolled(dice, rolls_left), &ROLLS.holds[hold_index])
                })
                .fold(f64::NEG_INFINITY, f64::max);
            assert!((analysis.expected(&rolled(dice, rolls_left)) - best).abs() < 1e-9);
        }
    }
}

#[test]
fn a_turn_is_worth_its_first_roll_on_average() {
    let analysis = Analysis::new(&VALUES, &midgame());
    let first_roll = ROLLS.outcomes(HoldIndex::NOTHING).iter();
    let average: f64 = first_roll
        .map(|outcome| {
            f64::from(outcome.ways)
                * analysis.expected(&rolled(&ROLLS.hands[outcome.hand_index], 2))
        })
        .sum::<f64>()
        / 7776.0;
    assert!((analysis.expected(&TurnState::Start) - average).abs() < 1e-9);
    // And holding all five is the same as not rolling
    let dice = Dice::new([Three, Three, Three, Five, Five]);
    assert!(
        (analysis.expected_holding(&rolled(&dice, 1), &dice[..])
            - analysis.expected(&rolled(&dice, 0)))
        .abs()
            < 1e-9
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
        analysis.best_hold(&rolled(&dice, 2)),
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
fn the_best_hold_and_choice_are_worth_what_the_dice_are() {
    let card = midgame();
    let analysis = Analysis::new(&VALUES, &card);
    for dice in &ROLLS.hands {
        let best = analysis.expected_after(analysis.best_choice(dice));
        assert!((best - analysis.expected(&rolled(dice, 0))).abs() < 1e-9);
        for rolls_left in 1..=2 {
            let state = rolled(dice, rolls_left);
            let held = analysis.best_hold(&state).expect("a roll is left");
            let worth = analysis.expected_holding(&state, held);
            assert!((worth - analysis.expected(&rolled(dice, rolls_left))).abs() < 1e-9);
        }
    }
}

#[test]
fn the_turn_ends_where_perfect_play_expects_on_average() {
    let analysis = Analysis::new(&VALUES, &midgame());
    let dice = Dice::new([Two, Five, Five, Three, Five]);
    let all = |rolls: u32| 6u64.pow(5 * rolls);
    for (endings, out_of, expected) in [
        (
            analysis.endings(&TurnState::Start),
            all(3),
            analysis.expected(&TurnState::Start),
        ),
        (
            analysis.endings(&rolled(&dice, 2)),
            all(2),
            analysis.expected(&rolled(&dice, 2)),
        ),
        (
            analysis.endings(&rolled(&dice, 1)),
            all(1),
            analysis.expected(&rolled(&dice, 1)),
        ),
    ] {
        let ways: u64 = ROLLS
            .hands
            .iter()
            .map(|dice| endings.chance(dice).ways)
            .sum();
        assert_eq!(ways, out_of, "every way ends somewhere");
        let average: f64 = ROLLS
            .hands
            .iter()
            .map(|dice| endings.chance(dice).value() * analysis.expected(&rolled(dice, 0)))
            .sum();
        assert!((average - expected).abs() < 1e-6, "{average} {expected}");
    }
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

/// A roll's luck on average over every way it can fall, holding these dice.
fn average_luck(held: &[Face], luck: impl Fn(&Dice) -> RollLuck) -> f64 {
    let mut average = 0.0;
    for outcome in ROLLS.outcomes(HoldIndex::from(held)) {
        let luck = luck(&ROLLS.hands[outcome.hand_index]);
        average += f64::from(outcome.ways) * luck.points / 7776.0;
        // Each way does as well, better or worse
        assert!(luck.as_good.ways + luck.as_bad.ways >= 7776, "{luck:?}");
    }
    average
}

#[test]
fn luck_averages_nothing_over_every_way_a_roll_can_fall() {
    let analysis = Analysis::new(&VALUES, &midgame());
    let first = average_luck(&[], |dice| analysis.roll_luck(&TurnState::Start, &[], dice));
    assert!(first.abs() < 1e-9, "{first}");
    let held = [Five, Five];
    let before = rolled(&Dice::new([Five, One, Five, Two, Three]), 2);
    let average = average_luck(&held, |dice| analysis.roll_luck(&before, &held, dice));
    assert!(average.abs() < 1e-9, "{average}");
}

#[test]
fn rolling_the_fifth_alike_is_as_lucky_as_one_in_six() {
    let analysis = Analysis::new(&VALUES, &midgame());
    let before = rolled(&Dice::new([Six, Six, One, Six, Six]), 1);
    let luck = analysis.roll_luck(&before, &[Six; 4], &Dice::new([Six; 5]));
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
