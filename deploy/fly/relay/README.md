# Our iroh relay on Fly (CON-103)

`iroh-relay` 1.7.0, n0's published image pinned by digest, as its own Fly app `nat20-relay` in
`iad`: one `shared-cpu-1x` Machine with 256 MB, always on, HTTPS on Fly's shared IPv4 and an IPv6
(design `docs/design/iroh-transport-design.md` §4, decision 0142).

- Fly's edge holds the certificate and hands plain HTTP to the relay on port 80; the relay sees
  only encrypted QUIC packets between two endpoints, never what a table says.
- No QUIC address discovery: it needs UDP on a dedicated IPv4 ($2 a month), and a cloud table is
  always relayed anyway (design §3.5). Direct paths for a table on a Mac still form through
  hole punching, with n0's DNS for address lookup.
- Only our endpoints relay through it: each presents the bearer token in the Fly secret
  `IROH_RELAY_ACCESS_TOKEN` (`access.shared_token`). The token keeps strangers' traffic off our
  bill; it is not a secret against someone who unpacks the app. When the front exists (CON-73),
  `access.http` can ask it instead, by endpoint id.
- `GET /healthz` is Fly's health check, and the reconciler's (CON-100).

## First deploy (once, on a Mac signed in to Fly)

```bash
cd deploy/fly/relay
fly apps create nat20-relay
mkdir -p ~/.nat20 && (umask 077; openssl rand -hex 24 > ~/.nat20/relay-token)
fly secrets set --app nat20-relay --stage IROH_RELAY_ACCESS_TOKEN="$(cat ~/.nat20/relay-token)"
fly deploy --ha=false
curl -s https://nat20-relay.fly.dev/healthz
```

Later deploys: `fly deploy` from this folder. A new iroh-relay release is a new digest in the
`Dockerfile`, in its own PR.

## Pointing the spike at it

```bash
export IROH_SPIKE_RELAY=https://nat20-relay.fly.dev/ IROH_SPIKE_RELAY_TOKEN="$(cat ~/.nat20/relay-token)"
cargo run --release --bin table -- <folder with a picture>          # one terminal
IROH_SPIKE_RELAY_ONLY=1 cargo run --release --bin phone -- <id> <picture>   # another
```

`tools/iroh-spike/build-ios.sh` bakes the same two settings into the iPhone harness when they are
set in its shell.
