# The writers' content in nat20-studio: one content root, `content.lock` and studio's load check (CON-60)

- **Status:** Proposed, for Stas's `/lgtm`. Merging accepts every recommendation below.
- **Decision it serves:** [0127](../decisions/0127-writers-content-in-nat20-studio.md), with the licences of [0136](../decisions/0136-nat20-studio-licences.md). 0127 decided what moves and that this repository pins the studio commit. It left three questions to this design, in its own PR before code: which lookups the content root replaces, how studio's own CI loads a pack, and the order in which a format change lands in two repositories. §1 to §3 answer them; §4 to §7 are the parts the answers touch.
- **Task:** [CON-60](../../tasks/rust-table/CON-60.md). Written 2026-12-17.

## 0. What moves, what stays

0127's lists hold, applied to today's tree:

| Moves to nat20-studio | Stays here |
|---|---|
| `scenarios/` (three packs), `worlds/` (17 MB, pictures included), `lore/`, `characters/` (the four shipped characters and `templates/`), `portraits/`, `bible/`, `tools/mapgen/` with the root `package.json` and `package-lock.json` | `prompts/`, `arrivals/lines.json` (the clerk's screen words; they change with the screen's code, as the prompts do), `content/registries/` (rules data for the engine, Rule 6), `maps/flat_arena.obj`, `crates/nat20-api-server/data/` (the contract fixtures' scenes), `contract/`, `docs/`, `tasks/` |

`arrivals/` is the one call 0127 did not make. It stays: the clerk's lines are keyed to the answers the screen offers, and the code that offers them is here.

The npm entry leaves `dependabot.yml` with `package.json`; studio gets its own.

## 1. One content root, and the lookups it replaces

**The root.** `nat20_api_server::paths::studio_root()`: `$NAT20_STUDIO` when it is set and not empty, else `<repo>/studio/`, a checkout made by `cargo run -p xtask -- studio` (§4). It is defined once, in the engine crate, because the table runs the engine in process and both read characters and worlds. A missing root is a load error that names the command that makes it, never an empty game.

The name is *studio*, not *content*, because `content/registries/` already means the registry overlay.

**What reads from it instead of the repository root:**

| Today | After |
|---|---|
| `nat20_table::pack::repo()` joined with `scenarios/` (play, the server's `/open`, devkit, tests) | `studio_root().join("scenarios")`; `repo()` stays for `prompts/`, `arrivals/`, `maps/` |
| `paths::pregens_dir()` default `characters/` | `studio_root()/characters`; `$NAT20_PREGENS_DIR` still wins |
| `paths::worlds_dir()` default `worlds/` | `studio_root()/worlds`; `$NAT20_WORLDS_DIR` still wins |
| `pack::campaign::world_dir(pack, map)`, fallback `repo()/worlds/<map>` | fallback `paths::worlds_dir().join(map)`, so `$NAT20_WORLDS_DIR` wins here too; a pack's own `worlds/` still comes first |
| `ArtRoots::of_repo(repo)` (`worlds/`, `portraits/`) | `ArtRoots::of_studio(root)` |
| `paths::data_dir()`, `maps_dir()`, `characters_dir()` (made heroes, CON-92), the prompts' lookups | unchanged: not writers' content |

The per-directory variables stay as overrides, so the Fly image and the tests that point at a temporary folder keep working. No other variable is added.

`$NAT20_REPO` narrows: today it reaches packs and worlds (`pack::repo()`, `nat20-dev`'s pack lookup in `main.rs`, `world_dir`); after the move it reaches only `prompts/`, `arrivals/` and `maps/`, and packs and worlds follow `$NAT20_STUDIO`. The doc comments of `pack::repo()` and `nat20-dev`'s `main.rs` and the `nat20` command's help say so in PR 2, so nobody sets `$NAT20_REPO` to play another checkout's packs and gets the build's studio instead.

## 2. How studio's CI loads a pack

**The pack check goes; a load takes its place.** Stas dropped the separate pack checks on 2026-12-11 (F21; 0124 already says a pack that does not load fails at load). So `nat20-dev pack check` and `pack/check.rs` (1,137 lines) and its test are removed, with the `DEPRECATED(CON-60)` marks that wait on this answer, the Russian checks (F08) and the card words they were the last reader of. What remains is a new `nat20-dev pack load [--json] [pack ...]`: each pack read by the table's own reader, then every scene loaded by an in-process engine in order with the party carried in, which is the part of today's check that finds what breaks a game (about 200 lines, moved out of `check.rs` as they are). It prints the engine's refusals per pack and exits non-zero on any. `lexical` moves to `pack/deeds.rs` first, as its mark says. `pack places` stays.

**Studio's CI**, on every PR and push to its `main`, on `ubuntu-latest`:

1. Check out studio, and nat20-table at `main`.
2. Build `nat20-dev` (`cargo build --release --locked -p nat20-devkit`, with the Rust cache: about 8 minutes cold, 2 warm).
3. `NAT20_STUDIO=<studio checkout> nat20-dev pack load` for every pack.
4. The map generator's own checks, as it runs them now.

It builds from source rather than downloading a binary that this repository's CI publishes: no release machinery, and no binary on a public release page. Revisit if the job passes 10 minutes warm.

A missing picture does not refuse a load, so `pack load` also keeps the checks that every file a record names is there: a person's portrait (`check.rs`, the people checks) and a place's pictures and plans (`places.rs`, `pack_place_problems`). They move with the load, as reader functions that `pack load` calls, before the rest of the check goes. Studio's CI never calls a model.

## 3. The order of a format change across two repositories

A format change lands as an additive change first, as Rule 2 does for the wire:

1. **Table PR:** the reader learns the new format and keeps reading the old. `content.lock` is unchanged; the suite is green on today's content.
2. **Studio PR:** the content moves to the new format. Its CI loads it with table `main`, which now reads both.
3. **Table PR, the bump:** `content.lock` names that studio commit, and the old reader goes if nothing reads it. The suite runs on the new content.

A change that cannot be read both ways runs the two PRs together instead, table first: studio's PR stays open, the table PR sets `content.lock` to the studio PR's head (CI fetches it by commit, which GitHub serves for an open PR's head) and merges; studio's PR then re-runs its CI against the new table `main`, which reads the new format, and merges by merge commit (like the fork), so the commit the lock names stays reachable from studio's `main`. The table PR's own CI is where the pair is tested: it runs the suite and `pack load` with the new reader on the studio PR's head. The studio PR's CI stays red until the table PR merges, and it does not merge red. Studio's `main` is never red, and the table's `main` is never red either, because its lock already names content it reads. The studio PR's branch is not deleted before it merges.

Who bumps: the thread that merges a studio PR opens the bump PR in the same turn. A weekly non-blocking `studio-drift` job here, like `core-drift`, runs the suite against studio's `main` and says when the lock falls behind.

## 4. `content.lock` and the checkout

- `content.lock` at the root: one line, the studio commit (40 hex digits). The repository's address is in `xtask`, not in the file.
- `cargo run -p xtask -- studio` clones `github.com/StGerman/nat20-studio` into `studio/` (in `.gitignore`), or fetches into it, and checks out the commit in `content.lock`. `--check` only says whether `studio/` sits on that commit.
- CI: every job that builds or tests the table runs `xtask studio` first (`rust-test`, `rust-test-arm64`, `visibility`). The clone is shallow at the commit.
- A writer who works in both repositories points `$NAT20_STUDIO` at their own studio checkout. Such a run is not clean (§5), which is the point.
- Stas's two Mac checkouts each get their own `studio/`.

## 5. `run.json`

`build` gets `studio_commit` and `studio_lock` (from `content.lock`, stamped by `build.rs` as the table commit is). `dirty` becomes true also when the studio checkout has changes or sits on a commit other than the lock. A studio folder with no `.git` (the Fly image, §7) is read from its `COMMIT` file and counts as clean when that commit equals the lock: the image is built only from a clean `xtask studio` checkout. A folder with neither is `unknown` and dirty, as a failed `git` is today. `runs upload` already reads `table_commit`; it reads `studio_commit` beside it. A run is clean only at the pair the lock names, as 0127 says, so an exit run is played after `xtask studio`.

## 6. The tests

The suite reads the real packs: 12 integration test files and unit tests in `nat20-table`, `nat20-devkit`, `nat20-world` and `nat20-duel` read *The Silent Mill*, *Fair in Wend*, *The Way Back*, Wend and the four characters. They keep doing so through `studio_root()`; a test that finds no root fails with the `xtask studio` line, never skips (CLAUDE.md Rule 8). No copy of the packs or worlds stays here for tests: two copies drift, and the lock already names the one the suite passed on.

**The contract fixtures are the exception.** Seven of them (`cast`, `escort`, `margin_notes`, `own_move`, `place_npcs`, `roster`, `site`) load `fighter_l2`, `cleric_l2`, `wizard_l2` and `barbarian_l2` through `pregens_dir()`, and `cast` records the error text that lists every known character. They test the wire, not the writers' characters, so they must not change when studio adds one. The four builds as they are at the move become fixture input at `contract/fixtures/characters/`, owned by the contract like `crates/nat20-api-server/data/scenes/`, and the conformance test points `$NAT20_PREGENS_DIR` there. That folder changes only with a fixture, under Rule 1; it is the one copy kept, and it is input to the wire's tests, not the game's content. `crates/nat20-api-server/data/` does not read studio and is unchanged. `contract/seat/goldens/` stays here; nat20-app's `ci/pull-goldens.sh` already reads it (app #61), so the app's only change is its Credits licence line (0127).

## 7. The Fly image (0141)

The image is built from a table commit, so it carries the studio checkout at that commit's `content.lock`: the image build runs `xtask studio` and copies `studio/` (without `.git`) beside the binary, writing the commit into `studio/COMMIT` for `run.json`. A game Machine therefore plays exactly the pair the image was built from; a content change reaches new games by a bump PR and the merge that deploys it. Until the Fly image exists (CON-77), this is a line in its task.

## 8. The PRs, in order

1. **Studio, first push** (Stas creates the repository public under 0136, or a thread creates it private on his word and he makes it public): the moved paths with their history (`git filter-repo` of this repository), the licence files, `CONTRIBUTING.md`, the PR template, Zoya's and Vera's agent files, the CI of §2. Its CI can't pass until PR 3 merges here, since `pack load` arrives there; the first push is re-run then.
2. **Table, the root:** `studio_root()` and the table of §1, defaulting to this repository's root while `content.lock` does not exist; the contract fixtures' characters of §6. No behaviour change; the suite stays green.
3. **Table, `pack load`:** §2's command; the pack check and its marks go.
4. **Table, the move:** the paths leave, `content.lock`, `xtask studio`, CI, `run.json`, `studio-drift`, and every path and licence line 0127 lists (CLAUDE.md, `README.md`, `NOTICE.md`, `.github/`, live docs, open tasks, agent files). Accepted decisions, closed tasks and `docs/tasks-done.md` stay as written.
5. **App:** the Credits licence line.
6. **Exit:** an all-AI *Silent Mill* on the pair of commits, then CON-60 and CON-56 close.

## 9. Rejected

- **A copy of the content kept here for the tests:** drifts from studio the first week.
- **A prebuilt `nat20-dev` downloaded by studio's CI:** faster, but a release pipeline and a public binary for a job that runs a few times a day.
- **Keeping the pack check in studio's CI:** Stas dropped those checks (F21); a load that refuses already says what breaks a game.
- **Submodule, or content fetched at build time:** rejected in 0127.
