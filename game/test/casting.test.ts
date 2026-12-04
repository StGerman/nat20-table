// Who plays whom (M7 spec §4.2, TASKS.md AGT-35): the casting `--play` sets, and the note a Russian
// run opens with (AGT-136).
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { REPO } from "../src/engine.ts";
import { playingRu } from "../src/play/driver.ts";
import { castParty } from "../src/play/run.ts";

const MILL = path.join(REPO, "scenarios/the_silent_mill");

test("casting the human on a character makes the other three AI players, in the pack's order", () => {
  const ilsa = castParty(MILL, { play: "ilsa" });
  assert.equal(ilsa.human, "ilsa");
  assert.deepEqual(ilsa.ai, ["bren", "torva", "maren"]);
  assert.deepEqual([...ilsa.cards.keys()], ["bren", "torva", "maren"]);
  assert.equal(castParty(MILL).human, "bren", "the pack's seat is the default");
  assert.throws(() => castParty(MILL, { play: "goblin_1" }), /goblin_1 is not in the party; pick one of bren, torva, maren, ilsa/);
});

test("--play puts the human's seat on that character, in run.json and the transcript; --play with --seat ai is refused", () => {
  const out = mkdtempSync(path.join(tmpdir(), "pick-"));
  try {
    const cli = path.join(REPO, "game/src/play/scene.ts");
    const args = ["--experimental-strip-types", "--no-warnings", cli, "--dm", "scripted", "--players", "scripted", "--seed", "5", "--no-audit", "--no-upload", "--out", out];
    const run = spawnSync(process.execPath, [...args, "--play", "maren"], { encoding: "utf8" });
    assert.equal(run.status, 0, run.stderr || run.stdout);
    const [folder] = readdirSync(out);
    const record = JSON.parse(readFileSync(path.join(out, folder, "run.json"), "utf8")) as { seats: unknown; settings: { play?: { value: string; from: string } } };
    assert.deepEqual(record.seats, { human: "maren", ai: ["bren", "torva", "ilsa"] });
    assert.deepEqual(record.settings.play, { value: "maren", from: "flag" });
    const transcript = readFileSync(path.join(out, folder, "transcript.jsonl"), "utf8");
    assert.match(transcript, /"text":"the human plays maren; AI players: bren, torva, ilsa"/);
    const report = readFileSync(path.join(out, folder, "report.md"), "utf8");
    assert.match(report, /- AI players: bren, torva, ilsa, scripted; maren on a scripted seat\n/);
    const refused = spawnSync(process.execPath, [...args, "--seat", "ai", "--play", "maren"], { encoding: "utf8" });
    assert.equal(refused.status, 2);
    assert.match(refused.stderr, /--play names the human's character, and --seat ai has no human\./);
    const unknown = spawnSync(process.execPath, [...args, "--play", "goblin_1"], { encoding: "utf8" });
    assert.equal(unknown.status, 2);
    assert.match(unknown.stderr, /--play: goblin_1 is not in the party/);
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
});

test("a Russian run opens with what is played and who plays it, in a player's words (AGT-136)", () => {
  const note = playingRu({ title: "Тихая мельница", scenes: 6, ai: ["Торва", "Марен"], human: { name: "Брен", you: true }, dmModel: true, playersModel: true });
  assert.equal(note, "Играем «Тихая мельница», 6 сцен. Вы — Брен. За Рассказчика, Торву и Марен играет ChatGPT.");
  assert.equal(playingRu({ title: "Т", scenes: 1, ai: ["Торва"], dmModel: false, playersModel: false }), "Играем «Т», 1 сцена.");
});
