# The lobby and the games' Machines on Fly (CON-77, CON-78)

Before this, the bucket: `deploy/aws/README.md`, up to the key. Two Fly apps in `iad`, one image (design `docs/design/cloud-host-fly-design.md`, decision 0141):

- `nat20-lobby` runs `nat20 lobby` on one `shared-cpu-1x` Machine with 256 MB, which Fly starts on a
  request and stops when nobody asks. Its book (accounts, stories, which table runs) is SQLite on a
  1 GB volume.
- `nat20-tables` holds no deploy of its own: the lobby makes a Machine in it for each game
  (`nat20 game`, 512 MB) from the image it runs itself, and the Machine is gone when the game is.

## First time (once, on a Mac signed in to Fly)

```bash
fly apps create nat20-lobby
fly apps create nat20-tables
# What a game's Machine reaches our relay with (CON-103).
fly secrets set --app nat20-tables --stage NAT20_RELAY_TOKEN="$(cat ~/.nat20/relay-token)"
# The lobby's leave to make Machines in nat20-tables and nowhere else, and the key its Machines'
# passes are made with.
fly secrets set --app nat20-lobby --stage \
  NAT20_FLY_TOKEN="$(fly tokens create deploy --app nat20-tables --name nat20-lobby --expiry 8760h)" \
  NAT20_LOBBY_KEY="$(openssl rand -hex 32)"
# The bucket and its key: the second block of deploy/aws/README.md.
deploy/fly/lobby/deploy.sh
curl -s https://nat20-lobby.fly.dev/nonce
# Wakes the lobby once a day, so what was left over is tidied when nobody plays (design §3).
fly machine run docker.io/curlimages/curl:8.11.1 --app nat20-tables --region iad \
  --schedule daily --restart no -- -fsS https://nat20-lobby.fly.dev/nonce
```

Fly's billing page has an alert by e-mail; set it at $10.

The token is good for a year; a new one is the same `fly secrets set` with that line alone. Nothing
here is ever written into a file.

## Every deploy

By itself: `.github/workflows/cloud.yml` deploys each green commit of main (CON-167), and an app gets
the newest table it can talk to. Games that run stay on their image. By hand it is
`deploy/fly/lobby/deploy.sh` from a clean, full clone at the commit to deploy.

The workflow's leave is one secret with two tokens, for a year, each of one app. Once:

```bash
token() { fly tokens create deploy --app "$1" --name github --expiry 8760h; }
printf '%s,%s' "$(token nat20-lobby)" "$(token nat20-tables | sed 's/^FlyV1 //')" |
  gh secret set FLY_API_TOKEN --repo StGerman/nat20-table
```

To hold the cloud where it is: `gh workflow disable cloud --repo StGerman/nat20-table`, and `enable`.

- Back: `deploy.sh registry.fly.io/nat20-tables:<label>`; labels: `fly releases --image --app nat20-lobby`.
- Who signed up, and what runs: `fly ssh console --app nat20-lobby -C "nat20 accounts"`.
- A game's log: `fly logs --app nat20-tables`. No log has a link, a pass or a token.
