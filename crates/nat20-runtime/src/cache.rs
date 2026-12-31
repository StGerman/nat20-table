//! One cache of an agent's prompt for the whole game (AGT-214). Every scene opens a new session, and
//! the model read its whole prompt afresh each time: a session had a cache key of its own, and from
//! GPT-6.2 on OpenAI keeps a request only up to the end of its last message, so two sessions with
//! different first messages share nothing. Measured on the ChatGPT sign-in, 2026-12-30: with one key
//! and one fixed first message, sent once by itself, every later session read the prompt from the
//! cache; with a new key, or with the prompt alone and no message after it, none did.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::Value;
use sha2::{Digest as _, Sha256};

use crate::body::FunctionTool;
use crate::session::{Cut, SessionConfig, SessionHandle, ToolResult, ToolSet, ToolsFuture};
use crate::transport::SharedTransport;
use crate::wire::prompt_in_input;

/// The message every session of such a model begins with. Changing it only costs one reading.
const OPENING: &str = "The table is set and nobody has spoken yet: there is nothing to do or to answer before the next message.";

/// The purpose a prompt's own reading is recorded under.
const PURPOSE: &str = "prompt";

/// How long a prompt read once is trusted to be in the cache: on the ChatGPT sign-in it was still
/// there after 20 minutes and gone after 35 (2026-12-30). One read again sooner costs a tenth of a
/// reading.
const KEPT: Duration = Duration::from_secs(20 * 60);

/// The longest a session waits for its prompt to be read before it goes on without.
const READING: Duration = Duration::from_secs(5);

/// The cache key of every session that opens with `instructions` on `model`.
fn key_of(model: &str, instructions: &str) -> String {
    let mut hash = Sha256::new();
    hash.update(model);
    hash.update([0]);
    hash.update(instructions);
    let bytes = hash.finalize();
    bytes[..16].iter().map(|b| format!("{b:02x}")).collect()
}

/// When each prompt was last read by itself, by its key.
#[derive(Default)]
pub(crate) struct PromptsRead(Mutex<HashMap<String, Instant>>);

impl PromptsRead {
    /// Whether the prompt of `key` is to be read now; it counts as read from here on.
    fn due(&self, key: &str) -> bool {
        let mut read = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Instant::now();
        let kept = read.get(key).is_some_and(|at| now - *at < KEPT);
        if !kept {
            read.insert(key.into(), now);
        }
        !kept
    }

    fn forget(&self, key: &str) {
        let mut read = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        read.remove(key);
    }

    /// Has the model read the prompt of `config` by itself, unless it did a while ago, so the
    /// session opened next finds it in the cache. A reading that fails or takes too long costs that
    /// session nothing but the cache, and `cut` ends it at once.
    pub(crate) async fn read(
        &self,
        config: &SessionConfig,
        tools: Vec<FunctionTool>,
        transport: SharedTransport,
        cut: Cut,
    ) {
        let (Some(key), Some(opening)) = (&config.cache_key, &config.opening) else {
            return;
        };
        if !self.due(key) {
            return;
        }
        let mut alone = config.clone();
        alone.opening = None;
        alone.keeper = None;
        alone.retry_delays_ms = [0; 3];
        alone.turn_timeouts_ms.clear();
        let session = SessionHandle::open(alone, transport, Arc::new(Untouched(tools)));
        let read = session
            .turn_to_end(opening, PURPOSE, Some(READING), cut)
            .await;
        if read.is_err() {
            self.forget(key);
        }
        session.close().await;
    }
}

/// Has the sessions of `config` share the cache of its prompt.
pub(crate) fn share_the_prompt(config: &mut SessionConfig) {
    config.cache_key = Some(key_of(&config.model, &config.system_prompt));
    config.opening = prompt_in_input(&config.model).then(|| OPENING.into());
}

/// An agent's tools while its prompt is read: listed, since they are a part of what is cached, and
/// none runs.
struct Untouched(Vec<FunctionTool>);

impl ToolSet for Untouched {
    fn tools(&self) -> Vec<FunctionTool> {
        self.0.clone()
    }

    fn run<'a>(&'a self, _name: &'a str, _args: Value) -> ToolsFuture<'a> {
        Box::pin(async {
            ToolResult {
                text: "not now: nobody has spoken yet".into(),
                is_error: true,
                settles_as: None,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CallEnd, CallItem, FakeTransport, ScriptedAnswer};

    fn config(model: &str) -> SessionConfig {
        let mut config = SessionConfig::new("dm", model, "low", "You are the Narrator.");
        share_the_prompt(&mut config);
        config
    }

    fn answers(status: u16) -> ScriptedAnswer {
        let over = r#"{"type": "response.completed", "response": {"output": []}}"#;
        ScriptedAnswer {
            events: vec![CallItem::Data(over.into())],
            end: Some(CallEnd::of(status, None)),
        }
    }

    /// A prompt is read once, and again when the reading failed; a model that caches its
    /// instructions by itself is asked for none, and its sessions still share a key.
    #[tokio::test]
    async fn a_prompt_is_read_once() {
        let fake = Arc::new(FakeTransport::new(|_, n| {
            answers(if n == 1 { 400 } else { 200 })
        }));
        let prompts = PromptsRead::default();
        let sol = config("gpt-6.2-sol");
        for calls in [1, 2, 2] {
            prompts
                .read(&sol, Vec::new(), fake.clone(), Cut::default())
                .await;
            assert_eq!(fake.bodies().len(), calls);
        }
        let terra = config("gpt-6.1-terra");
        prompts
            .read(&terra, Vec::new(), fake.clone(), Cut::default())
            .await;
        assert_eq!(fake.bodies().len(), 2);
        assert_eq!(terra.cache_key, config("gpt-6.1-terra").cache_key);
        assert_ne!(terra.cache_key, sol.cache_key);
    }
}
