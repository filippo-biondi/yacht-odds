//! Times the solver: a turn from an empty card, and every state. Run it in release:
//! `cargo run --release --example bench`.

use engine::ScoreCard;
use engine::solver::{StateValues, Turn};
use engine::state::State;
use std::time::Instant;

fn main() {
    let layers = State::by_filled();
    let count: usize = layers.iter().map(Vec::len).sum();
    println!("states solved: {count}");
    let values = StateValues::zeros();
    let mut turn = Turn::default();
    let state = ScoreCard::default().state();
    turn.solve(&values, state);
    let start = Instant::now();
    for _ in 0..500 {
        turn.solve(&values, state);
    }
    println!(
        "µs per turn, empty card: {:.1}",
        start.elapsed().as_micros() as f64 / 500.0
    );
    let start = Instant::now();
    let values = StateValues::solve();
    println!(
        "solve all: {:.2} s, average {:.4}",
        start.elapsed().as_secs_f64(),
        values.get(state)
    );
}
