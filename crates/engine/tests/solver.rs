use engine::solver::{StateValues, Turn};
use engine::state::{Boxes, State};
use game::Category::{self, *};
use game::ScoreCard;

/// The state with only these boxes open, the upper bonus won and no Yacht scored.
fn only_open(open: &[Category]) -> State {
    let filled = Category::all().filter(|category| !open.contains(category));
    State {
        filled: filled.fold(Boxes::default(), Boxes::with),
        upper: 63,
        yacht_scored: false,
    }
}

#[test]
fn chance_alone_is_worth_five_dice_rolled_for_the_most() {
    // Each die apart: with one roll left a die is worth 3.5; with two, hold 4 to 6, so
    // 15/6 + 3/6 × 3.5 = 4.25; with three, hold 5 and 6: 11/6 + 4/6 × 4.25 = 14/3
    let turn = Turn::new(only_open(&[Chance]), &StateValues::zeros());
    assert!((turn.ev() - 5.0 * 14.0 / 3.0).abs() < 1e-9, "{}", turn.ev());
}

#[test]
fn a_yacht_alone_is_worth_fifty_times_its_chance_in_three_rolls() {
    // Holding the most alike, five alike come in 3 rolls 4.6% of the time
    let turn = Turn::new(only_open(&[Yacht]), &StateValues::zeros());
    assert!(
        (turn.ev() / 50.0 - 0.046_028_643).abs() < 1e-9,
        "{}",
        turn.ev() / 50.0
    );
}

#[test]
fn perfect_play_averages_254_5877_points() {
    let values = StateValues::solve();
    let average = values.get(State::of(&ScoreCard::default()));
    assert!((average - 254.5877).abs() < 1e-4, "{average}");
}

#[test]
fn the_values_kept_as_bytes_come_back_the_same() {
    let values = StateValues::solve();
    let bytes = values.to_bytes();
    assert_eq!(bytes.len(), State::COUNT * 6);
    let back = StateValues::from_bytes(&bytes).expect("a value for each state");
    assert!(back.to_bytes() == bytes);
    assert!(StateValues::from_bytes(&bytes[1..]).is_none());
}
