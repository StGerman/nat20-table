//! The Responses wire, rig's (decision 0123, agent harness design §3.2): `rig-core`'s Responses
//! encoder in the ChatGPT dialect writes every body and its decoder reads every reply. A
//! [`Transport`](super::Transport) still carries the call, so the body leaves here as JSON and the
//! reply comes back as the stream's `data:` payloads. What stays ours is the wire's config: the
//! table's own instructions with nothing before them, and the items of the history with no id or
//! status a `store: false` call can't resolve, as the table has always sent them.

use std::time::Instant;

use rig_core::completion::{CompletionRequest, CompletionResponse};
use rig_core::error::ProviderError;
use rig_core::providers::chatgpt;
use rig_core::providers::openai::OpenAIConfig;
use rig_core::providers::openai::responses_api::wire::Responses;
use rig_core::providers::openai::wire::Dialect;
use rig_core::wire::{Body, Mode, Wire as _, WireFrame, decode_reply};
use serde_json::{Map, Value, json};
use tokio_util::sync::CancellationToken;

use super::body::stop_status;
use super::session::ToolSet;
use super::transport::{CallEnd, ResponsesCall};
use super::writing::Writing;
use crate::relay::CallItem;

/// The ChatGPT dialect with no instructions of its own: the table's are the whole of them. The
/// environment is never read for them either, so a variable can't change what a table sends.
fn table_dialect() -> Dialect {
    let mut dialect = chatgpt::DIALECT;
    dialect.quirks.default_instructions = None;
    dialect.quirks.instructions_env = None;
    dialect
}

/// One model's wire: what a request becomes as a body, and what a reply's payloads become.
#[derive(Clone)]
pub(crate) struct ModelWire {
    responses: Responses,
    prompt_in_input: bool,
    /// The session's own id, in every body as `prompt_cache_key`. A transport sends it as a header
    /// too ([`session_of`]): without the header ChatGPT spreads a session's calls over machines
    /// that don't share a cache, and Sol read its prompt from the cache in 1 call of 7, with it in
    /// 7 of 7 (AGT-198, 2026-12-25).
    session: String,
}

/// The session a body belongs to, as its transport names it in [`SESSION_HEADERS`].
pub(crate) fn session_of(body: &Value) -> Option<&str> {
    body.get("prompt_cache_key").and_then(Value::as_str)
}

/// The headers that keep a session's calls where its cache is. The phone sends the same two.
pub(crate) const SESSION_HEADERS: [&str; 2] = ["session-id", "session_id"];

/// Whether `model` reads its prompt from the input's first message. From GPT-6.2 on, OpenAI puts
/// the top-level `instructions` after the input and never caches them, so a seat's long prompt
/// is billed in full on every call; a `developer` message at the head of the input is cached
/// with the history behind it (developers.openai.com, Prompt caching; AGT-198).
fn prompt_in_input(model: &str) -> bool {
    ["gpt-6.2-", "gpt-6.3-"]
        .iter()
        .any(|family| model.starts_with(family))
}

impl ModelWire {
    /// The wire for `model`, with a session of its own.
    #[cfg(test)]
    pub(crate) fn new(model: &str) -> Self {
        Self::of_session(model, None)
    }

    /// The wire for `model` whose bodies name `session`; one of its own when absent. The key is
    /// never sent: a transport adds the real one, or the phone does.
    pub(crate) fn of_session(model: &str, session: Option<String>) -> Self {
        let provider = OpenAIConfig::with_key(&table_dialect(), "carried-by-the-transport");
        ModelWire {
            responses: Responses::new(provider, model).with_store(false),
            prompt_in_input: prompt_in_input(model),
            session: session.unwrap_or_else(crate::token::fresh),
        }
    }

    /// The body of `request` as JSON with its keys in code-point order (N08), with `instructions`
    /// word for word (rig trims them), where the model caches them ([`prompt_in_input`]), and every
    /// history item as [`for_input`] leaves it. No
    /// reasoning summary is asked for: rig asks for an `auto` one, which the table never reads and
    /// which made the players' turns about twice as slow as before rig (CON-94 live check,
    /// 2026-12-23). A request rig can't write is a bug of ours, told as such.
    pub(crate) fn body(
        &self,
        request: &CompletionRequest,
        instructions: &str,
    ) -> Result<Value, String> {
        let encoded = self
            .responses
            .encode(request.clone(), Mode::Streaming)
            .map_err(|e| format!("the request could not be written: {e}"))?;
        let Body::Bytes(bytes) = encoded.request.into_body() else {
            return Err("the request was written as a form".into());
        };
        let mut body: Value =
            serde_json::from_slice(&bytes).map_err(|e| format!("the request was not JSON: {e}"))?;
        if let Some(fields) = body.as_object_mut() {
            fields.insert(
                "prompt_cache_key".into(),
                Value::String(self.session.clone()),
            );
            if self.prompt_in_input {
                fields.remove("instructions");
            } else {
                fields.insert("instructions".into(), Value::String(instructions.into()));
            }
            if let Some(Value::Object(reasoning)) = fields.get_mut("reasoning") {
                reasoning.remove("summary");
            }
        }
        if let Some(Value::Array(input)) = body.get_mut("input") {
            for item in input.iter_mut() {
                *item = for_input(item);
            }
            if self.prompt_in_input {
                input.insert(0, developer(instructions));
            }
        }
        Ok(body)
    }

    /// The reply to `request`, from its payloads: an answer, or how the call ended when its stream
    /// said it failed or stopped before `response.completed`.
    pub(crate) fn reply(
        &self,
        request: &CompletionRequest,
        payloads: Vec<String>,
    ) -> Result<CompletionResponse, CallEnd> {
        let frames = payloads.into_iter().map(WireFrame::Text);
        decode_reply(&self.responses, request, Mode::Streaming, frames).map_err(|e| end_of(&e))
    }
}

/// The seat's prompt as the input's first message.
fn developer(prompt: &str) -> Value {
    json!({
        "type": "message",
        "role": "developer",
        "content": [{"type": "input_text", "text": prompt}],
    })
}

/// An item of the history as the next call sends it. With `store: false` no item may point at a
/// stored one: ids and statuses are dropped. A reasoning item keeps only its type, its id and
/// encrypted content (which travel together) and its summary, as the old history path did; its
/// output-only `status` never goes back (Copilot on table #879).
fn for_input(item: &Value) -> Value {
    let Some(fields) = item.as_object() else {
        return item.clone();
    };
    if fields.get("type").and_then(Value::as_str) == Some("reasoning") {
        let mut out = Map::new();
        out.insert("type".into(), Value::String("reasoning".into()));
        for key in ["id", "encrypted_content"] {
            if let Some(value) = fields.get(key).filter(|v| !v.is_null()) {
                out.insert(key.into(), value.clone());
            }
        }
        let summary = match fields.get("summary") {
            None | Some(Value::Null) => Value::Array(Vec::new()),
            Some(summary) => summary.clone(),
        };
        out.insert("summary".into(), summary);
        return Value::Object(out);
    }
    let mut rest: Map<String, Value> = fields.clone();
    rest.remove("id");
    rest.remove("status");
    Value::Object(rest)
}

/// How a call whose payloads didn't make an answer ended: a failure event keeps its code (a stop
/// code its status), and a stream cut short is no answer, which is tried again. The error sits in
/// `response.error` of a `response.failed`, in `error` of an `error` event, or on the event
/// itself. rig stops at the first failure event, so an `error` event that comes before
/// `response.failed` must give the code too: else the plan's limit is told as a server error,
/// tried again and dropped (Stas's table, 2026-12-24).
fn end_of(error: &ProviderError) -> CallEnd {
    match error {
        ProviderError::ProviderResponse(response) => {
            let event: Value = serde_json::from_str(&response.body).unwrap_or(Value::Null);
            let failure = event
                .get("response")
                .and_then(|r| r.get("error"))
                .filter(|e| !e.is_null())
                .or_else(|| event.get("error").filter(|e| e.is_object()))
                .unwrap_or(&event);
            let text = |key: &str| {
                failure
                    .get(key)
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            };
            let code = text("code").or_else(|| response.code.clone());
            CallEnd {
                status: code.as_deref().and_then(stop_status).unwrap_or(500),
                message: Some(text("message").unwrap_or_else(|| "the response failed".into())),
                code,
                resets_at: None,
            }
        }
        ProviderError::Truncated => CallEnd {
            status: 0,
            message: Some("the stream ended before response.completed".into()),
            ..CallEnd::default()
        },
        other => CallEnd {
            status: 0,
            message: Some(other.to_string()),
            ..CallEnd::default()
        },
    }
}

/// One call's payloads, read to its end.
pub(crate) struct Payloads {
    /// Every `data:` payload since the call last started over.
    pub(crate) data: Vec<String>,
    /// When the first payload arrived.
    pub(crate) first_at: Option<Instant>,
    /// How the transport said it ended.
    pub(crate) end: CallEnd,
}

/// Reads the call to its end; `None` once `cancel` is cancelled. A restart drops everything read
/// so far. `tools` see their arguments while they are written.
pub(crate) async fn read_payloads(
    mut call: ResponsesCall,
    cancel: &CancellationToken,
    tools: &dyn ToolSet,
) -> Option<Payloads> {
    let mut data = Vec::new();
    let mut first_at = None;
    let mut writing = Writing::default();
    loop {
        let item = tokio::select! {
            biased;
            () = cancel.cancelled() => return None,
            item = call.items.recv() => item,
        };
        match item {
            None => break,
            Some(CallItem::Restart) => {
                data.clear();
                first_at = None;
                writing = Writing::default();
            }
            Some(CallItem::Data(payload)) => {
                first_at.get_or_insert_with(Instant::now);
                if let Some(written) = writing.take(&payload) {
                    tools.writing(written, cancel).await;
                }
                data.push(payload);
            }
        }
    }
    if cancel.is_cancelled() {
        return None;
    }
    // Once the payloads are over the end is awaited whole; every transport ends a cut call.
    let end = (&mut call.done)
        .await
        .unwrap_or_else(|_| CallEnd::of(0, None));
    Some(Payloads {
        data,
        first_at,
        end,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rig_agent::run::{
        AgentRun, AgentRunStep, ModelTurn, PendingToolCall, RunSpec, prepare_request,
    };
    use rig_core::completion::{Message, ProviderCapabilities, ToolDefinition};
    use rig_core::message::ToolName;
    use rig_core::tool::{ToolOutput, ToolResult};
    use serde_json::json;

    use super::*;

    fn request() -> CompletionRequest {
        let tool = ToolDefinition::new(
            ToolName::new("say").expect("a name"),
            "Say it.",
            json!({"type": "object", "properties": {}}),
        );
        let mut request = CompletionRequest::new("Narrate.");
        request.chat_history = vec![
            Arc::new(Message::system("You are the Narrator.")),
            Arc::new(Message::user("Narrate.")),
        ];
        request.tools = vec![Arc::new(tool)];
        request
    }

    /// The body: the table's instructions alone, streamed, never stored, the encrypted reasoning
    /// asked back, keys sorted.
    #[test]
    fn the_body_carries_the_tables_instructions_alone_and_is_never_stored() {
        let wire = ModelWire::new("gpt-6.1-terra");
        let body = wire
            .body(&request(), "You are the Narrator.\n")
            .expect("a body");
        assert_eq!(body["instructions"], "You are the Narrator.\n");
        assert_eq!(body["model"], "gpt-6.1-terra");
        assert_eq!(session_of(&body), Some(wire.session.as_str()));
        assert_ne!(wire.session, ModelWire::new("gpt-6.1-terra").session);
        assert_eq!(body["store"], false);
        assert_eq!(body["stream"], true);
        assert_eq!(body["include"], json!(["reasoning.encrypted_content"]));
        assert_eq!(body["tools"][0]["name"], "say");
        let keys: Vec<&String> = body.as_object().expect("an object").keys().collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted);
    }

    /// A model that never caches `instructions` reads the prompt as the input's first message, the
    /// history after it, and no `instructions` at all.
    #[test]
    fn a_model_that_never_caches_instructions_reads_the_prompt_first_in_the_input() {
        let body = ModelWire::new("gpt-6.2-sol")
            .body(&request(), "You are the Narrator.\n")
            .expect("a body");
        assert!(body.get("instructions").is_none(), "{body}");
        let input = body["input"].as_array().expect("the input");
        assert_eq!(input[0]["role"], "developer");
        assert_eq!(input[0]["content"][0]["text"], "You are the Narrator.\n");
        assert_eq!(input.len(), 2, "{body}");
        assert_eq!(input[1]["role"], "user");
    }

    /// A reply's items go back with no id or status but a reasoning item's id; a reasoning item
    /// drops its status too.
    #[test]
    fn the_history_points_at_no_stored_item() {
        let wire = ModelWire::new("m");
        let tools = request().tools;
        let mut run = AgentRun::new("Narrate.").max_turns(2);
        let AgentRunStep::CallModel {
            prompt, history, ..
        } = run.next_step().expect("a step")
        else {
            panic!("a model call first");
        };
        let spec = RunSpec::new();
        let caps = ProviderCapabilities::default();
        let first = prepare_request(
            &spec,
            &caps,
            Message::clone(&prompt),
            &history,
            tools.clone(),
            None,
            None,
        )
        .expect("a request");
        let completed = json!({"type": "response.completed", "response": {"output": [
            {"type": "reasoning", "id": "rs_1", "encrypted_content": "E", "summary": [],
             "status": "completed"},
            {"type": "function_call", "id": "fc_1", "call_id": "c1", "name": "say",
             "arguments": "{}", "status": "completed"},
        ]}});
        let reply = wire
            .reply(&first.request, vec![completed.to_string()])
            .expect("an answer");
        run.model_response(ModelTurn::from_policy(&reply, first.policy))
            .expect("taken");
        let AgentRunStep::CallTools { calls } = run.next_step().expect("a step") else {
            panic!("the call");
        };
        for call in calls {
            let PendingToolCall::Execute(exec) = call else {
                panic!("a call to run");
            };
            let said = ToolResult::success(ToolOutput::text("said"));
            run.answer(exec.answer(said)).expect("answered");
        }
        let AgentRunStep::CallModel {
            prompt, history, ..
        } = run.next_step().expect("a step")
        else {
            panic!("a second model call");
        };
        let second = prepare_request(
            &spec,
            &caps,
            Message::clone(&prompt),
            &history,
            tools,
            None,
            None,
        )
        .expect("a request");
        let body = wire.body(&second.request, "x").expect("a body");
        let input = body["input"].as_array().expect("the input");
        let reasoning = input.iter().find(|i| i["type"] == "reasoning");
        assert_eq!(reasoning.expect("the reasoning")["id"], "rs_1");
        assert_eq!(reasoning.expect("the reasoning")["encrypted_content"], "E");
        assert!(
            reasoning.expect("the reasoning").get("status").is_none(),
            "{input:?}"
        );
        let kinds: Vec<&Value> = input.iter().map(|i| &i["type"]).collect();
        assert_eq!(
            kinds,
            [
                &json!("message"),
                &json!("reasoning"),
                &json!("function_call"),
                &json!("function_call_output")
            ]
        );
        for item in input.iter().filter(|i| i["type"] != "reasoning") {
            assert!(item.get("id").is_none(), "{item}");
            assert!(item.get("status").is_none(), "{item}");
        }
    }

    /// A failure event keeps its code, a stop code its status; a stream with no end is no answer.
    #[test]
    fn a_failed_stream_keeps_its_code_and_a_cut_one_is_no_answer() {
        let wire = ModelWire::new("m");
        let request = request();
        let failed = json!({"type": "response.failed", "response": {"error": {
            "code": "subscription_sharing_usage_limit_exceeded", "message": "spent"}}});
        let end = wire
            .reply(&request, vec![failed.to_string()])
            .expect_err("no answer");
        assert_eq!(end.status, 429);
        assert_eq!(
            end.code.as_deref(),
            Some("subscription_sharing_usage_limit_exceeded")
        );
        // An `error` event ahead of `response.failed`, its error nested: the code still counts.
        let nested = json!({"type": "error", "error": {"type": "usage_limit_reached",
            "code": "subscription_sharing_usage_limit_exceeded", "message": "spent"}});
        let failed_after = json!({"type": "response.failed", "response": {"error": {
            "code": "subscription_sharing_usage_limit_exceeded", "message": "spent"}}});
        let end = wire
            .reply(&request, vec![nested.to_string(), failed_after.to_string()])
            .expect_err("no answer");
        assert_eq!(
            (end.status, end.code.as_deref()),
            (429, Some("subscription_sharing_usage_limit_exceeded"))
        );
        let error = json!({"type": "error", "code": "server_error", "message": "boom"});
        let end = wire
            .reply(&request, vec![error.to_string()])
            .expect_err("no answer");
        assert_eq!(
            (end.status, end.code.as_deref()),
            (500, Some("server_error"))
        );
        let cut = json!({"type": "response.output_item.done", "item": {
            "type": "message", "role": "assistant",
            "content": [{"type": "output_text", "text": "half"}]}});
        let end = wire
            .reply(&request, vec![cut.to_string()])
            .expect_err("no answer");
        assert_eq!(end.status, 0);
    }
}
