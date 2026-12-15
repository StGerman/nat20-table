//! Milestone 1 checks, written as an engine API client: a scripted Fighter plays the `duel`
//! scene through typed contract requests, and the audit checks the transcript against the
//! session log (the demo's pass criterion). The table's game loop replaces the scripted Fighter
//! with agents; the audit and the leak scan stay here, and `nat20-dev audit` runs them on a game
//! run's files (Milestone 6 step 6, decision 0033).

pub mod audit;
pub mod client;
pub mod duel;
pub mod g0;
pub mod game_audit;
pub mod leak_scan;
pub mod trail;
