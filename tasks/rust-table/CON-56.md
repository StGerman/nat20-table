---
type: Task
id: CON-56
title: "B10: the TypeScript leaves the repository"
pri: P1
dest: Ours
size: M
state: todo
area: "8. Agents, game loop, interface (all new)"
---

Done: `game/`, `packages/engine-client`, `tools/codegen`, `package.json` and the lockfile removed; `tools/mapgen/` moved as it is to the new repository nat20-studio (Stas's card, 2026-12-11; was: rendered through `resvg`); every `DEPRECATED(CON-56)` place removed, or moved to crate nat20-devkit; `tasks` and the breaking-change check in xtask; the `ts` and `page` CI jobs removed and `ci-ok` updated; Dependabot's npm entry removed (exit row 6).

## Status

todo. Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B10), decision 0118. Price: about +1,400 and -47,000 lines, 2 PRs, 2 to 3 thread-days, 1.25 h review.

2026-12-11, the deletion audit ("Code to delete after CON-56", Claude Doc https://claude.ai/artifact/4SdwRBieRBP462wYjt3vCU) and Stas's decisions in its Decision column: dropped N01 (old recordings replay), N02 (byte-equal to TS), N22 (the table writes the seat's sentences), F08 (two languages in table code), F21 (pack check), F22 (dev tools; the roll audit stays), F23 (the browser page seat), N14 narrowed to the p95 numbers; F29 to F31 and F35 come back as rig side agents (decision 0123); F33, F34 and F36 become prompt text; cards go without a generated deck (decision 0124). Homes (card): repository nat20-studio for mapgen, art and editors; crate nat20-devkit (bin `nat20-dev`) in this workspace for Dina's digest and check, run upload, the replay oracles and `nat20-dev seat`. Marked places on main (`git grep "DEPRECATED(CON-56)"`): `crates/nat20-duel/src/balance.rs`, `crates/nat20-duel/src/bin/audit.rs`, `crates/nat20-duel/src/bin/balance.rs`, `crates/nat20-duel/src/bin/digest.rs`, `crates/nat20-duel/src/digest.rs`, `crates/nat20-world/src/deck.rs:842`, `game/src/agents/describe.ts`, `game/src/agents/language.ts`, `game/src/agents/preview.ts`, `game/src/agents/suggest.ts`, `game/src/check/answers.ts`, `game/src/check/cli.ts`, `game/src/check/digest.ts`, `game/src/check/judge.ts`, `game/src/check/narration.ts`, `game/src/check/show.ts`, `game/src/page/main.ts`, `game/src/play/bench-report.ts`, `game/src/play/bench.ts`, `game/src/play/card.ts`, `game/src/play/engine-fetch.ts`, `game/src/play/page-host.ts`, `game/src/play/preflight.ts`, `game/src/play/run.ts:375`, `game/src/play/runs.ts`, `game/src/play/seat-replay.ts`, `game/src/play/text-yard-proof.ts`, `game/src/play/text-yard.ts`, `game/src/play/upload.ts`, `game/src/play/wagon-table.ts`, `game/src/seat-wire/seat-record.ts`, `game/src/table/loop.ts:2341`, `game/src/table/loop.ts:2960`, `game/src/ui/input.ts`, `game/src/ui/lines.ts`, `tools/mapgen/lib.ts`, `tools/release/package.mjs`. The Rust port stack (`crates/nat20-table`, `crates/xtask`, table #663 to #688) is marked once it lands on main; its pieces are listed in the audit. Still owed before this task can close (the audit's findings): `crates/nat20-table` reads `game/src/table/ru/options.json` through `include_str!`, portraits under `game/src/page/portraits/`, golden tapes under `game/test/goldens/` (the app's oracle goes with F23 and N22), and `game/test/fixtures/m7_*` for nat20-duel's tests.
