use engine::Dice;
use engine::Face::*;
use engine::rolls::ROLLS;

#[test]
fn counts_hands_and_holds() {
    assert_eq!(ROLLS.hands.len(), 252);
    assert_eq!(ROLLS.holds.len(), 462);
}

#[test]
fn each_hold_rolls_to_every_way_five_dice_can_fall() {
    for (hold, held) in ROLLS.holds.iter().enumerate() {
        let ways: u32 = ROLLS.outcomes(hold).iter().map(|o| o.ways).sum();
        assert_eq!(ways, 7776, "{held:?}");
    }
}

#[test]
fn rolling_one_die_gives_six_hands_alike() {
    let outcomes = ROLLS.outcomes(ROLLS.hold(&[Six, Six, Six, Six]));
    assert_eq!(outcomes.len(), 6);
    // Each in the 6^4 ways the four held can fall
    assert!(outcomes.iter().all(|o| o.ways == 1296));
}

#[test]
fn a_hand_holds_each_of_its_subsets_once() {
    assert_eq!(
        ROLLS
            .holds_of(ROLLS.hand(&Dice::new([One, Two, Three, Four, Six])))
            .len(),
        32
    );
    assert_eq!(ROLLS.holds_of(ROLLS.hand(&Dice::new([Four; 5]))).len(), 6);
}

#[test]
fn finds_dice_in_any_order() {
    assert_eq!(
        ROLLS.hand(&Dice::new([Six, One, Three, Three, Two])),
        ROLLS.hand(&Dice::new([One, Two, Three, Three, Six]))
    );
    assert_eq!(ROLLS.holds[ROLLS.hold(&[Five, Two])], vec![Two, Five]);
    assert!(ROLLS.holds[ROLLS.hold(&[])].is_empty());
}
