use std::sync::LazyLock;

use engine::Category::*;
use engine::Face::*;
use engine::analysis::Analysis;
use engine::bot::{Bot, Move};
use engine::game::{Game, Player, Refusal, Step};
use engine::solver::StateValues;
use engine::{Choice, Dice, Face, HoldIndex, TurnState};

/// Solved once for all the tests here: a few seconds.
static VALUES: LazyLock<StateValues> = LazyLock::new(StateValues::solve);

/// Numbers from 0 to 1, the same ones each run for a seed.
fn random(seed: u64) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        // Xorshift: plenty for dice
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Faces at random, the same ones each run for a seed.
fn faces(seed: u64) -> impl FnMut() -> Face {
    let mut random = random(seed);
    move || Face::ALL[(random() * 6.0) as usize]
}

#[test]
fn a_turn_rolls_three_times_at_most_then_scores_once() {
    let mut game = Game::new(vec![Player::new("Ann", None)], faces(1));
    assert_eq!(game.score(Chance), Err(Refusal::NotRolled));
    assert_eq!(game.toggle(0), Err(Refusal::NotRolled));
    for _ in 0..3 {
        assert_eq!(game.roll(), Ok(()));
    }
    assert_eq!(game.roll(), Err(Refusal::NoRollLeft));
    // Holding is allowed, though it changes nothing
    assert_eq!(game.toggle(0), Ok(()));
    assert_eq!(game.score(Chance), Ok(()));
    assert_eq!(game.turn(), TurnState::Start);
    // The next turn, Chance is filled
    game.roll().expect("a new turn");
    assert_eq!(game.score(Chance), Err(Refusal::NotAllowed(Chance)));
}

#[test]
fn the_held_dice_stay_as_the_others_roll() {
    let mut chosen = [One, Two, Three, Four, Five, Six, Six, Six].into_iter();
    let faces = move || chosen.next().expect("a face chosen");
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    game.roll().expect("the first roll");
    game.toggle(0).expect("a roll is left");
    game.toggle(2).expect("a roll is left");
    game.roll().expect("the second roll");
    let dice = Dice::new([One, Six, Three, Six, Six]);
    assert_eq!(
        game.turn(),
        TurnState::Rolled {
            dice,
            rolls_left: 1
        }
    );
    // Holding all five, none would roll
    for die in [1, 3, 4] {
        game.toggle(die).expect("a roll is left");
    }
    assert_eq!(game.hold(), None);
    assert_eq!(game.roll(), Err(Refusal::AllHeld));
}

#[test]
fn two_bots_fill_their_cards_in_turn() {
    let bot = Some(Bot::Optimal);
    let players = vec![Player::new("Ann", bot), Player::new("Bob", bot)];
    let mut game = Game::new(players, faces(3));
    let mut bot_random = random(4);
    let mut turns = 0;
    while !game.is_over() {
        let player = game.current();
        let bot = player.bot.expect("a bot");
        let analysis = Analysis::new(&VALUES, &player.card);
        loop {
            match bot.next_move(&analysis, &game.turn(), &mut bot_random) {
                Move::Roll { held } => {
                    // Before the first roll there are no dice to hold
                    if game.turn() != TurnState::Start {
                        game.set_hold(held).expect("a roll is left");
                    }
                    game.roll().expect("a roll is left");
                }
                Move::Score(choice) => {
                    game.score(choice.category).expect("an open box");
                    break;
                }
            }
        }
        turns += 1;
    }
    assert_eq!(turns, 26);
    assert!(
        game.players()
            .iter()
            .all(|player| player.card.is_complete())
    );
    assert_eq!(game.roll(), Err(Refusal::Over));
}

#[test]
fn the_log_keeps_each_roll_and_score_in_order() {
    let mut chosen = [One, Two, Three, Four, Five, Six, Six, Six].into_iter();
    let faces = move || chosen.next().expect("a face chosen");
    let mut game = Game::new(vec![Player::new("Ann", None)], faces);
    // A move refused leaves no step
    assert_eq!(game.score(Chance), Err(Refusal::NotRolled));
    assert!(game.log().is_empty());
    game.roll().expect("the first roll");
    game.toggle(0).expect("a roll is left");
    game.toggle(2).expect("a roll is left");
    game.roll().expect("the second roll");
    game.score(Chance).expect("an open box");
    let first = Dice::new([One, Two, Three, Four, Five]);
    let second = Dice::new([One, Six, Three, Six, Six]);
    let steps = [
        Step::Roll {
            player: 0,
            held: HoldIndex::NOTHING,
            dice: first,
        },
        Step::Roll {
            player: 0,
            held: HoldIndex::new(&[One, Three]).expect("two dice"),
            dice: second,
        },
        Step::Score {
            player: 0,
            dice: second,
            choice: Choice {
                category: Chance,
                points: 22,
                yacht_bonus: false,
            },
        },
    ];
    assert_eq!(game.log(), steps);
}
