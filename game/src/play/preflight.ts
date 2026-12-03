// Checks that a Mac is ready for live runs (runbook Part 1) without calling a model: `npm run preflight`.
// Each line is one Part 1 item, with what to do when it fails. The one thing it changes is the engine
// build: it builds the binary the runs start, so that binary matches the checkout. It runs the same in
// a terminal and through Remote Control, and exits 1 when a live run would fail to start, or when the
// narration judge (still on Claude, decision 0091) would bill the API instead of the Claude plan.
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
// Node built-ins and our own dependency-free modules only: the preflight must run before `npm ci`.
import { readTokenFile } from "../agents/responses/direct.ts";
import { agentEnv } from "../agents/env.ts";
import { engineBinary, prebuiltEngine, REPO } from "../paths.ts";

interface Check {
  /** "note" is shown and never fails the preflight. */
  ok: boolean | "note";
  what: string;
  detail: string;
  fix?: string;
}

// Generous: the first `cargo` call in the repo installs the pinned Rust release, and the first engine
// build fetches `nat20_core` and takes a few minutes.
const sh = (cmd: string, args: string[], env?: NodeJS.ProcessEnv) =>
  spawnSync(cmd, args, { cwd: REPO, encoding: "utf8", timeout: 600_000, ...(env ? { env } : {}) });
const rel = (file: string) => path.relative(REPO, file) || file;

function node(): Check {
  const [major, minor] = process.versions.node.split(".").map(Number);
  return {
    ok: major > 22 || (major === 22 && minor >= 6),
    what: "Node 22.6 or later",
    detail: `node ${process.versions.node}`,
    fix: "brew install node@22, or nvm install in the repo",
  };
}

function packages(): Check {
  const zod = path.join(REPO, "node_modules/zod/package.json");
  const ok = existsSync(zod);
  return { ok, what: "Node packages", detail: ok ? "installed" : "not installed", fix: "npm ci" };
}

function rust(): Check {
  const fetched = prebuiltEngine();
  if (fetched) return { ok: "note", what: "Rust", detail: `not needed: the runs use the engine fetched into ${rel(fetched)} (npm run engine:fetch)` };
  const pinned = /channel\s*=\s*"([^"]+)"/.exec(readFileSync(path.join(REPO, "rust-toolchain.toml"), "utf8"))?.[1] ?? "?";
  const r = sh("cargo", ["--version"]);
  const version = r.error || r.status !== 0 ? undefined : r.stdout.trim();
  return {
    ok: version?.includes(pinned) ?? false,
    what: `Rust ${pinned} (rust-toolchain.toml)`,
    detail: version ?? "cargo not found",
    fix: version ? "rustup installs the pinned release on the first cargo call in the repo: rustup show" : "npm run engine:fetch plays on a released engine with no Rust; to build it yourself: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh",
  };
}

/** Builds the binary the runs start (the release build if there is one, else the debug build). */
function engine(): Check {
  const binary = engineBinary();
  const fetched = prebuiltEngine();
  if (fetched) {
    let built = "";
    try {
      const made = JSON.parse(readFileSync(path.join(fetched, "engine.json"), "utf8")) as { table_commit?: string };
      built = made.table_commit ? `, built from ${made.table_commit.slice(0, 7)}` : "";
    } catch {
      // An engine fetched before engine.json existed: the binary alone.
    }
    return { ok: existsSync(binary), what: "Engine fetched from a release", detail: `${rel(binary)}${built}`, fix: "npm run engine:fetch" };
  }
  if (process.env.NAT20_API_SERVER) {
    return { ok: existsSync(binary), what: "Engine", detail: `NAT20_API_SERVER=${binary}`, fix: "point NAT20_API_SERVER at a built nat20-api-server, or unset it" };
  }
  const release = binary.includes(`${path.sep}release${path.sep}`);
  // Into the repository's own target folder, where the runs look, even with CARGO_TARGET_DIR set.
  const args = ["build", "--locked", "-p", "nat20-api-server", "--target-dir", path.join(REPO, "target"), ...(release ? ["--release"] : [])];
  const built = sh("cargo", args);
  const ok = !built.error && built.status === 0;
  return {
    ok,
    what: "Engine built from this checkout",
    detail: ok ? rel(binary) : `cargo ${args.join(" ")} failed${built.stderr ? `: ${built.stderr.trim().split("\n").at(-1)}` : ""}`,
    fix: `cargo ${args.join(" ")}, and read its errors`,
  };
}

/**
 * Where the model calls come from (AGT-149, decision 0105): the phone carries them in a phone run, and
 * a run on this Mac alone posts with a ChatGPT sign-in kept in a file. No Claude login is used.
 */
/**
 * The narration judge still runs on Claude at the end of a run with a model DM (decision 0091), until
 * it leaves the run for the dev process (Stas, 2026-11-28): its login is checked for that alone.
 */
function claudeCode(): Check[] {
  // With the environment the agents get, so the login checked is the one they will use.
  const env = agentEnv(process.env);
  const version = sh("claude", ["--version"], env);
  if (version.error || version.status !== 0) {
    return [{ ok: false, what: "Claude Code, for the narration judge", detail: "claude not found", fix: "npm install -g @anthropic-ai/claude-code" }];
  }
  let status: { loggedIn?: boolean; authMethod?: string } = {};
  try {
    status = JSON.parse(sh("claude", ["auth", "status", "--json"], env).stdout);
  } catch {
    // Not logged in, or an older Claude Code without `auth status`: reported below.
  }
  const apiKey = /api.?key/i.test(status.authMethod ?? "");
  return [
    { ok: true, what: "Claude Code, for the narration judge", detail: version.stdout.trim() },
    {
      ok: status.loggedIn === true && !apiKey,
      what: "Claude Code logged in with your subscription",
      detail: status.loggedIn === true ? `login method: ${status.authMethod ?? "unknown"}` : "not logged in",
      fix: apiKey ? "claude auth logout, then claude and /login with the subscription account" : "claude, then /login with the subscription account",
    },
  ];
}

function noApiKey(): Check {
  const set = Boolean(process.env.ANTHROPIC_API_KEY);
  return {
    ok: !set,
    what: "No API key in the shell",
    detail: set ? "ANTHROPIC_API_KEY is set, so a run would bill the API" : "ANTHROPIC_API_KEY is not set",
    fix: "unset ANTHROPIC_API_KEY, and remove it from ~/.zshrc",
  };
}
function chatgpt(): Check {
  const file = process.env.NAT20_CHATGPT_TOKEN_FILE;
  if (!file) return { ok: "note", what: "ChatGPT", detail: "the phone carries the calls (npm run play:phone); runs on this Mac alone need NAT20_CHATGPT_TOKEN_FILE" };
  try {
    readTokenFile(file);
    return { ok: true, what: "ChatGPT sign-in for runs on this Mac", detail: rel(file) };
  } catch (error) {
    return { ok: false, what: "ChatGPT sign-in for runs on this Mac", detail: error instanceof Error ? error.message : String(error), fix: "point NAT20_CHATGPT_TOKEN_FILE at a ChatGPT sign-in, or unset it and play with the phone" };
  }
}


function terminal(): Check {
  const tty = Boolean(process.stdin.isTTY && process.stdout.isTTY);
  return {
    ok: "note",
    what: "Terminal",
    detail: tty
      ? "this is a terminal: npm run play:exit can run here"
      : "no terminal here (Remote Control or a pipe): every run works here except npm run play:exit and --seat ink",
  };
}

/** On macOS, whether the Mac runs on its battery: a two-hour run should be on power (M7 design §3.1). */
function power(): Check | undefined {
  if (process.platform !== "darwin") return undefined;
  const batt = sh("pmset", ["-g", "batt"]);
  if (batt.error || batt.status !== 0) return undefined;
  const onBattery = batt.stdout.includes("Battery Power");
  return {
    ok: "note",
    what: "Power",
    detail: onBattery ? "on battery: plug the Mac in before npm run play:full (the run keeps it awake with caffeinate)" : "on power",
  };
}

/** The runs repo the play commands upload to (AGT-41): set, and reachable with your git login. */
function runsRepo(): Check {
  const repo = process.env.NAT20_RUNS_REPO;
  if (!repo) {
    return { ok: "note", what: "Runs repo", detail: "NAT20_RUNS_REPO is not set, so runs stay in runs/; to upload them, export NAT20_RUNS_REPO=StGerman/nat20-runs in ~/.zshrc" };
  }
  const url = /^[\w.-]+\/[\w.-]+$/.test(repo) && !existsSync(repo) ? `https://github.com/${repo}.git` : repo;
  const seen = spawnSync("git", ["ls-remote", "--quiet", url], { encoding: "utf8", timeout: 30_000, env: { ...process.env, GIT_TERMINAL_PROMPT: "0" } });
  return {
    ok: seen.status === 0,
    what: "Runs repo reachable",
    detail: seen.status === 0 ? `${repo}` : `git ls-remote ${url} failed: ${(seen.stderr || seen.error?.message || "").trim().split("\n").at(-1)}`,
    fix: "create the private repo StGerman/nat20-runs on GitHub, and check that git can push to github.com with your login (gh auth setup-git)",
  };
}

function checkout(): Check {
  const head = sh("git", ["log", "-1", "--format=%h %s"]).stdout.trim();
  const branch = sh("git", ["branch", "--show-current"]).stdout.trim() || "detached";
  const dirty = sh("git", ["status", "--porcelain", "--untracked-files=no"]).stdout.trim() !== "";
  return { ok: "note", what: "Checkout", detail: `${branch} at ${head}${dirty ? ", with local changes" : ""}` };
}

const checks = [node(), packages(), rust(), engine(), chatgpt(), ...claudeCode(), noApiKey(), terminal(), ...[power()].filter((c) => c !== undefined), runsRepo(), checkout()];
console.log("Preflight for live runs (docs/runbook/first-local-run.md, Part 1). Nothing here calls a model.\n");
for (const c of checks) {
  console.log(`${c.ok === "note" ? "·" : c.ok ? "✓" : "✗"} ${c.what}: ${c.detail}`);
  if (c.ok === false && c.fix) console.log(`    fix: ${c.fix}`);
}
const failed = checks.filter((c) => c.ok === false).length;
console.log(failed === 0 ? "\nReady: every check passed." : `\n${failed} check${failed === 1 ? "" : "s"} failed. Fix ${failed === 1 ? "it" : "them"} and run npm run preflight again.`);
process.exitCode = failed === 0 ? 0 : 1;
