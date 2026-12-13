use engine::Dice;
use engine::Face::*;
use engine::rolls::rolls;

#[test]
fn counts_hands_and_holds() {
    assert_eq!(rolls().hands.len(), 252);
    assert_eq!(rolls().holds.len(), 462);
}

#[test]
fn each_hold_rolls_to_chances_summing_to_one() {
    for (hold, held) in rolls().holds.iter().enumerate() {
        let outcomes = rolls().outcomes(hold);
        let chance: f64 = outcomes.iter().map(|o| o.chance).sum();
        assert!((chance - 1.0).abs() < 1e-12, "{held:?}: {chance}");
        // And the ways count every way the dice not held can fall
        let ways: u32 = outcomes.iter().map(|o| o.ways).sum();
        assert_eq!(ways, 6u32.pow(5 - held.len() as u32));
    }
}

#[test]
fn rolling_one_die_gives_six_hands_alike() {
    let outcomes = rolls().outcomes(rolls().hold(&[Six, Six, Six, Six]));
    assert_eq!(outcomes.len(), 6);
    assert!(outcomes.iter().all(|o| o.ways == 1));
}

#[test]
fn a_hand_holds_each_of_its_subsets_once() {
    assert_eq!(
        rolls()
            .holds_of(rolls().hand(&Dice::new([One, Two, Three, Four, Six])))
            .len(),
        32
    );
    assert_eq!(
        rolls().holds_of(rolls().hand(&Dice::new([Four; 5]))).len(),
        6
    );
}

#[test]
fn finds_dice_in_any_order() {
    assert_eq!(
        rolls().hand(&Dice::new([Six, One, Three, Three, Two])),
        rolls().hand(&Dice::new([One, Two, Three, Three, Six]))
    );
    assert_eq!(rolls().holds[rolls().hold(&[Five, Two])], vec![Two, Five]);
    assert!(rolls().holds[rolls().hold(&[])].is_empty());
}
