---
type: Task
id: CON-35
title: "The iPhone app carries the model calls"
pri: P1
dest: Ours
size: M
state: partial
---

Decision 0105 and the 4a brief §4 (step 5), in StGerman/nat20-app. The relay in the Swift client opens `/relay` with the relay token from the link. For each `call` it POSTs the body unchanged to `https://api.openai.com/v1/responses`, adding only `Authorization`, and sends every SSE `data:` payload back as an `event`, then `done` with the status and the error `code`. A 401 refreshes once and retries; if the refresh fails, it sends `done 401` and `signed_out`. `cancel` aborts the call. When the app is about to leave the screen, it asks iOS for background time to finish the calls in flight. It is a separate socket from the page's, and the page never sees it.

Depends on: AGT-148, CON-34.

Check: Swift tests against a local fake server for the call, the stream, 401 and refresh, 429, cancel and the background finish, no model; then one live call through Stas's phone.

## Status

partial. StGerman/nat20-app #8 (merged 2026-12-03): the relay in `Packages/TableKit/Sources/Relay` and the app's `Carrier`, with Swift tests against a stub server for the call, the stream, 401 and refresh, 429, a drop, signing out, and leaving the screen with calls in flight. The live calls are CON-37's run `full-2026-12-04T14-09-58-920Z` (2026-12-04), every model call carried by Stas's iPhone. Open: a test that the table's `cancel` aborts its call (`RelayClient` handles it; no test shows it). Vera on the app's lines stays with CON-34 and CON-36.

Written 2026-11-28 from decision 0105.

On the cloud the agent wire (CON-96, decision 0140) replaces the relay wire.
