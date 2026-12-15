use engine::Dice;
use engine::Face::*;
use engine::numbered::{HandIndex, HoldIndex};
use engine::rolls::ROLLS;

#[test]
fn counts_hands_and_holds() {
    assert_eq!(ROLLS.hands.iter().len(), 252);
    assert_eq!(ROLLS.holds.iter().len(), 462);
}

#[test]
fn each_hold_rolls_to_every_way_five_dice_can_fall() {
    for (index, held) in ROLLS.holds.numbered() {
        let ways: u32 = ROLLS.outcomes(index).iter().map(|o| o.ways).sum();
        assert_eq!(ways, 7776, "{held:?}");
    }
}

#[test]
fn rolling_one_die_gives_six_hands_alike() {
    let outcomes = ROLLS.outcomes(HoldIndex::from(&[Six, Six, Six, Six]));
    assert_eq!(outcomes.len(), 6);
    // Each in the 6^4 ways the four held can fall
    assert!(outcomes.iter().all(|o| o.ways == 1296));
}

#[test]
fn a_hand_holds_each_of_its_subsets_once() {
    assert_eq!(
        ROLLS
            .holds_of(HandIndex::from(&Dice::new([One, Two, Three, Four, Six])))
            .len(),
        32
    );
    assert_eq!(
        ROLLS.holds_of(HandIndex::from(&Dice::new([Four; 5]))).len(),
        6
    );
}

#[test]
fn finds_dice_in_any_order() {
    assert_eq!(
        HandIndex::from(&Dice::new([Six, One, Three, Three, Two])),
        HandIndex::from(&Dice::new([One, Two, Three, Three, Six]))
    );
    assert_eq!(ROLLS.holds[HoldIndex::from(&[Five, Two])], vec![Two, Five]);
    assert!(ROLLS.holds[HoldIndex::NOTHING].is_empty());
}
