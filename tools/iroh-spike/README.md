# iroh spike (decision 0142)

Throwaway. Measures what `docs/design/iroh-transport-design.md` §7 asks before any row: an iPhone
dialing a table on the Mac by its endpoint id, off the home network, through n0's public relays.

- `cargo run --release --bin table -- <folder with a picture>`: the table side. Prints its endpoint
  id; keeps its key in `~/.nat20/iroh-spike.key`; logs each phone's path (relay or direct) as it
  changes.
- `cargo run --release --bin phone -- <id> <picture>`: the phone side from a terminal;
  `IROH_SPIKE_RELAY_ONLY=1` forces the relay, as a cloud table on Fly would see it.
- `./build-ios.sh`: the static library for the iPhone, the harness app (`ios/`), installed on the
  paired phone.
- `IROH_SPIKE_RELAY=<url>` and `IROH_SPIKE_RELAY_TOKEN=<token>` put both sides on our own relay
  (`deploy/fly/relay/`, CON-103) instead of n0's; the phone side then dials the table's id with
  that relay named, as the link's `via` will. `build-ios.sh` bakes them into the harness when they
  are set in its shell.

Pass (design §7): connects off-LAN in under 3 s; reconnects on return in under 2 s; tool round trip
p95 under 400 ms relayed; `cargo deny check` clean.

## Results, 2026-12-17 (Stas's iPhone 14 Pro Max on cellular, table on his MacBook Air at home)

Through n0's public relays (`euc1`). The same numbers from Mac to Mac first, then the phone.

| Measure | Pass | Phone, direct | Phone, relay only (a cloud table) | Verdict |
|---|---|---|---|---|
| Connect off the home network, by endpoint id | < 3 s | 0.76 s (relay first, direct after 1.17 s) | 0.46 s | pass |
| Reconnect on return from 2 min in the background | < 2 s | 0.45 s (direct after 0.96 s) | | pass |
| 1 KB round trip (a tool call), p95 of 50 | < 400 ms | 97 ms, then 39 ms | 152 ms | pass |
| 318 KB picture | none set | 164 ms | 2.76 s (Mac to Mac 2.6 s) | needs our relay |
| Wi-Fi ↔ cellular while connected | survives | | stayed up, no reconnect | pass |
| `cargo deny check bans licenses sources` | clean | | | fails on `webpki-roots` (CDLA-Permissive-2.0, not on the allow-list) |

- The connection does not survive 2 minutes in the background (`timed out`), as expected on iOS; the reconnect is what counts.
- The app is 16 MB with the iroh library (unstripped `.a` 151 MB before linking).
- The relayed picture is the one miss. It is the same from the Mac, so it is the public relay's throughput, not the phone. Re-measure on our own relay on Fly before cloud art goes through it.

## Our own relay on Fly, 2026-12-24 (CON-103)

`nat20-relay` in `iad` against n0's public relay, which picked `use1`, also in Virginia, that
morning. Both ends on Stas's MacBook Air at home in Israel, relay only, medians of 5 runs in the
same hour, a 318,000-byte file.

| Measure | Our relay | n0's public relay |
|---|---|---|
| Picture | 1.85 s (1.76 to 1.92) | 7.07 s (7.04 to 7.13) |
| Connect | 0.72 s | 0.85 s |
| 1 KB round trip, p95 of 50 | 292 ms | 307 ms |

- The round trips are nearly equal, so distance does not explain the difference: the public relay's
  throughput does. With a wrong token nothing connects.
- 2026-12-17's 2.6 s through n0 went over Frankfurt, so it does not compare with these.
- Here every byte crosses the ocean twice (Mac, relay, Mac). A cloud table sits beside the relay,
  so its bytes cross once. That path, and the iPhone's, are not measured yet.
