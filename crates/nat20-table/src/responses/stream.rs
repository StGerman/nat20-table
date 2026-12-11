//! Reads one streamed response (TS `stream.ts`): the SSE payloads a transport hands over, verbatim,
//! into the response's output items, its usage and how it ended. A restart drops everything read so
//! far.

use std::collections::HashMap;
use std::time::Instant;

use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::body::stop_status;
use super::transport::{CallEnd, ResponsesCall};
use crate::relay::CallItem;

/// One response, read to its end.
#[derive(Debug, Clone)]
pub struct ReadResponse {
    /// Its output items, as `response.completed` lists them or, failing that, as they streamed.
    pub output: Vec<Value>,
    /// Its token counts.
    pub usage: Option<Value>,
    /// The model whose answer it was, as the response named it.
    pub model: Option<String>,
    /// When the first payload arrived.
    pub first_at: Option<Instant>,
    /// How it ended.
    pub end: CallEnd,
}

#[derive(Default)]
struct Reading {
    items: Vec<Value>,
    completed: Option<Vec<Value>>,
    usage: Option<Value>,
    model: Option<String>,
    failure: Option<(String, Option<String>)>,
    /// Whether `response.completed` came: a stream cut short without it is no answer.
    finished: bool,
    /// Function calls streaming now, by item id: the tool's name and the arguments so far.
    partial: HashMap<String, (String, String)>,
}

/// Told each growing fragment of a function call's arguments: the tool's name and the JSON so far.
pub type OnPartial<'a> = Option<&'a (dyn Fn(&str, &str) + Send + Sync)>;

/// Reads the call to its end; `None` once `cancel` is cancelled.
pub async fn read_response(
    mut call: ResponsesCall,
    cancel: &CancellationToken,
    on_partial: OnPartial<'_>,
) -> Option<ReadResponse> {
    let mut reading = Reading::default();
    let mut first_at = None;
    loop {
        let item = tokio::select! {
            biased;
            () = cancel.cancelled() => return None,
            item = call.items.recv() => item,
        };
        match item {
            None => break,
            Some(CallItem::Restart) => {
                reading = Reading::default();
                first_at = None;
            }
            Some(CallItem::Data(payload)) => {
                first_at.get_or_insert_with(Instant::now);
                take(&mut reading, &payload, on_partial);
            }
        }
    }
    if cancel.is_cancelled() {
        return None;
    }
    // As TS: once the payloads are over the end is awaited whole; every transport ends a cut call.
    let end = (&mut call.done)
        .await
        .unwrap_or_else(|_| CallEnd::of(0, None));
    let end = end_of(end, &reading);
    Some(ReadResponse {
        output: reading.completed.take().unwrap_or(reading.items),
        usage: reading.usage,
        model: reading.model,
        first_at,
        end,
    })
}

/// How the call ended, from the stream's own word when the status says 200: a failure event keeps
/// its code, and a stream with no `response.completed` was cut short, which is no answer.
fn end_of(end: CallEnd, reading: &Reading) -> CallEnd {
    if end.status != 200 {
        return end;
    }
    if let Some((message, code)) = &reading.failure {
        let status = code.as_deref().and_then(stop_status).unwrap_or(500);
        return CallEnd {
            status,
            code: code.clone(),
            message: Some(message.clone()),
            resets_at: None,
        };
    }
    if reading.finished {
        end
    } else {
        CallEnd {
            status: 0,
            message: Some("the stream ended before response.completed".into()),
            ..CallEnd::default()
        }
    }
}

/// JS `String(x)` for the few shapes a payload's fields take.
fn js_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Null => "null".into(),
        other => other.to_string(),
    }
}

/// Takes one SSE payload into the reading; a payload that is not JSON is skipped.
fn take(reading: &mut Reading, payload: &str, on_partial: OnPartial<'_>) {
    let Ok(event) = serde_json::from_str::<Value>(payload) else {
        return;
    };
    let item = event.get("item");
    match event.get("type").and_then(Value::as_str) {
        Some("response.output_item.added") => {
            let Some(item) = item else { return };
            let id = item.get("id").and_then(Value::as_str).unwrap_or("");
            if item.get("type").and_then(Value::as_str) == Some("function_call") && !id.is_empty() {
                let name = item.get("name").map(js_string).unwrap_or_default();
                reading
                    .partial
                    .insert(id.to_string(), (name, String::new()));
            }
        }
        Some("response.function_call_arguments.delta") => {
            let id = event.get("item_id").map(js_string).unwrap_or_default();
            let Some((name, json)) = reading.partial.get_mut(&id) else {
                return;
            };
            json.push_str(&event.get("delta").map(js_string).unwrap_or_default());
            if let Some(on_partial) = on_partial {
                on_partial(name, json);
            }
        }
        Some("response.output_item.done") => {
            if let Some(item) = item.filter(|i| !i.is_null()) {
                reading.items.push(item.clone());
            }
        }
        // An incomplete response (an output limit, a filter) is an answer too.
        Some("response.incomplete" | "response.completed") => {
            let response = event.get("response");
            if let Some(output) = response
                .and_then(|r| r.get("output"))
                .and_then(Value::as_array)
                .filter(|o| !o.is_empty())
            {
                reading.completed = Some(output.clone());
            }
            reading.usage = response
                .and_then(|r| r.get("usage"))
                .filter(|u| !u.is_null())
                .cloned();
            reading.model = response
                .and_then(|r| r.get("model"))
                .and_then(Value::as_str)
                .map(str::to_string);
            reading.finished = true;
        }
        Some("response.failed" | "error") => {
            let error = event
                .get("response")
                .and_then(|r| r.get("error"))
                .filter(|e| !e.is_null())
                .unwrap_or(&event);
            let message = error
                .get("message")
                .filter(|m| !m.is_null())
                .map_or_else(|| "the response failed".into(), js_string);
            let code = error
                .get("code")
                .filter(|c| !c.is_null() && c.as_str() != Some(""))
                .map(js_string);
            reading.failure = Some((message, code));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::super::transport::call_pair;
    use super::*;

    fn feed(items: &[CallItem], end: CallEnd) -> ResponsesCall {
        let (tx, done, call) = call_pair();
        for item in items {
            tx.send(item.clone()).unwrap();
        }
        drop(tx);
        done.send(end).unwrap();
        call
    }

    fn data(s: &str) -> CallItem {
        CallItem::Data(s.into())
    }

    #[tokio::test]
    async fn a_completed_response_gives_its_output_and_a_cut_stream_is_no_answer() {
        let cancel = CancellationToken::new();
        let seen = std::sync::Mutex::new(Vec::new());
        let partial = |name: &str, json: &str| seen.lock().unwrap().push(format!("{name}:{json}"));
        let call = feed(
            &[
                data("not json"),
                data(
                    r#"{"type":"response.output_item.added","item":{"type":"function_call","id":"fc1","name":"say"}}"#,
                ),
                data(
                    r#"{"type":"response.function_call_arguments.delta","item_id":"fc1","delta":"{\"te"}"#,
                ),
                CallItem::Restart,
                data(
                    r#"{"type":"response.output_item.added","item":{"type":"function_call","id":"fc1","name":"say"}}"#,
                ),
                data(
                    r#"{"type":"response.function_call_arguments.delta","item_id":"fc1","delta":"{}"}"#,
                ),
                data(
                    r#"{"type":"response.output_item.done","item":{"type":"function_call","id":"fc1","name":"say","arguments":"{}","call_id":"c1"}}"#,
                ),
                data(
                    r#"{"type":"response.completed","response":{"output":[],"usage":{"input_tokens":5,"output_tokens":1},"model":"gpt-x"}}"#,
                ),
            ],
            CallEnd::of(200, None),
        );
        let read = read_response(call, &cancel, Some(&partial)).await.unwrap();
        assert_eq!(
            read.output.len(),
            1,
            "an empty completed output keeps the streamed items"
        );
        assert_eq!(read.model.as_deref(), Some("gpt-x"));
        assert_eq!(read.end, CallEnd::of(200, None));
        assert_eq!(*seen.lock().unwrap(), vec!["say:{\"te", "say:{}"]);

        let cut = feed(
            &[data(
                r#"{"type":"response.output_item.done","item":{"type":"message"}}"#,
            )],
            CallEnd::of(200, None),
        );
        let read = read_response(cut, &cancel, None).await.unwrap();
        assert_eq!(read.end.status, 0);
        assert_eq!(
            read.end.message.as_deref(),
            Some("the stream ended before response.completed")
        );
    }

    #[tokio::test]
    async fn a_failure_event_keeps_its_code_and_a_stop_code_its_status() {
        let cancel = CancellationToken::new();
        let call = feed(
            &[data(
                r#"{"type":"response.failed","response":{"error":{"code":"subscription_sharing_usage_limit_exceeded","message":"spent"}}}"#,
            )],
            CallEnd::of(200, None),
        );
        let end = read_response(call, &cancel, None).await.unwrap().end;
        assert_eq!(
            (end.status, end.code.as_deref(), end.message.as_deref()),
            (
                429,
                Some("subscription_sharing_usage_limit_exceeded"),
                Some("spent")
            )
        );
        let call = feed(
            &[data(r#"{"type":"error","message":"boom"}"#)],
            CallEnd::of(200, None),
        );
        let end = read_response(call, &cancel, None).await.unwrap().end;
        assert_eq!(
            (end.status, end.code, end.message.as_deref()),
            (500, None, Some("boom"))
        );
        cancel.cancel();
        let call = feed(&[], CallEnd::of(200, None));
        assert!(read_response(call, &cancel, None).await.is_none());
    }
}
