# The cloud's one image (CON-77, decision 0141): the lobby (`nat20 lobby`) and every game's Machine
# (`nat20 game`) run the same `nat20` binary. Built from the repository root, a full clone: the
# binary carries its commit. `deploy.sh` builds it on Fly's builder.
FROM rust:1.100.1-bookworm AS build
WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    set -eu; \
    cargo run -q --locked -p xtask -- studio; \
    cargo build --release --locked -p nat20-cli; \
    # What the binary reads at the paths it was built at: our files here, and core's registries
    # and levels in cargo's checkout of the fork. `core/` itself only has to be there.
    core=$(dirname "$(cargo metadata --locked --format-version 1 \
      | grep -o '"manifest_path":"[^"]*/git/checkouts/nat20-[^"]*/core/Cargo.toml"' \
      | head -n 1 | cut -d '"' -f 4)"); \
    mkdir -p /image/app/crates /image/app/studio "/image$core" /image/usr/local/bin; \
    cp target/release/nat20 /image/usr/local/bin/; \
    cp -r "$core/../assets" "/image$core/../"; \
    cp -r arrivals content content.lock maps prompts LICENSE NOTICE.md /image/app/; \
    for crate in api-server cli table; do mkdir "/image/app/crates/nat20-$crate"; done; \
    cp -r crates/nat20-api-server/data /image/app/crates/nat20-api-server/; \
    git rev-parse HEAD > /image/app/COMMIT; \
    cd studio; \
    cp -r characters lore portraits scenarios worlds LICENSE NOTICE.md /image/app/studio/; \
    git rev-parse HEAD > /image/app/studio/COMMIT

FROM debian:bookworm-slim
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=build /image /
WORKDIR /app
# An image that lacks a file a game reads ends here, before anybody is given it.
RUN nat20 packs
# The lobby's volume; on a game's Machine, its own disk, which goes with it.
ENV NAT20_HOME=/data
# A game's Machine is asked for with `game` in the place of `lobby` (`crates/nat20-lobby/src/fly.rs`).
ENTRYPOINT ["nat20"]
CMD ["lobby"]
