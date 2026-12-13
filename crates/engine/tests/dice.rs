use engine::Dice;
use engine::Face::*;

#[test]
fn knows_its_faces_counts_and_longest_run() {
    let dice = Dice::new([Two, Five, Three, Four, Five]);
    assert_eq!(dice[1], Five);
    assert_eq!(dice.count(Five), 2);
    assert_eq!(dice.count(Six), 0);
    assert_eq!(dice.longest_run(), 4);
    assert_eq!(dice.sum(), 19);
    assert!(!dice.is_yacht());
    assert!(Dice::new([Six; 5]).is_yacht());
    assert!(dice.in_longest_run(Three) && !dice.in_longest_run(Six));
}

#[test]
fn holds_the_dice_already_held_first_then_from_the_left() {
    let dice = Dice::new([Four, Two, Four, Four, Four]);
    // Three 4s of four: the one not held is left out
    let held = [false, false, true, true, true];
    assert_eq!(dice.holding(&[Four, Four, Four], held), held);
    // With none held, from the left
    assert_eq!(
        dice.holding(&[Four, Two], [false; 5]),
        [true, true, false, false, false]
    );
}
