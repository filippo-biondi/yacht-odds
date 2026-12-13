use engine::Category::{self, *};
use engine::Face::*;
use engine::state::{Boxes, State};
use engine::{Choice, ScoreCard};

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

#[test]
fn a_card_is_its_boxes_filled_upper_subtotal_and_yacht() {
    let state = card(&[(Upper(Six), 24), (Yacht, 50), (Chance, 20)]).state();
    assert_eq!(
        state.filled,
        Boxes::default().with(Upper(Six)).with(Yacht).with(Chance)
    );
    assert!(state.filled.contains(Yacht) && !state.filled.contains(Upper(Five)));
    assert_eq!(state.upper, 24);
    assert!(state.yacht_scored);
    assert!(!card(&[(Yacht, 0)]).state().yacht_scored);
}

#[test]
fn an_upper_subtotal_past_the_bonus_counts_as_63() {
    let state = card(&[(Upper(Six), 30), (Upper(Five), 25), (Upper(Four), 20)]).state();
    assert_eq!(state.upper, 63);
}

#[test]
fn every_state_has_its_own_number() {
    let empty = ScoreCard::default().state();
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
fn a_choice_that_completes_the_upper_bonus_adds_it() {
    let state = card(&[(Upper(Six), 24), (Upper(Five), 25)]).state();
    let fours = Choice {
        category: Upper(Four),
        points: 16,
        yacht_bonus: false,
    };
    let (next, gain) = state.after(fours);
    assert_eq!((next.upper, gain), (63, 16 + 35));
    assert!(next.filled.contains(Upper(Four)));
    // Once won, the bonus comes no more
    let (_, gain) = next.after(Choice {
        category: Upper(Three),
        points: 9,
        yacht_bonus: false,
    });
    assert_eq!(gain, 9);
}

#[test]
fn a_yacht_scored_for_fifty_earns_the_bonuses_after() {
    let state = ScoreCard::default().state();
    let (next, gain) = state.after(Choice {
        category: Yacht,
        points: 50,
        yacht_bonus: false,
    });
    assert!(next.yacht_scored);
    assert_eq!(gain, 50);
    let (_, gain) = next.after(Choice {
        category: Chance,
        points: 25,
        yacht_bonus: true,
    });
    assert_eq!(gain, 125);
}
