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

Pass (design §7): connects off-LAN in under 3 s; reconnects on return in under 2 s; tool round trip
p95 under 400 ms relayed; `cargo deny check` clean.
