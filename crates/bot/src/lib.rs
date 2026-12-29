//! Bots that play by the values of perfect play: the optimal one always makes the best
//! decision, the others a worse one the likelier the fewer points it gives away.

use engine::analysis::Analysis;
use engine::solver::StateValues;
use engine::state::State;
use game::{Bot, Decision, Game, Held, Refusal, TurnState};

/// What the bot whose turn it is decides next, by the values of perfect play, for the app to show
/// and then make: the dice it holds, before they roll. A bot that isn't optimal draws on
/// `random` for numbers from 0 to 1.
pub fn next_decision(
    game: &Game,
    values: &StateValues,
    random: impl FnMut() -> f64,
) -> Result<Decision, Refusal> {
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

/// What a bot decides where the turn is, holding first the dice `held` for the last roll. A bot
/// that isn't optimal draws on `random` for numbers from 0 to 1.
fn choose(
    bot: Bot,
    analysis: &Analysis,
    state: &TurnState,
    held: Held,
    random: impl FnMut() -> f64,
) -> Decision {
    match temperature(bot) {
        Some(temperature) => pick(analysis.decisions(state, held), temperature, random),
        None => analysis.best_decision(state, held),
    }
}

/// How many points a decision may give away, more or less, for the bot to still make it: none for
/// the optimal bot, which always makes the best.
fn temperature(bot: Bot) -> Option<f64> {
    match bot {
        Bot::Easy => Some(3.0),
        Bot::Medium => Some(1.0),
        Bot::Optimal => None,
    }
}

/// One of some decisions, each as likely as e^(points it gives away / temperature).
fn pick(
    decisions: Vec<(Decision, f64)>,
    temperature: f64,
    mut random: impl FnMut() -> f64,
) -> Decision {
    let best = decisions
        .iter()
        .map(|(_, worth)| *worth)
        .fold(f64::NEG_INFINITY, f64::max);
    let weight = |worth: f64| ((worth - best) / temperature).exp();
    let total: f64 = decisions.iter().map(|(_, worth)| weight(*worth)).sum();
    // A point along the decisions' weights laid end to end, and the one it falls on
    let mut left = random() * total;
    let mut picked = None;
    for (decision, worth) in decisions {
        picked = Some(decision);
        left -= weight(worth);
        if left <= 0.0 {
            break;
        }
    }
    // Should rounding leave a little over, the last one
    picked.expect("a bot always has something to decide")
}
