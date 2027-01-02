//! The Rust table (design `docs/design/rust-table-design.md` §5.3, CON-49): one `axum` server that
//! hosts many tables by id. Each table is an actor ("Actors with Tokio"): a task that owns its
//! state and takes messages on an `mpsc` channel, so nothing else touches that state and no lock
//! guards it. The server's registry maps a table id to the senders of its actors.
//!
//! - [`seat`]: the seat actor (one window, its log, the open ask) and [`seat::SeatHandle`], the
//!   `Seat` a game drives.
//! - [`replay`]: a recorded seat wire played to a seat with no model.
//! - [`server`]: the routes `/table/{id}/seat`, `/table/{id}/relay`, `/table/{id}/art/...` and
//!   `/admin/...`, and the registry.
//! - [`art`]: which pictures a seat may fetch, and where each lies.
//! - [`pack`]: scenario packs, their text scenes and their world (CON-52).
//! - [`prompts`]: the tunable prompt text, from the files or a Langfuse label; [`langfuse`] reads
//!   the keys, [`http`] makes the HTTPS client (CON-51).
//! - [`tracing`]: each agent turn as a Langfuse trace over OTLP (CON-51).
//! - [`responses`]: how the agents' model calls are carried; the sessions that make them, their
//!   usage records and prices, the relay hub that hands a call to the phone and the wires'
//!   versions are [`nat20_runtime`]'s, which the phone runs too (CON-98).
//! - [`words`]: the seat's own words in the run's language (CON-53).
//! - [`seat_lines`]: an engine event as the seat reads it, in the run's language, and how the
//!   seat names creatures, places and things (CON-53).
//! - The table's small rules (CON-53): [`floor`], who takes the floor in a talk round;
//!   [`mentions`], whom a DM line names; [`reactions`], who may react in a fight;
//!   [`fight_words`], the words a fight's narration repeats; [`guide`], the action card's own
//!   words; `text`, the whole-word search `regex` has no lookarounds for.
//! - [`view`]: the text an agent reads of the options, the state, a sheet and the world, and
//!   `/sheet`, `/where`, `/map` in English; [`seat_views`] the last three in Russian (CON-53).
//! - [`choices`]: the human's numbered decisions: options, the road, a card, a level-up;
//!   [`go_menu`]: the fight's "Go" pick, what for and then where (CON-111);
//!   [`guards`]: the checks on what the DM and the AI players write, before anyone reads it
//!   (CON-53).
//! - The seat's data (CON-53): [`situation`], the stage the seat draws and the people it has
//!   met; [`seat_data`], the names, sheet, card, road and positions events carry; [`seat_map`],
//!   the party's map sheets.
//! - [`engine`]: a game's handle on its engine thread, with a cursor per reader (CON-53).
//! - [`state`]: what the table knows between engine calls, shared by a game's tasks behind one
//!   lock, and the only way text moves between seats; [`transcript`]: the run's transcript
//!   (CON-53, design §7.4); [`tools`]: what the agents may do at the table, each tool a
//!   command to the engine or a line between seats (CON-53).
//! - [`table_loop`]: the game loop, one task per game on the server's runtime that drives the
//!   engine and wakes the agents, with the fight, the human's turn and the talk round in its
//!   own modules (CON-54, design §7.4); [`agents`]: what the loop asks of an agent and of the
//!   seat; [`scripted`]: the scripted players, Narrators and seat the parity harness plays.
//! - [`suggest`]: the three moves suggested to the human at an open question, and the record of
//!   what was offered and what was sent (AGT-181).
//! - [`live`]: a live game of an adventure, cast from its pack with the model as the Narrator
//!   and the AI players (`nat20 new <adventure>`).
//! - [`link`], [`qr`]: the `fineprint://` link and its QR code.
//! - [`home`] reads and writes `~/.nat20/server.json`.
//! - [`save`]: what the table keeps after every beat, so a story opens where it stopped (CON-146).
//! - [`token`] makes and compares tokens.
//!
//! Wire types come from `nat20_seat_contract` (Rule 1); this crate defines none.

pub mod admin_lists;
pub mod agent_wire;
pub mod agents;
pub mod arrivals;
pub mod art;
pub mod awake;
pub mod beasts;
pub mod briefing;
pub mod choices;
pub mod engine;
pub mod fight_words;
pub mod floor;
pub mod go_menu;
pub mod guards;
pub mod guide;
mod heard_turns;
pub mod hero_files;
pub mod hero_party;
pub mod hold_lines;
pub mod home;
pub mod http;
pub mod journal;
pub mod langfuse;
pub mod link;
pub mod live;
pub mod made_hero;
pub mod marks;
pub mod mentions;
pub mod offers;
pub mod pack;
pub mod people;
pub mod prompts;
pub mod qr;
pub mod reactions;
pub mod referee;
pub mod remote;
pub mod replay;
pub mod responses;
pub mod revealed_lines;
pub mod roster;
pub mod run_record;
pub mod save;
pub mod scripted;
pub mod seat;
pub mod seat_data;
pub mod seat_lines;
pub mod seat_map;
pub mod seat_views;
pub mod secrets;
pub mod server;
mod sheet_text;
pub mod situation;
pub mod state;
pub mod stories;
pub mod suggest;
pub mod table_loop;
mod text;
pub mod things;
pub mod token;
pub mod tools;
pub mod tracing;
pub mod transcript;
pub mod view;
pub mod words;
