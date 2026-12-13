use engine::Face::*;
use engine::odds::Goal;
use engine::rolls::ROLLS;
use engine::{Category, Dice};

#[test]
fn five_alike_come_in_a_turn_as_the_solver_finds() {
    // The solver's Yacht box alone is worth 50 times this chance
    let yacht = Goal::new(Dice::is_yacht).turn();
    assert!((yacht.value() - 0.046_028_643).abs() < 1e-9, "{yacht:?}");
    assert_eq!(yacht.out_of, 6u64.pow(15));
}

#[test]
fn a_goal_always_or_never_made_is_sure_or_hopeless() {
    let always = Goal::new(|_| true).turn();
    assert_eq!(always.ways, always.out_of);
    assert_eq!(Goal::new(|_| false).turn().ways, 0);
}

#[test]
fn four_alike_held_make_five_one_time_in_six() {
    let yacht = Goal::new(Dice::is_yacht);
    let chance = yacht.holding(&[Six, Six, Six, Six], 1);
    assert_eq!(chance.ways * 6, chance.out_of);
    // With two rolls, both missing 5 ways in 6
    let chance = yacht.holding(&[Six, Six, Six, Six], 2);
    assert_eq!(chance.ways * 36, chance.out_of * 11);
}

#[test]
fn dice_are_as_likely_as_their_best_hold() {
    let straight = Goal::new(|dice| dice.score(Category::LargeStraight) > 0);
    for (hand, dice) in ROLLS.hands.iter().enumerate() {
        assert_eq!(
            straight.with_dice(dice, 0).ways,
            u64::from(dice.score(Category::LargeStraight) > 0)
        );
        for rolls_left in 1..=2 {
            let best = ROLLS
                .holds_of(hand)
                .iter()
                .map(|&hold| straight.holding(&ROLLS.holds[hold], rolls_left).ways)
                .max();
            assert_eq!(Some(straight.with_dice(dice, rolls_left).ways), best);
        }
    }
}
