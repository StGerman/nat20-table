# The lobby and the games' Machines on Fly (CON-77, CON-78)

Two Fly apps in `iad`, one image (design `docs/design/cloud-host-fly-design.md`, decision 0141):

- `nat20-lobby` runs `nat20 lobby` on one `shared-cpu-1x` Machine with 256 MB, which Fly starts on a
  request and stops when nobody asks. Its book (accounts, stories, which table runs) is SQLite on a
  1 GB volume.
- `nat20-tables` holds no deploy of its own: the lobby makes a Machine in it for each game
  (`nat20 game`, 512 MB) from the image it runs itself, and the Machine is gone when the game is.

The first setup (the bucket on AWS, the two apps, their secrets, the daily wake-up, the alerts) is
in [StGerman/nat20-infra](https://github.com/StGerman/nat20-infra), a private repository: none of it
depends on a commit of this one (Stas, 2027-01-02).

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
