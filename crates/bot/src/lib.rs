//! Bots that play by the values of perfect play: the optimal one always makes the best move, the
//! others a worse one the likelier the fewer points it gives away.

use engine::analysis::Analysis;
use engine::solver::StateValues;
use engine::state::State;
use game::{Bot, Game, Held, Move, Refusal, TurnState};

/// The next move of the bot whose turn it is, by the values of perfect play, for the app to show
/// and then make: the dice it holds, before they roll. A bot that isn't optimal draws on
/// `random` for numbers from 0 to 1.
pub fn next_move(
    game: &Game,
    values: &StateValues,
    random: impl FnMut() -> f64,
) -> Result<Move, Refusal> {
    // A full card has nothing to analyse
    if game.is_over() {
        return Err(Refusal::Over);
    }
    let player = game.current();
    let bot = player.bot.ok_or(Refusal::NotABot)?;
    let analysis = Analysis::new(values, State::of(&player.card));
    Ok(choose(
        bot,
        &analysis,
        &game.turn(),
        game.last_held(),
        random,
    ))
}

/// A bot's move from where the turn is, holding first the dice `held` for the last roll. A bot
/// that isn't optimal draws on `random` for numbers from 0 to 1.
fn choose(
    bot: Bot,
    analysis: &Analysis,
    state: &TurnState,
    held: Held,
    random: impl FnMut() -> f64,
) -> Move {
    match temperature(bot) {
        Some(temperature) => pick(analysis.moves(state, held), temperature, random),
        None => analysis.best_move(state, held),
    }
}

/// How many points a move may give away, more or less, for the bot to still make it: none for the
/// optimal bot, which always makes the best.
fn temperature(bot: Bot) -> Option<f64> {
    match bot {
        Bot::Easy => Some(3.0),
        Bot::Medium => Some(1.0),
        Bot::Optimal => None,
    }
}

/// One of some moves, each as likely as e^(points it gives away / temperature).
fn pick(moves: Vec<(Move, f64)>, temperature: f64, mut random: impl FnMut() -> f64) -> Move {
    let best = moves
        .iter()
        .map(|(_, worth)| *worth)
        .fold(f64::NEG_INFINITY, f64::max);
    let weight = |worth: f64| ((worth - best) / temperature).exp();
    let total: f64 = moves.iter().map(|(_, worth)| weight(*worth)).sum();
    // A point along the moves' weights laid end to end, and the move it falls on
    let mut left = random() * total;
    let mut picked = None;
    for (next, worth) in moves {
        picked = Some(next);
        left -= weight(worth);
        if left <= 0.0 {
            break;
        }
    }
    // Should rounding leave a little over, the last move
    picked.expect("a bot always has a move")
}
