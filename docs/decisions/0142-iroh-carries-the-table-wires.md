# 0142. iroh carries the seat and agent wires to every table, local and cloud

- **Status:** Accepted
- **Date:** 2026-12-17
- **Decided by:** Stas, in the thread, 2026-12-17 11:28Z: "1. C 2. Fly 3. Now" (C over Claude's recommended B; the relay self-hosted on Fly; the spike now). He asked for iroh between the iPhone app and the table, for remote play, with tables both on a player's machine and in the cloud (2026-12-17). Design: `docs/design/iroh-transport-design.md`.

## Context

A local table (`nat20 serve` on the player's Mac) is reached today by a QR link holding the Mac's LAN address and seat token, over plain `ws://`: it does not work off the home network and is not encrypted. A cloud table (0141) is reached over HTTPS through the Fly front's `fly-replay`. Under 0140 the phone runs the agents in a Rust crate and calls OpenAI itself; the table carries only wakes, tool calls and seat events.

iroh 1.7 (MIT or Apache-2.0) dials peers by public key, encrypts end to end, goes direct about 9 times in 10 and through a relay otherwise. Its Swift binding is at 1.2; its Rust crate can live in our phone runtime crate. Fly cannot deliver UDP to one named Machine, so a cloud table over iroh is always relayed.

## Options

### A. Don't adopt: keep WebSocket, add what is missing by hand
- Pro: no new dependency; the cloud path is built.
- Con: a local table stays LAN-only, or we write our own rendezvous (the Mac dials out to our front, which forwards); TLS and pairing still to build for the LAN.

### B. iroh for a table on the player's machine; the cloud keeps Fly's routing
- Pro: remote play on a local table with no router setting; the QR code becomes the pairing (the Mac's key); encryption for free; the cloud path unchanged.
- Con: two carriers behind one seam; a relay we run (or $19 a month).

### C. iroh for both, one path for the phone
- Pro: one connection code path in the app; the front no longer needs `fly-replay`.
- Con: every cloud game always goes through our relay, which becomes a part whose outage stops all cloud games; fly-replay is free and designed.

## Decision

C: iroh carries the seat and agent wires, art and packs to every table, on the player's Mac and on a Fly game Machine alike, through our own relay on Fly. The spike (design §7) runs now; if it fails its numbers, this comes back to Stas before any row. iroh never carries a model request, a model answer or a ChatGPT token.

## Consequences

- The table server gets an iroh endpoint beside `axum`, behind one carrier seam; the wires' messages do not change. Art and prompt-pack fetches ride the same connection through the same handler, seat token and `ArtGate`.
- The link gains `peer` (the Mac's endpoint id) and `via` (the relay); the seat token stays. The link format change goes through Rule 1.
- The phone's endpoint lives in the agent runtime crate (CON-98), not in Swift.
- `nat20 serve` keeps the Mac awake while a table has a seat, and keeps its key in `~/.nat20/`.
- A table whose agents run on `DirectTransport` refuses a remote seat (SIWC terms §3.1).
- A relay on Fly in `iad`, self-hosted, watched by the reconciler: when it is down, every game is unreachable.
- In the cloud, `/open` returns the game Machine's endpoint id; the Machine dials the relay outward; `fly-replay` leaves the seat and agent routes (amends 0141's routing).

## Revisit when

- The spike fails its numbers: back to Stas with A and B.
- Relayed round trips push the Narrator past 6 s (CON-99): B (cloud back on Fly's routing).
- The relay is down more than once a month in play: B, or n0's managed relay.
- Fly adds UDP to a named Machine: direct paths in the cloud too.
- OpenAI's terms start to cover transport or intermediaries.

## Sources

- `docs/design/iroh-transport-design.md` and its sources: iroh.computer (1.7.0, relays and prices), iroh.computer/blog/v1, docs.iroh.computer FAQ, docs.rs `iroh-relay` 1.7.0, Swift Package Index IrohLib 1.2.0, cmux's iOS iroh design, orca #11266, docs.fly.io "Running apps on UDP and TCP", OpenAI Sign in with ChatGPT terms (§1, §2.3, §3.1).
- Decisions 0139, 0140, 0141.
