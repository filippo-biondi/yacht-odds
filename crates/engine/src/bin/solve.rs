//! Solves every state for perfect play and writes their values to a file, for the app to load
//! rather than solve: `cargo run --release --bin solve -- values.bin`.

use std::time::Instant;

use engine::solver::StateValues;

fn main() -> std::io::Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "values.bin".to_owned());
    let start = Instant::now();
    let values = StateValues::solve();
    std::fs::write(&path, values.to_bytes())?;
    let seconds = start.elapsed().as_secs_f64();
    eprintln!("Solved in {seconds:.1} s, and written to {path}");
    Ok(())
}
