//! The Fine Print app's Rust half (CON-98, design `docs/design/agents-on-device-design.md` §1): one
//! table reached by its key from any network, its seat and pictures, and its agents run on the phone.
//! Swift reaches it through `ffi`, whose glue `xtask gen` writes into `generated/phone/`.
//!
//! - [`PhoneTable`]: one table, from its link; [`PhoneTable::start`] and [`PhoneTable::rest`] follow
//!   the app to the front and back.
//! - The player's ChatGPT sign-in never comes here: the agents' model calls go out to the app over
//!   [`PhoneTable::calls`], and the app makes them.
//! - Across the bridge go plain calls and callbacks only. An `async fn` there can't be cancelled
//!   (measured, 2026-12-26), so a wire ends when Swift lets its `AppWire` go.

#[allow(
    clippy::not_unsafe_ptr_arg_deref,
    clippy::unnecessary_cast,
    reason = "in the functions the bridge macro writes"
)]
mod bridge;
mod line;
mod table;

pub use bridge::ffi;
pub use table::{PhoneTable, TableLink};
