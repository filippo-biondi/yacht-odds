use std::sync::LazyLock;

use engine::analysis::Analysis;
use engine::bot::{Bot, Move};
use engine::solver::StateValues;
use engine::{Dice, Face, ScoreCard, TurnState};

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

/// The dice held, by their place, with the others rolled: all of them before the first roll.
fn roll(state: &TurnState, held: [bool; 5], random: &mut impl FnMut() -> f64) -> Dice {
    Dice::new(std::array::from_fn(|die| match state {
        TurnState::Rolled { dice, .. } if held[die] => dice[die],
        _ => Face::ALL[(random() * 6.0) as usize],
    }))
}

/// A bot's final score on average, over some games.
fn average(bot: Bot, games: u32) -> f64 {
    let mut random = random(1 + bot as u64);
    let mut total = 0;
    for _ in 0..games {
        let mut card = ScoreCard::default();
        while !card.is_complete() {
            let analysis = Analysis::new(&VALUES, &card);
            let mut state = TurnState::Start;
            let mut held_now = [false; 5];
            loop {
                match bot.next_move(&analysis, &state, held_now, &mut random) {
                    Move::Roll { held } => {
                        let rolls_left = match state {
                            TurnState::Start => 2,
                            TurnState::Rolled { rolls_left, .. } => rolls_left - 1,
                        };
                        let dice = roll(&state, held, &mut random);
                        state = TurnState::Rolled { dice, rolls_left };
                        held_now = held;
                    }
                    Move::Score(choice) => {
                        card.score(choice);
                        break;
                    }
                }
            }
        }
        total += u32::from(card.total());
    }
    f64::from(total) / f64::from(games)
}

#[test]
fn stronger_bots_score_more() {
    let [easy, medium, optimal] =
        [Bot::Easy, Bot::Medium, Bot::Optimal].map(|bot| average(bot, 300));
    assert!(
        easy < medium && medium < optimal,
        "{easy} {medium} {optimal}"
    );
    // Perfect play expects 254.6, give or take about 60 points a game
    assert!((optimal - 254.6).abs() < 15.0, "{optimal}");
}
