# nat20-table

An AI-run D&D 5e table (2024 rules, SRD 5.2.1): an AI DM and AI players, plus one human, play through a text UI on top of the [Nat20](https://github.com/MadsWedendahlKruse/nat20) rules engine. The engine owns every roll; the AI only narrates and decides.

- Rules for contributors and Claude Code sessions: [CLAUDE.md](CLAUDE.md)
- System design: [docs/design/system-design.md](docs/design/system-design.md)
- Demo scope and acceptance criteria: [docs/scope/demo-run-scope.md](docs/scope/demo-run-scope.md)
- Living world scope (Milestone 9 on): [docs/scope/living-world-scope.md](docs/scope/living-world-scope.md)
- First local run on a Mac (Milestone 6 live runs): [docs/runbook/first-local-run.md](docs/runbook/first-local-run.md)
- Engine API contract: [crates/nat20-api-contract](crates/nat20-api-contract) (source of truth), [contract/protocol.md](contract/protocol.md), generated schema in [generated/](generated/)

## Play it

On an Apple Silicon Mac:

1. Install the Apple command-line tools (`xcode-select --install`) and Rust through rustup (https://rustup.rs); the repo's `rust-toolchain.toml` picks the release. The agents run on your own ChatGPT sign-in: carried by the Fine Print app on your phone, or kept in the file `NAT20_CHATGPT_TOKEN_FILE` names when every character is an AI player.
2. Clone it:
   ```bash
   git clone https://github.com/StGerman/nat20-table && cd nat20-table
   cargo run -p xtask -- studio   # the adventures, worlds and characters, from nat20-studio
   ```
3. Play: `cargo run --release --locked -p nat20-devkit -- play --seat phone` is *The Silent Mill* with you at the human's seat in the Fine Print app (scan the QR code it prints); `cargo run --release --locked -p nat20-devkit -- play` is the same adventure with every character an AI player. Name another adventure's folder to play it (`cargo run --release --locked -p nat20-devkit -- play fair_in_wend --seat phone`). The table plays in English. The first start compiles the table, which takes several minutes. Every run writes its folder under `runs/`, then checks it: the roll audit, printed at the end, checks each roll the table spoke of against the engine's log (`cargo run --release --locked -p nat20-devkit -- audit <run>` runs it again). With `NAT20_RUNS_REPO` set, the folder is uploaded to that repo.

Both are `nat20-dev play` (crate `nat20-devkit`); `cargo run --release --locked -p nat20-devkit -- play --help` lists its flags. A run uses your ChatGPT plan's limits.

## Develop

```bash
cargo run -p xtask -- gen      # regenerate the schemas, hashes and Swift wire types from the contract crates
cargo test --locked            # unit tests and contract fixture replay
cargo run -p nat20-cli -- serve   # the table server: many tables by id, the phone's link and QR
cargo run -p nat20-api-server  # the engine alone, on stdio
```

Licences: code MIT ([LICENSE](LICENSE)); our adventure content, in [nat20-studio](https://github.com/StGerman/nat20-studio), CC BY-NC 4.0. Rules data derives from the SRD 5.2.1 (CC-BY-4.0, Wizards of the Coast). Attribution and trademark notices: [NOTICE.md](NOTICE.md).
