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
