use engine::HoldIndex;
use game::Face::*;

#[test]
fn a_hold_of_five_or_more_is_not_loaded() {
    for held in [5, 6] {
        let faces = serde_json::to_string(&vec![Six; held]).expect("saved");
        let error = serde_json::from_str::<HoldIndex>(&faces).expect_err("too many held");
        assert_eq!(
            error.to_string(),
            format!("{held} dice held: a hold has four at most")
        );
    }
    let four = serde_json::to_string(&[Six; 4]).expect("saved");
    assert!(serde_json::from_str::<HoldIndex>(&four).is_ok());
}
