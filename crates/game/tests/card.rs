use std::collections::BTreeMap;

use game::Category::{self, *};
use game::Face::*;
use game::{Dice, Refusal, Rules, ScoreCard, Totals};

/// A card with these points in these boxes, the others open, loaded as a card saved is.
fn card(filled: &[(Category, u16)]) -> ScoreCard {
    let scores: BTreeMap<Category, u16> = filled.iter().copied().collect();
    let saved = serde_json::json!({ "scores": scores, "yachtBonuses": 0 });
    serde_json::from_value(saved).expect("a card")
}

#[test]
fn a_yacht_goes_anywhere_at_first_but_only_scores_in_its_boxes() {
    let card = card(&[]);
    let dice = Dice::new([Three; 5]);
    let choices = card.choices(&dice);
    assert_eq!(choices.len(), 13);
    assert_eq!(choices[&FullHouse], 0);
    assert_eq!(choices[&Yacht], 50);
    assert_eq!(choices[&Upper(Three)], 15);
    assert!(!card.earns_yacht_bonus(&dice));
}

#[test]
fn a_joker_must_go_in_its_upper_box_when_open() {
    let card = card(&[(Yacht, 50)]);
    let dice = Dice::new([Four; 5]);
    assert_eq!(card.choices(&dice), BTreeMap::from([(Upper(Four), 20)]));
    assert!(card.earns_yacht_bonus(&dice));
}

#[test]
fn a_joker_scores_full_points_in_the_lower_boxes_once_its_upper_box_is_filled() {
    let card = card(&[(Yacht, 50), (Upper(Four), 12), (FullHouse, 25)]);
    assert_eq!(
        card.choices(&Dice::new([Four; 5])),
        BTreeMap::from([
            (ThreeOfAKind, 20),
            (FourOfAKind, 20),
            (SmallStraight, 30),
            (LargeStraight, 40),
            (Chance, 20),
        ])
    );
}

#[test]
fn a_joker_takes_a_zero_in_the_upper_boxes_once_the_lower_are_full() {
    let mut filled: Vec<(Category, u16)> = Category::LOWER
        .iter()
        .map(|&category| (category, 0))
        .collect();
    filled.push((Upper(Six), 18));
    let choices = card(&filled).choices(&Dice::new([Six; 5]));
    let zero = |face| (Upper(face), 0);
    assert_eq!(
        choices,
        BTreeMap::from([zero(One), zero(Two), zero(Three), zero(Four), zero(Five)])
    );
}

#[test]
fn a_yacht_scored_zero_still_makes_a_joker_but_earns_no_bonus() {
    let card = card(&[(Yacht, 0), (Upper(Two), 4)]);
    let dice = Dice::new([Two; 5]);
    assert_eq!(card.choices(&dice).get(&LargeStraight), Some(&40));
    assert!(!card.earns_yacht_bonus(&dice));
}

#[test]
fn totals_the_bonuses() {
    let mut card = card(&[
        (Upper(One), 3),
        (Upper(Two), 6),
        (Upper(Three), 9),
        (Upper(Four), 12),
        (Upper(Five), 15),
        (Yacht, 50),
    ]);
    // A Joker, in its upper box, with the Yacht bonus
    card.score(Upper(Six), &Dice::new([Six; 5]))
        .expect("an open box");
    assert_eq!(card.upper_sum(), 75);
    assert_eq!(card.upper_bonus(), 35);
    assert_eq!(card.lower_sum(), 50);
    assert_eq!(card.total(), 75 + 35 + 50 + 100);
    let totals = Totals {
        upper: 75,
        pace: 12,
        bonus_in_reach: true,
        upper_bonus: 35,
        lower: 50,
        yacht_bonus: 100,
        total: 260,
    };
    assert_eq!(card.totals(), totals);
}

#[test]
fn the_pace_for_the_bonus_is_three_of_each_face() {
    assert_eq!(card(&[]).pace(), 0);
    assert_eq!(card(&[(Upper(Six), 24), (Chance, 20)]).pace(), 6);
    assert_eq!(card(&[(Upper(Six), 24), (Upper(Five), 5)]).pace(), -4);
}

#[test]
fn the_bonus_is_in_reach_while_five_of_each_face_left_can_make_it() {
    assert!(card(&[(Upper(Six), 0)]).bonus_in_reach());
    // 11, and 50 at most in the boxes left
    assert!(!card(&[(Upper(Six), 6), (Upper(Five), 5)]).bonus_in_reach());
}

#[test]
fn is_complete_once_every_box_is_filled() {
    let all: Vec<(Category, u16)> = Category::all().map(|category| (category, 0)).collect();
    assert!(!card(&all[1..]).is_complete());
    assert!(card(&all).is_complete());
}

#[test]
fn a_box_is_filled_once() {
    let mut card = card(&[(Chance, 20)]);
    let dice = Dice::new([One, Two, Three, Four, Six]);
    assert_eq!(card.score(Chance, &dice), Err(Refusal::NotAllowed(Chance)));
    assert_eq!(card.get(Chance), Some(20));
}

#[test]
fn a_card_is_saved_and_loaded_with_its_upper_and_lower_boxes() {
    let mut card = ScoreCard::default();
    for (category, dice) in [
        (Upper(Six), [Six, Six, Six, One, Two]),
        (Upper(One), [One, One, One, Two, Three]),
        (FullHouse, [Two, Two, Three, Three, Three]),
    ] {
        card.score(category, &Dice::new(dice)).expect("an open box");
    }
    let saved = serde_json::to_string(&card).expect("saved");
    assert_eq!(
        saved,
        r#"{"scores":{"ones":3,"sixes":18,"fullHouse":25},"yachtBonuses":0}"#
    );
    assert_eq!(
        serde_json::from_str::<ScoreCard>(&saved).expect("loaded"),
        card
    );
    assert!(serde_json::from_str::<Category>(r#""sevens""#).is_err());
}

#[cfg(feature = "web")]
#[test]
fn the_typescript_box_names_every_box_as_it_is_saved() {
    use tsify::Tsify;
    for category in Category::all() {
        let name = serde_json::to_string(&category).expect("saved");
        assert!(Category::DECL.contains(&name), "{name}");
    }
    // And no other: thirteen names, each in quotes
    assert_eq!(Category::DECL.matches('"').count(), 2 * 13);
}
