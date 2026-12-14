use engine::Category::{self, *};
use engine::Face::{Five, Six};
use engine::scoring::scoring_dice;
use engine::{Dice, Face};

/// Dice from their pips, in order.
fn dice(pips: [u8; 5]) -> Dice {
    Dice::new(pips.map(|p| Face::try_from(p).expect("pips 1 to 6")))
}

#[test]
fn scores_each_box() {
    assert_eq!(dice([5, 5, 5, 1, 2]).score(Upper(Five)), 15);
    assert_eq!(dice([4, 4, 4, 1, 3]).score(ThreeOfAKind), 16);
    assert_eq!(dice([4, 4, 4, 1, 3]).score(FourOfAKind), 0);
    assert_eq!(dice([2, 3, 2, 3, 3]).score(FullHouse), 25);
    // Two pairs are no full house
    assert_eq!(dice([2, 3, 2, 3, 4]).score(FullHouse), 0);
    assert_eq!(dice([3, 4, 1, 2, 2]).score(SmallStraight), 30);
    assert_eq!(dice([6, 4, 3, 5, 1]).score(SmallStraight), 30);
    assert_eq!(dice([6, 4, 3, 5, 1]).score(LargeStraight), 0);
    assert_eq!(dice([6, 4, 3, 5, 2]).score(LargeStraight), 40);
    assert_eq!(dice([6, 6, 6, 6, 6]).score(Yacht), 50);
    assert_eq!(dice([6, 4, 3, 3, 1]).score(Chance), 17);
}

#[test]
fn a_yacht_is_no_full_house() {
    assert_eq!(dice([3, 3, 3, 3, 3]).score(FullHouse), 0);
}

fn counted(category: Category, pips: [u8; 5]) -> [u8; 5] {
    let dice = dice(pips);
    scoring_dice(category, &dice, false).map(u8::from)
}

#[test]
fn counts_only_the_dice_that_make_the_box() {
    assert_eq!(counted(ThreeOfAKind, [2, 5, 3, 5, 5]), [0, 1, 0, 1, 1]);
    assert_eq!(counted(FourOfAKind, [4, 4, 1, 4, 4]), [1, 1, 0, 1, 1]);
    assert_eq!(counted(Upper(Six), [2, 6, 3, 6, 1]), [0, 1, 0, 1, 0]);
    assert_eq!(counted(FullHouse, [2, 3, 2, 3, 2]), [1; 5]);
    assert_eq!(counted(Chance, [1, 2, 2, 5, 6]), [1; 5]);
}

#[test]
fn a_small_straight_counts_four_in_a_row_once() {
    // The 3 alike counts once
    assert_eq!(counted(SmallStraight, [3, 4, 3, 5, 6]), [1, 1, 0, 1, 1]);
    assert_eq!(counted(SmallStraight, [1, 2, 3, 4, 6]), [1, 1, 1, 1, 0]);
}

#[test]
fn a_joker_counts_all_five() {
    assert_eq!(
        scoring_dice(LargeStraight, &dice([3, 3, 3, 3, 3]), true),
        [true; 5]
    );
}

#[test]
fn counts_a_full_house_a_large_straight_and_a_yacht_whole() {
    assert_eq!(counted(FullHouse, [3, 5, 3, 5, 3]), [1; 5]);
    assert_eq!(counted(LargeStraight, [6, 2, 4, 3, 5]), [1; 5]);
    assert_eq!(counted(Yacht, [4; 5]), [1; 5]);
}

#[test]
fn counts_none_where_the_dice_score_nothing() {
    assert_eq!(counted(FullHouse, [2, 2, 3, 3, 4]), [0; 5]);
    assert_eq!(counted(SmallStraight, [1, 2, 3, 5, 6]), [0; 5]);
    assert_eq!(counted(ThreeOfAKind, [1, 2, 3, 4, 6]), [0; 5]);
    assert_eq!(counted(Yacht, [1, 2, 3, 4, 6]), [0; 5]);
    assert_eq!(counted(Upper(Six), [1, 2, 3, 4, 5]), [0; 5]);
}

#[test]
fn dice_that_dont_make_the_box_count_none() {
    assert_eq!(counted(ThreeOfAKind, [2, 2, 3, 4, 5]), [0; 5]);
    assert_eq!(counted(FullHouse, [2, 2, 3, 3, 5]), [0; 5]);
    assert_eq!(counted(SmallStraight, [1, 2, 3, 5, 6]), [0; 5]);
    assert_eq!(counted(Yacht, [4, 4, 4, 4, 2]), [0; 5]);
    assert_eq!(counted(Upper(Six), [2, 3, 4, 5, 1]), [0; 5]);
}
