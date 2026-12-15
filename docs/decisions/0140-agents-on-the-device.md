# 0140. The agents run on the player's device; the tools stay on the server

- **Status:** Accepted. Supersedes [0105](0105-the-device-carries-the-model-call.md)'s choice of 4a.
- **Date:** 2026-12-14
- **Decided by:** Stas chose 4b in the cloud host discussion (thread "Choose cloud deploy hosting design", 2026-12-14 22:15Z): "Tools stay under our control on the server, and we can deploy them freely. It's a good design." Design: `docs/design/agents-on-device-design.md`. Revised after Astra's review and accepted by Stas (thread, 2026-12-14 22:26Z: "Now it sounds like a plan").

## Context

Under 0105 (4a) the table composes every Responses request and the phone only sends it with the player's token. OpenAI's Sign in with ChatGPT terms §3.1 say plan requests "must originate from the user's local runtime or a remote runtime only that user controls". With a hosted table for strangers, a server we run composing the requests is the weakest reading of those words. 0105 rejected 4b because it copied the table's agent code into Swift. The table is now Rust, so one crate can serve both the server and the phone.

## Options

### 4a. The server composes, the phone carries (0105)
- Pro: built and working; the phone is thin.
- Con: a hosted server writes every plan request, which is the ambiguous case in §3.1.

### 4b. Agents on the phone, tools, engine and loop on the server
- Pro: the conversation, every request and every call decision are on the player's device. Tools, rules, content, prompts and tool definitions (served as data) still deploy with every merge.
- Con: a tool call is a round trip from phone to server; the agent runtime ships in the app; a device move mid-scene restarts the scene's sessions.

### 3. The whole table on the phone
- Pro: the clearest local origin; the server holds only accounts and records.
- Con: tools, engine and content leave continuous deployment; months of work.

## Decision

4b, with the server loop deciding whose turn it is and the phone deciding the model calls within a turn. The server sends typed wakes with no model text; tool calls go through a server-side operation journal and resume from the phone's checkpoint, never by restarting a turn; each wake gets its own capability; settlement stays on the server; full model-call records are opt-in (design revision 2, after Astra's review).

## Consequences

- A new agent wire replaces the relay wire (Rule 1). The agent code (`responses/`, the session parts of `agents/`) moves into one crate built for the server, the Mac and iOS.
- Prompt files, briefing templates and tool definitions travel to the phone as a versioned prompt pack; a game keeps its pack version for its life.
- The agent harness moves to rig (0123, R2) on the server first; the runtime crate is split out after it.
- The host decision is separate and unchanged by this one.
- CON-34 to CON-36 (relay wire, the app carries calls, a locked phone pauses) are reworked by the rows that follow this design.

## Revisit when

- OpenAI answers the interest form: if it allows server-composed requests, 4a's simplicity is back on the table; if it asks for more, option 3.
- The phone-to-server round trip pushes the Narrator's p95 turn past 6 s.

## Sources

- `docs/design/agents-on-device-design.md`; decision 0105; `docs/scope/cloud-deploy-spec.md` §10 question 1.
- OpenAI, Sign in with ChatGPT terms §3.1; Sign in with ChatGPT developer docs ("paid or remotely hosted app": interest form, filed by Stas 2026-12-14).
