# Remote play over iroh: one way for the phone to reach a table

- **Status:** Accepted by Stas (thread, 2026-12-17 11:28Z: "1. C 2. Fly 3. Now"), with decision [0142](../decisions/0142-iroh-carries-the-table-wires.md): iroh for local and cloud tables alike, our own relay on Fly, the spike now. Rows follow the spike.
- **Asked by:** Stas, 2026-12-17: use iroh (https://www.iroh.computer/) for the connection between the iPhone app and the table, for remote play, with the table running both on a player's own machine and in the cloud. Align with the Sign in with ChatGPT terms.
- **Builds on:** decision 0140 and `agents-on-device-design.md` (agents on the phone, tools on the server: the agent wire); decision 0141 and `cloud-host-fly-design.md` (one Fly Machine per game behind a lobby server); nat20-app `docs/picture-book-spec.md` §5.3 (the table link is a QR code the app scans); decision 0139 (ChatGPT sign-in only).

## 1. The problem

Two ways to reach a table exist today, and the second one is still on paper.

| | Local table (`nat20 serve` on the player's Mac) | Cloud table (0141) |
|---|---|---|
| How the phone gets there | The QR link holds the Mac's LAN address, port and seat token (`crates/nat20-table/src/link.rs`) | HTTPS to the lobby, which answers `fly-replay` to the game's Machine |
| Off the home network | Does not work: the address is a private one | Works |
| Encryption | None: plain `ws://`, the token crosses the network in the clear | TLS at Fly's edge |
| Known since | `swiftui-shell-design.md` and `sign-in-with-chatgpt-system-design.md`: "pairing and TLS come before anyone outside the project plays on a phone" | |

So "remote play on a local table" means three missing things at once: reaching a Mac behind a home router, encrypting the link, and knowing it is the right Mac. Doing them by hand is port forwarding (Vera stops), a tunnel product the player installs (Vera stops), or a rendezvous service we write.

## 2. What iroh is, checked on 2026-12-17

| Fact | Source |
|---|---|
| Current release 1.7.0 (2026-12-10), post-quantum key exchange by default. 1.0 shipped 2026-06-15 with a wire promise: any v1 endpoint talks to any v1 endpoint. | iroh.computer; iroh.computer/blog/v1 |
| Peers dial an Ed25519 public key (the endpoint id), not an address. QUIC with TLS, keyed to that id, so the link is end-to-end encrypted even through a relay. | docs.iroh.computer FAQ |
| A direct path is tried first (hole punching); "roughly 9 in 10" connections go direct, the rest through a relay. A connection starts on the relay and moves to direct when it can. | FAQ; orca #11266 (iPhone 15 Pro Max on cellular: relay first, direct "in a few seconds") |
| Licence: MIT or Apache-2.0 (iroh-relay 1.7.0 on docs.rs). Passes Rule 7 and `deny.toml`. | docs.rs |
| Relays: n0's public relays are free, rate-limited, "no uptime guarantee", for development. Managed: $19 a month plus usage past included limits (limits not published). Self-hosted: the relay binary is free and open source. | iroh.computer |
| Swift: the official binding IrohLib (iroh-ffi) is at 1.2.0 on the Swift Package Index (iOS 17.5+, Apache-2.0), behind the 1.7 core. cmux built its own ~400-line Rust static library instead; the iOS app grew about 7.7 MB per architecture. | swiftpackageindex.com; cmux `plans/feat-ios-iroh/DESIGN.md` |
| iOS: no background socket. cmux closes the endpoint when the app goes to the background and dials again in 0.5 to 1.0 s on return. orca reports Wi-Fi to cellular switches reconnecting reliably. | cmux design; orca #11266 |

Two corrections to the note that started this: the Swift SDK is not at 1.7 (only the Rust crate is), and iroh does nothing for the background; it only makes the return quicker.

## 3. What it would change

### 3.1 We don't need the Swift SDK

Decision 0140 already puts a Rust crate on the phone: the agent runtime (CON-98, through swift-bridge). The agent wire is spoken by that crate. So the phone's iroh endpoint lives in the same crate, on iroh's Rust API at the same version as the table, and Swift never touches iroh. IrohLib's lag doesn't matter, and there is one less binding to keep.

### 3.2 The wires stay; only what carries them changes

The seat wire and the agent wire are JSON messages with their own schemas and hashes (Rule 1). iroh carries them as they are:

- One connection per table, ALPN `fineprint/1`. One bidirectional stream per wire, each message a line, exactly as on the WebSocket today.
- The table server keeps both carriers behind one seam: `axum` WebSocket (the browser-free LAN path, the cloud path, tests) and an iroh endpoint. The messages, ordering and resume rules (`agents-on-device-design.md` §3) do not know which one carried them.
- **Art and packs ride the same connection.** On the LAN the phone fetches pictures, plans and portraits from the Mac with `GET /table/{id}/art/<path>` and the seat token (`art.rs`, `ArtGate`), and under 0140 the prompt pack from `/table/{id}/pack/{version}`. An off-LAN phone has no HTTP route to the Mac, so the iroh connection carries these too: a third stream kind, one per request, holding the same path and seat token and answering with the file's bytes, its ETag, or the same 404. It goes through the same handler, so `ArtGate`'s rule (only what this seat's events have named) and the token check do not change. Iroh's HTTP-over-QUIC is one way to do it; a small request line and a length-prefixed answer is another; the spike picks.
- The lobby's HTTP routes (`/signup`, `/open`, `/account`) stay HTTPS. They are request and answer, not a session, and the lobby is reachable anyway.

### 3.3 The link

`fineprint://table?peer=<endpoint id>&via=<relay url>&token=<seat token>&table=<id>`

- `peer` is the Mac's endpoint id. It is the Mac's identity: the phone only completes a connection to the holder of that key, so the QR code is the pairing. No four-digit code.
- `via` names our relay (§4) so the first dial does not depend on discovery.
- The seat token stays: iroh proves the phone reached the right Mac; the token proves to the Mac that this phone may sit. After the first sit, the Mac may remember the phone's endpoint id so "Last table" works without the code.
- The Mac keeps its secret key in `~/.nat20/`, so its identity survives a restart. A printed QR code does not: a restarted server holds no tables, and a new table gets a new id and seat token. A game still lives only as long as its server process (saves are CON-93).
- `host` and `port` stay valid for a developer on the LAN (the Developer screen's "Paste a link"). The link format is part of the seat contract: the change goes through Rule 1 when the rows come.

### 3.4 The local table away from home

- The Mac must stay awake while a table is open: `nat20 serve` holds a power assertion while a table has a seat (a Mac asleep is the most likely way this fails, not the network).
- The Mac's endpoint dials out to the relay, so no router setting is needed. When both sides can, the path goes direct.
- Under 0140 the phone runs the agents and calls OpenAI itself over HTTPS; iroh carries only wakes, tool calls, results and seat events. The extra hop matters for tool round trips (`agents-on-device-design.md` §8), which CON-99 measures anyway.

### 3.5 The cloud table

Here iroh buys less, and costs something.

- Fly delivers UDP only to an app with a dedicated IPv4, bound to `fly-global-services`, and to the nearest Machine of the app, not to a named one (docs.fly.io, "Running apps on UDP and TCP"). A phone cannot hole-punch to one game Machine. So a cloud table over iroh would always go through a relay.
- That is fine for latency if the relay sits in `iad` beside the Machines (one hop in one metro). It changes routing: the lobby returns the Machine's endpoint id from `/open` instead of answering `fly-replay`, and the Machine dials the relay outward.
- What it costs: the relay becomes one more always-on part. If it is down, every cloud game is down; today only Fly's own proxy has to be up. fly-replay is free and already designed.

So the one-path idea holds, but in the cloud it trades a free, built-in route for a part we run. Stas chose that (0142, option C): one connection path for the phone, wherever the table runs. The relay's uptime is therefore watched like the lobby's (the reconciler checks it), and the spike's relayed numbers are the cloud's numbers.

## 4. The relay

Remote play on a local table cannot ride n0's public relays in production (no uptime promise, rate limits). Two choices, both cheap at family scale:

| | Cost | Work |
|---|---|---|
| Self-hosted `iroh-relay` as a Fly app in `iad` (one small always-on Machine, HTTPS on the shared IPv4; QUIC address discovery needs UDP, so a dedicated IPv4, or run without it) | a few dollars a month (estimate from Fly's published rates; not measured) | a `deploy/fly/relay/` config, a certificate, a check in the reconciler |
| n0's managed relay | $19 a month plus usage past the included limits | none |

Decided (Stas, 2026-12-17): n0's public relays for the spike, then self-hosted on Fly. The relay only ever sees encrypted bytes and two IP addresses. It sits next to everything else we run on Fly, and it scales down to one Machine.

## 5. Sign in with ChatGPT (terms of 2026-12-17)

- §3.1: plan requests "must originate from the user's local runtime or a remote runtime only that user controls". Under 0140 every model request leaves the player's phone for OpenAI over HTTPS. iroh never carries a model request, a model answer or a token: this design keeps that a rule, and a test on the wire's message list shows it.
- §1: tokens are stored "local and under the user's control". Unchanged: the token stays in the phone's Keychain.
- A local table on the player's own Mac with the player's own phone is the cleanest reading of §3.1 there is: every part is theirs.
- §3.1 also forbids using "one user's subscription to fulfill another user's requests". Two cases to guard:
  - A friend's phone at Stas's Mac: the friend's agents run on the friend's phone, on the friend's plan. Fine.
  - `DirectTransport` (Stas's token on his Mac, for benches and all-AI runs) must never serve a table that a remote phone sits at. The server refuses to open a seat over iroh on a table whose agents run on `DirectTransport`.
- The terms say nothing about transport. §2.3 asks for "reasonable and appropriate" security; encrypting today's plain `ws://` LAN link helps there.

## 6. The phone in the background

iroh does not change iOS. With the app in the background the endpoint closes, as the WebSocket does now. Under 0140 the agents stop too, so the table waits; the turn resumes from the phone's checkpoint (`agents-on-device-design.md` §3) when the player returns. What iroh adds: a reconnect without DNS or address lookups, and a QUIC connection that survives a switch between Wi-Fi and cellular. The 30-minute idle limit (R6) still ends a table nobody comes back to.

## 7. The spike, before any row

One afternoon of Stas's Mac and iPhone through Remote Control, no model:

1. `nat20 serve` with an iroh endpoint beside `axum`; the scripted seat over iroh, with its pictures fetched over the same connection through `ArtGate`; n0's public relays.
2. The phone's endpoint in a throwaway Rust static library (not the runtime crate yet).
3. Measure on cellular, away from the home network: time to connect, direct or relayed and when it switched, the round trip of a scripted `ToolCall`, the time to fetch a scene's picture, reconnect after foregrounding and after Wi-Fi to cellular, the app's size change.
4. `cargo deny check` with iroh in the table's tree.

Pass: connects off-LAN with no router setting in under 3 s; reconnects on return in under 2 s; tool round trip p95 under 400 ms relayed; deny clean. A fail on any of these goes back to Stas with the numbers before rows.

## 8. Order, if accepted

1. The spike (§7).
2. The carrier seam in the table server and the link format (Rule 1, seat contract).
3. The phone's endpoint inside the runtime crate, with CON-98.
4. The relay on Fly (`iad`).
5. The cloud path: `/open` returns the game Machine's endpoint id, the Machine dials our relay outward, `fly-replay` leaves the seat and agent routes.

The local-table half does not wait on the cloud milestone, but it reaches players only through the runtime crate (CON-98), so it lands with it.

## 9. Player-facing words

None change in this design: the Table link screen still says "Start the game on your Mac and scan the square code it shows." A line for a Mac that is asleep or unreachable will come with the rows, and goes to Vera then.

## 10. Decided (Stas, 2026-12-17 11:28Z)

1. **C:** iroh for both, one path for the phone (Claude had recommended B, with C on the spike's numbers).
2. **Relay:** self-hosted on Fly.
3. **Spike:** now, on Stas's Mac and iPhone, before CON-98.
