use engine::Category::{self, *};
use engine::Face::*;
use engine::{Choice, Dice, ScoreCard};

/// A card with these boxes filled, the others open.
fn card(filled: &[(Category, u16)]) -> ScoreCard {
    let mut card = ScoreCard::default();
    for &(category, points) in filled {
        card.score(Choice {
            category,
            points,
            yacht_bonus: false,
        });
    }
    card
}

fn joker(category: Category, points: u16) -> Choice {
    Choice {
        category,
        points,
        yacht_bonus: true,
    }
}

#[test]
fn a_yacht_goes_anywhere_at_first_but_only_scores_in_its_boxes() {
    let choices = card(&[])
        .choices(&Dice::new([Three; 5]))
        .collect::<Vec<_>>();
    assert_eq!(choices.len(), 13);
    let points = |category| {
        choices
            .iter()
            .find(|c| c.category == category)
            .unwrap()
            .points
    };
    assert_eq!(points(FullHouse), 0);
    assert_eq!(points(Yacht), 50);
    assert_eq!(points(Upper(Three)), 15);
}

#[test]
fn a_joker_must_go_in_its_upper_box_when_open() {
    let choices = card(&[(Yacht, 50)])
        .choices(&Dice::new([Four; 5]))
        .collect::<Vec<_>>();
    assert_eq!(choices, vec![joker(Upper(Four), 20)]);
}

#[test]
fn a_joker_scores_full_points_in_the_lower_boxes_once_its_upper_box_is_filled() {
    let choices = card(&[(Yacht, 50), (Upper(Four), 12), (FullHouse, 25)])
        .choices(&Dice::new([Four; 5]))
        .collect::<Vec<_>>();
    assert_eq!(
        choices,
        vec![
            joker(ThreeOfAKind, 20),
            joker(FourOfAKind, 20),
            joker(SmallStraight, 30),
            joker(LargeStraight, 40),
            joker(Chance, 20),
        ]
    );
}

#[test]
fn a_joker_takes_a_zero_in_the_upper_boxes_once_the_lower_are_full() {
    let mut filled: Vec<(Category, u16)> = Category::LOWER
        .iter()
        .map(|&category| (category, 0))
        .collect();
    filled.push((Upper(Six), 18));
    let choices = card(&filled)
        .choices(&Dice::new([Six; 5]))
        .collect::<Vec<_>>();
    let zero = |face| Choice {
        category: Upper(face),
        points: 0,
        yacht_bonus: false,
    };
    assert_eq!(
        choices,
        vec![zero(One), zero(Two), zero(Three), zero(Four), zero(Five)]
    );
}

#[test]
fn a_yacht_scored_zero_still_makes_a_joker_but_earns_no_bonus() {
    let choices = card(&[(Yacht, 0), (Upper(Two), 4)])
        .choices(&Dice::new([Two; 5]))
        .collect::<Vec<_>>();
    let straight = choices.iter().find(|c| c.category == LargeStraight);
    assert_eq!(
        straight,
        Some(&Choice {
            category: LargeStraight,
            points: 40,
            yacht_bonus: false,
        })
    );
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
    card.score(joker(Upper(Six), 30));
    assert_eq!(card.upper_sum(), 75);
    assert_eq!(card.upper_bonus(), 35);
    assert_eq!(card.lower_sum(), 50);
    assert_eq!(card.total(), 75 + 35 + 50 + 100);
}

#[test]
fn is_complete_once_every_box_is_filled() {
    let all: Vec<(Category, u16)> = Category::all().map(|category| (category, 0)).collect();
    assert!(!card(&all[1..]).is_complete());
    assert!(card(&all).is_complete());
}

#[test]
#[should_panic(expected = "already filled")]
fn a_box_is_filled_once() {
    card(&[(Chance, 20), (Chance, 10)]);
}

#[test]
fn a_card_is_saved_and_loaded_with_its_upper_and_lower_boxes() {
    let mut card = ScoreCard::default();
    for (category, points) in [(Upper(Six), 18), (Upper(One), 3), (FullHouse, 25)] {
        card.score(Choice {
            category,
            points,
            yacht_bonus: false,
        });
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
