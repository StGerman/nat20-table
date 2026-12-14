---
type: Task
id: CON-55
title: "B9: the dev harness in xtask, and the cutover"
pri: P1
dest: Ours
size: L
state: done
area: "8. Agents, game loop, interface (all new)"
---

Done: `nat20-dev play|runs|audit|check|seat` (crate nat20-devkit, Stas's card 2026-12-11; was `cargo xtask play|bench|runs|audit`) doing what `npm run play:*`, `runs:upload`, `audit:*` and Dina's narration check do, with no card bench (F22 dropped) and the run report cut to its p95 numbers (N14 narrowed), plus `nat20-dev seat <id>`, a seat that prints raw events and takes typed moves; the Rust table the default on every play command; exit rows 4 and 5 played on one build; CLAUDE.md's Commands, Layout and Architecture sections changed ("one engine process per game session" becomes "one game per table process"). Ends the freeze.

## Status

done 2026-12-14: both exit rows played on build `b10949b2` (decision 0043). Written 2026-12-06 from `docs/design/rust-table-design.md` §7.1 (B9), decision 0118. Price: about 8,600 lines, 4 PRs, 6 to 8 thread-days, 4.3 h review; one full run and about 0.75 h of Stas at the table.

2026-12-11: the dev harness moves from xtask to crate nat20-devkit and loses the bench and the verdicts (Stas's decisions in the deletion audit; see CON-56's Status).

2026-12-11: crate `nat20-devkit` with `nat20-dev audit <run>` (the roll audit and leak scan) and `nat20-dev digest <run>` (Dina's digest, `narration-digest.jsonl`), the pack taken from the run's `run.json`; they read a Rust run as they read a TS one, since the Rust run writes `run.json` and `engine-log.jsonl` (CON-54). Then `nat20-dev check <run> [--batches]` (Dina's questions and her answers read back; on the 98 recorded runs in nat20-runs it wrote the same `narration-batches.md` and `narration-check.jsonl` as `npm run audit:narration`, apart from the card pairs and the carried question, which it no longer asks, and the verdict, which it no longer writes). Then `nat20-dev runs upload [<run>…] [--repo]` (`npm run runs:upload` without the verdict; its secret scan also refuses a sign-in token). Then `nat20-dev seat <id> [--from <seq>]`: a seat in the terminal at a table of the running `nat20 serve` (raw messages printed, moves typed; at a live table the model calls still need the phone's relay or an all-AI seat). Then `nat20-dev play <adventure> [--seat ai|phone] [--local] [--upload <repo> | --no-upload]`: one live game on its own in-process table server, then the audit, the digest and the upload of its run folder (`play:full`'s run end without the verdict); Ctrl+C stops the table and still checks what it wrote. No scene subsets (`play:scene`), no profiles: the live table has one model and its limits. CON-57's upstream sync merged 2026-12-11 (table #706).

2026-12-12, the cutover: play is `cargo run --release --locked -p nat20-devkit -- play [<adventure>] [--seat phone]` (The Silent Mill unless another adventure is named; all AI unless `--seat phone`), and uploads are `nat20-dev runs upload`; npm runs no Rust (Stas, 2026-12-12: «А зачем нам npm для запуска Rust?»), so every `play:*` script and `runs:upload` left `package.json`. The other TS play commands had no Rust twin: the profiles (`play:cheap`, `play:demo`; the live table has one model and its limits), the scene subsets (`play:scene`, `play:exit`) and the dev tools (`play:card`, `play:text-yard`, `play:wagon-table`; F22 dropped). Their code stays for CON-56 to delete, run as `node --experimental-strip-types --no-warnings game/src/play/<file>.ts` where an open task still needs one (tech talk rows 3 and 5, AGT-166); the release workflow's smoke run calls the TS scene runner directly, marked for CON-56. CLAUDE.md's Commands, Layout and Architecture sections now describe the Rust table. Then the saved party (API-45, F12 kept) on the Rust table: `nat20-dev play` and `nat20 new` take `--roster <name> [--new-party | --replay-journey]` (the admin wire's `party`), the game starts from `rosters/<name>.json` of the checkout, saves the party over it after every night of a campaign and on every exit, and `run.json` records its `roster` as TS did (hash in and out, the chain); *The Way Back* plays on it. Left: the exit pair, rows 4 and 5, on one build after the sync (decision 0043), Stas's call.

2026-12-13: row 5 played: Stas at the phone seat on `b10949b2` (nat20-runs `runs/the_silent_mill-2026-12-13T20-49-46-097Z`, 52.8 min, the adventure's end, roll audit 149/149, leak scans clean; his verdict «Концовка затянута но в целом не плохо»). Its seat findings: the People page was empty (the live game built no people book), the dock said "maren is thinking" (the handle, not the name), and a coin line named a goblin by its handle ("You give Goblin_7 …"); fixed in table #752. Left: row 4, the all-AI Mill on the same build.

2026-12-14: row 4 played: the all-AI Mill on `b10949b2` (nat20-runs `runs/the_silent_mill-2026-12-14T07-53-07-866Z`, commit 52dd250), all six scenes in about 22 min to the adventure's end, no wipe, 0 fallbacks, AI turn p95 9.4 s; roll audit 161/161 cited, 0 problems; leak scan 0; digest 120/120. Both rows on one build: CON-55 done.
