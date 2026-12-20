//! Solves every state for perfect play and writes their values to a file, for the app to load
//! rather than solve: `cargo run --release --bin solve -- values.bin`.

use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use engine::solver::StateValues;

fn main() -> ExitCode {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "values.bin".to_owned());
    let start = Instant::now();
    let values = StateValues::solve();
    if let Err(error) = write(Path::new(&path), &values.to_bytes()) {
        eprintln!("Couldn't write {path}: {error}");
        return ExitCode::FAILURE;
    }
    let seconds = start.elapsed().as_secs_f64();
    eprintln!("Solved in {seconds:.1} s, and written to {path}");
    ExitCode::SUCCESS
}

/// Writes the bytes to a file, making its folder first if it isn't there, as the app's `public`
/// folder isn't in a fresh checkout.
fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(path, bytes)
}
