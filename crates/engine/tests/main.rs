//! The engine's tests, in one program rather than one for each file, so that they share perfect
//! play's values: solving them takes most of the time.

mod advice;
mod analysis;
mod bonus;
mod odds;
mod review;
mod rolls;
mod solver;
mod state;

use std::sync::LazyLock;

use engine::solver::StateValues;

/// Solved once for all the tests: a few seconds.
static VALUES: LazyLock<StateValues> = LazyLock::new(StateValues::solve);
