use std::collections::BTreeMap;

use engine::HoldIndex;
use engine::odds::{BoxOdds, Goal, Target};
use engine::state::State;
use game::Category::*;
use game::Face::*;
use game::{Category, Dice, Face, ScoreCard, TurnState};

/// Dice rolled, with these rolls left.
fn rolled(dice: &Dice, rolls_left: usize) -> TurnState {
    TurnState::Rolled {
        dice: *dice,
        rolls_left,
    }
}

/// These dice held, four at most.
fn held(faces: &[Face]) -> HoldIndex {
    HoldIndex::new(faces).expect("four dice at most")
}

/// Dice an empty card can score in a box for points.
fn made_on_an_empty_card(category: Category) -> Target {
    Target::Made {
        category,
        state: State::of(&ScoreCard::default()),
    }
}

#[test]
fn five_alike_come_in_a_turn_as_the_solver_finds() {
    // The solver's Yacht box alone is worth 50 times this chance
    let yacht = Goal::new(made_on_an_empty_card(Yacht)).chance(&TurnState::Start);
    assert!((yacht.value() - 0.046_028_643).abs() < 1e-9, "{yacht:?}");
    assert_eq!(yacht.out_of, 6u64.pow(15));
}

#[test]
fn a_goal_always_or_never_made_is_sure_or_hopeless() {
    let always = Goal::new(made_on_an_empty_card(Chance)).chance(&TurnState::Start);
    assert_eq!(always.ways, always.out_of);
    assert_eq!(
        Goal::new(Target::AtLeast {
            face: Six,
            count: 6
        })
        .chance(&TurnState::Start)
        .ways,
        0
    );
}

#[test]
fn four_alike_held_make_five_one_time_in_six() {
    let yacht = Goal::new(made_on_an_empty_card(Yacht));
    let dice = Dice::new([Six, Six, Six, Six, One]);
    let chance = yacht.chance_holding(&rolled(&dice, 1), held(&[Six, Six, Six, Six]));
    assert_eq!(chance.ways * 6, chance.out_of);
    // With two rolls, both missing 5 ways in 6
    let chance = yacht.chance_holding(&rolled(&dice, 2), held(&[Six, Six, Six, Six]));
    assert_eq!(chance.ways * 36, chance.out_of * 11);
}

/// A card with these points in these boxes, the others open, loaded as a card saved is.
fn card(filled: &[(Category, u16)]) -> ScoreCard {
    let scores: BTreeMap<Category, u16> = filled.iter().copied().collect();
    let saved = serde_json::json!({ "scores": scores, "yachtBonuses": 0 });
    serde_json::from_value(saved).expect("a card")
}

#[test]
fn the_yacht_box_is_as_likely_as_five_alike_and_chance_is_sure() {
    let odds = BoxOdds::new(&ScoreCard::default());
    let yacht = odds.chance(Yacht, &TurnState::Start, HoldIndex::NOTHING);
    assert_eq!(
        yacht.chance_holding,
        Goal::new(made_on_an_empty_card(Yacht)).chance(&TurnState::Start)
    );
    assert_eq!(yacht.at_least, None);
    let chance_box = odds.chance(Chance, &TurnState::Start, HoldIndex::NOTHING);
    assert!(chance_box.chance_holding.is_sure());
    // Nothing is held yet: an upper box aims at the bonus's three
    assert_eq!(
        odds.chance(Upper(Six), &TurnState::Start, HoldIndex::NOTHING)
            .at_least,
        Some(3)
    );
}

#[test]
fn three_of_a_face_held_aim_an_upper_box_at_four() {
    let odds = BoxOdds::new(&ScoreCard::default());
    let dice = Dice::new([Six, Six, Two, Six, Five]);
    let sixes = odds.chance(Upper(Six), &rolled(&dice, 2), held(&[Six, Six, Six]));
    assert_eq!(sixes.at_least, Some(4));
    // Two dice rolled twice, for one more 6: all but the 5 × 5 × 5 × 5 ways with none
    assert_eq!(
        sixes.chance_holding.ways * 1296,
        sixes.chance_holding.out_of * (1296 - 625)
    );
    // Holding none of them, it's back to three
    assert_eq!(
        odds.chance(Upper(Six), &rolled(&dice, 2), HoldIndex::NOTHING)
            .at_least,
        Some(3)
    );
}

#[test]
fn a_yacht_makes_a_lower_box_only_where_the_joker_may_go() {
    let yacht = Dice::new([Six; 5]);
    // Its upper box open, the Joker must go there
    let odds = BoxOdds::new(&card(&[(Yacht, 50)]));
    assert_eq!(
        odds.chance(FullHouse, &rolled(&yacht, 0), HoldIndex::NOTHING)
            .chance_holding
            .ways,
        0
    );
    // Filled, it goes in a lower box at full points
    let odds = BoxOdds::new(&card(&[(Yacht, 50), (Upper(Six), 24)]));
    assert_eq!(
        odds.chance(FullHouse, &rolled(&yacht, 0), HoldIndex::NOTHING)
            .chance_holding
            .ways,
        1
    );
}

#[test]
fn a_chance_and_a_goal_say_what_they_are_about() {
    let odds = BoxOdds::new(&ScoreCard::default());
    let dice = Dice::new([Two, Two, Two, Five, One]);
    let twos = odds.chance(Upper(Two), &rolled(&dice, 1), held(&[Two, Two, Two]));
    assert_eq!((twos.category, twos.at_least), (Upper(Two), Some(4)));
    let goal = Goal::new(Target::AtLeast {
        face: Two,
        count: 4,
    });
    assert_eq!(
        goal.target(),
        Target::AtLeast {
            face: Two,
            count: 4
        }
    );
    assert_eq!(
        goal.chance_holding(&rolled(&dice, 1), held(&[Two, Two, Two])),
        twos.chance_holding
    );
}
