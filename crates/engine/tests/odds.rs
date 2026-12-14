use engine::Category::*;
use engine::Face::*;
use engine::odds::{BoxOdds, Goal, Target};
use engine::rolls::ROLLS;
use engine::{Category, Choice, Dice, ScoreCard};

/// Dice an empty card can score in a box for points.
fn made_on_an_empty_card(category: Category) -> Target {
    Target::Made {
        category,
        state: ScoreCard::default().state(),
    }
}

#[test]
fn five_alike_come_in_a_turn_as_the_solver_finds() {
    // The solver's Yacht box alone is worth 50 times this chance
    let yacht = Goal::new(made_on_an_empty_card(Yacht)).turn();
    assert!((yacht.value() - 0.046_028_643).abs() < 1e-9, "{yacht:?}");
    assert_eq!(yacht.out_of, 6u64.pow(15));
}

#[test]
fn a_goal_always_or_never_made_is_sure_or_hopeless() {
    let always = Goal::new(made_on_an_empty_card(Chance)).turn();
    assert_eq!(always.ways, always.out_of);
    assert_eq!(
        Goal::new(Target::AtLeast {
            face: Six,
            count: 6
        })
        .turn()
        .ways,
        0
    );
}

#[test]
fn four_alike_held_make_five_one_time_in_six() {
    let yacht = Goal::new(made_on_an_empty_card(Yacht));
    let dice = Dice::new([Six, Six, Six, Six, One]);
    let chance = yacht.holding(&dice, &[Six, Six, Six, Six], 1);
    assert_eq!(chance.ways * 6, chance.out_of);
    // With two rolls, both missing 5 ways in 6
    let chance = yacht.holding(&dice, &[Six, Six, Six, Six], 2);
    assert_eq!(chance.ways * 36, chance.out_of * 11);
}

#[test]
fn dice_are_as_likely_as_their_best_hold() {
    let straight = Goal::new(made_on_an_empty_card(LargeStraight));
    for (hand, dice) in ROLLS.hands.iter().enumerate() {
        assert_eq!(
            straight.best(dice, 0).ways,
            u64::from(dice.score(LargeStraight) > 0)
        );
        for rolls_left in 1..=2 {
            let best = ROLLS
                .holds_of(hand)
                .iter()
                .map(|&hold| straight.holding(dice, &ROLLS.holds[hold], rolls_left).ways)
                .max();
            assert_eq!(Some(straight.best(dice, rolls_left).ways), best);
        }
    }
}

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
fn the_yacht_box_is_as_likely_as_five_alike_and_chance_is_sure() {
    let odds = BoxOdds::new(&ScoreCard::default());
    let dice = Dice::new([One; 5]);
    let yacht = odds.chance(Yacht, &dice, &[], 3);
    assert_eq!(
        yacht.holding,
        Goal::new(made_on_an_empty_card(Yacht)).turn()
    );
    assert_eq!(yacht.at_least, None);
    let chance = odds.chance(Chance, &dice, &[], 3);
    assert_eq!(chance.holding.ways, chance.holding.out_of);
}

#[test]
fn three_of_a_face_held_aim_an_upper_box_at_four() {
    let odds = BoxOdds::new(&ScoreCard::default());
    let dice = Dice::new([Six, Six, Two, Six, Five]);
    let sixes = odds.chance(Upper(Six), &dice, &[Six, Six, Six], 2);
    assert_eq!(sixes.at_least, Some(4));
    // Two dice rolled twice, for one more 6: all but the 5 × 5 × 5 × 5 ways with none
    assert_eq!(
        sixes.holding.ways * 1296,
        sixes.holding.out_of * (1296 - 625)
    );
    // Holding none of them, it's back to three
    assert_eq!(odds.chance(Upper(Six), &dice, &[], 2).at_least, Some(3));
}

#[test]
fn a_yacht_makes_a_lower_box_only_where_the_joker_may_go() {
    let yacht = Dice::new([Six; 5]);
    // Its upper box open, the Joker must go there
    let odds = BoxOdds::new(&card(&[(Yacht, 50)]));
    assert_eq!(odds.chance(FullHouse, &yacht, &[], 0).holding.ways, 0);
    // Filled, it goes in a lower box at full points
    let odds = BoxOdds::new(&card(&[(Yacht, 50), (Upper(Six), 24)]));
    assert_eq!(odds.chance(FullHouse, &yacht, &[], 0).holding.ways, 1);
}

#[test]
fn a_chance_and_a_goal_say_what_they_are_about() {
    let odds = BoxOdds::new(&ScoreCard::default());
    let dice = Dice::new([Two, Two, Two, Five, One]);
    let twos = odds.chance(Upper(Two), &dice, &[Two, Two, Two], 1);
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
    assert_eq!(goal.holding(&dice, &[Two, Two, Two], 1), twos.holding);
}
