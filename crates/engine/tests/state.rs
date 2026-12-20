use std::collections::BTreeMap;

use engine::state::{Boxes, State};
use game::Category::{self, *};
use game::Face::*;
use game::{Dice, Face, Rules, ScoreCard};

/// A card with these points in these boxes, the others open, loaded as a card saved is.
fn card(filled: &[(Category, u16)]) -> ScoreCard {
    let scores: BTreeMap<Category, u16> = filled.iter().copied().collect();
    let saved = serde_json::json!({ "scores": scores, "yachtBonuses": 0 });
    serde_json::from_value(saved).expect("a card")
}

#[test]
fn a_card_is_its_boxes_filled_upper_subtotal_and_yacht() {
    let state = State::of(&card(&[(Upper(Six), 24), (Yacht, 50), (Chance, 20)]));
    assert_eq!(
        state.filled,
        Boxes::default().with(Upper(Six)).with(Yacht).with(Chance)
    );
    assert!(state.filled.contains(Yacht) && !state.filled.contains(Upper(Five)));
    assert_eq!(state.upper, 24);
    assert!(state.yacht_scored);
    assert!(!State::of(&card(&[(Yacht, 0)])).yacht_scored);
}

#[test]
fn an_upper_subtotal_past_the_bonus_counts_as_63() {
    let state = State::of(&card(&[
        (Upper(Six), 30),
        (Upper(Five), 25),
        (Upper(Four), 20),
    ]));
    assert_eq!(state.upper, 63);
}

#[test]
fn every_state_has_its_own_number() {
    let empty = State::of(&ScoreCard::default());
    assert_eq!(empty.number(), 0);
    let full = State {
        filled: Category::all().fold(Boxes::default(), Boxes::with),
        upper: 63,
        yacht_scored: true,
    };
    assert_eq!(full.number(), State::COUNT - 1);
    // Each part moves the number on its own
    let yacht = State {
        yacht_scored: true,
        ..empty
    };
    let upper = State { upper: 1, ..empty };
    let filled = State {
        filled: Boxes::default().with(Upper(One)),
        ..empty
    };
    assert_eq!(
        (yacht.number(), upper.number(), filled.number()),
        (1, 2, 128)
    );
}

#[test]
fn a_score_that_completes_the_upper_bonus_adds_it() {
    let state = State::of(&card(&[(Upper(Six), 24), (Upper(Five), 25)]));
    let fours = Dice::new([Four, Four, Four, Four, One]);
    let (next, gain) = state.score(&fours, Upper(Four));
    assert_eq!((next.upper, gain), (63, 16 + 35));
    assert!(next.filled.contains(Upper(Four)));
    // Once won, the bonus comes no more
    let threes = Dice::new([Three, Three, Three, One, Two]);
    let (_, gain) = next.score(&threes, Upper(Three));
    assert_eq!(gain, 9);
}

#[test]
fn a_yacht_scored_for_fifty_earns_the_bonuses_after() {
    let state = State::of(&ScoreCard::default());
    let fives = Dice::new([Five; 5]);
    let (next, gain) = state.score(&fives, Yacht);
    assert!(next.yacht_scored);
    assert_eq!(gain, 50);
    // The next Yacht is a Joker: in its upper box, with the bonus
    assert!(next.allowed(&fives).eq([Upper(Five)]));
    let (_, gain) = next.score(&fives, Upper(Five));
    assert_eq!(gain, 25 + 100);
}

#[test]
fn a_state_scores_the_dice_as_its_card_does() {
    let all_lower: Vec<(Category, u16)> = Category::LOWER
        .iter()
        .map(|&category| (category, 0))
        .collect();
    let cards = [
        card(&[]),
        card(&[(Yacht, 50)]),
        card(&[(Yacht, 0), (Upper(Two), 4)]),
        card(&[(Yacht, 50), (Upper(Four), 12), (FullHouse, 25)]),
        card(&[all_lower.as_slice(), &[(Upper(Six), 18)]].concat()),
    ];
    for card in &cards {
        for number in 0..6usize.pow(5) {
            let faces = std::array::from_fn(|die| Face::ALL[number / 6usize.pow(die as u32) % 6]);
            let dice = Dice::new(faces);
            for category in Category::all() {
                // The card after scoring them, and the points it gained
                let mut scored = card.clone();
                let by_card = scored
                    .score(category, &dice)
                    .ok()
                    .map(|()| (State::of(&scored), scored.total() - card.total()));
                let state = State::of(card);
                let allowed = state.allowed(&dice).any(|allowed| allowed == category);
                let by_state = allowed.then(|| state.score(&dice, category));
                assert_eq!(by_card, by_state, "{card:?} {dice:?} {category:?}");
            }
        }
    }
}
