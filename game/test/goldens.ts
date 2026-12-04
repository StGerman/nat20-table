// The golden screens (CON-42; nat20-app system design §6.1): each tape replayed through the page's
// reducer, `chromeOf` and the pure screen module, written at its checkpoints, so the app's Swift
// port is checked against the same screens. `npm run screens:golden` writes them;
// `npm run screens:check` writes them to a scratch folder and fails on any difference.
//
// Written to game/test/goldens/:
// - `<tape>.tape.jsonl`: the tape the app replays, its `hello` first, the page's actions in place;
// - `<tape>.screens.jsonl`: one `{step, seq, screen, storyFrom}` per checkpoint, `step` the tape line
//   (0 is `hello`). The story and the rolls grow with the run, so each line holds only what changed
//   since the line before: `screen.view.story` from row `storyFrom` on (the rows before it are the
//   previous line's), and `screen.view.rolls` only the rolls new or changed. A reader rebuilds the
//   whole screen before comparing it. Every other key is the whole value;
// - `words.json`: the table's words the reducer and the screen module read, both languages;
// - `wire.json`: `WIRE_VERSION` and `WIRE_HASH`.
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { EMPTY, type PageView } from "../src/page/reduce.ts";
import { screenOf } from "../src/page/screen.ts";
import { canonical, step, withActions, type TapeLine } from "../src/page/tape.ts";
import { WIRE_HASH, WIRE_VERSION } from "../src/seat-wire/schema.ts";
import { SEAT_WORDS, UI_WORDS } from "../src/table/words.ts";
import { PEOPLE_WORDS } from "../src/ui/people.ts";
import { helloOf, TAPES, tapeLines } from "./tapes.ts";

export const GOLDENS = path.join(path.dirname(fileURLToPath(import.meta.url)), "goldens");

/**
 * Where a screen is written: after every `ask` and `unnarrated`, after the run's end and the tape's
 * last line, and before each narration that tells a held line or a death not yet told.
 */
function checkpoint(lines: readonly TapeLine[], i: number, view: PageView): boolean {
  const line = lines[i]!;
  if ("message" in line && (line.message.type === "ask" || line.message.type === "unnarrated")) return true;
  if ("event" in line && line.event.kind === "end") return true;
  if (i === lines.length - 1) return true;
  const next = lines[i + 1]!;
  return "event" in next && next.event.kind === "narration" && (view.held.length > 0 || view.untold.length > 0);
}

/** The first story row that is not the same as the one before it, or the story's length. */
function firstChange<T>(before: readonly T[], now: readonly T[]): number {
  let i = 0;
  while (i < before.length && i < now.length && canonical(before[i]) === canonical(now[i])) i++;
  return i;
}

/** A word function as a template: `{0}`, `{1}` stand for its arguments. One whose words depend on the value is written as each value the screen gives it. */
function template(fn: (...args: never[]) => unknown): unknown {
  const marks = Array.from({ length: fn.length }, (_, i) => `{${i}}`);
  const once = (fn as (...a: string[]) => unknown)(...marks);
  const again = (fn as (...a: string[]) => unknown)(...marks.map((m) => `<${m}>`));
  if (typeof once === "string" && typeof again === "string" && again === marks.reduce((s, m) => s.split(m).join(`<${m}>`), once)) return { template: once };
  // The words depend on the number (a plural): written out for 0 to 20, as many as a screen counts.
  return { by: Object.fromEntries(Array.from({ length: 21 }, (_, n) => [n, (fn as (...a: number[]) => unknown)(...marks.map(() => n))])) };
}

function words(value: unknown): unknown {
  if (typeof value === "function") return template(value as (...args: never[]) => unknown);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, words(v)]));
  return value;
}

/** The words the reducer and the screen module read: the dock's and the lens's labels, and the seat's titles the reducer knows a sheet, an overlay or a refusal by. `tablePlays` is `page.waiting` with nobody named, which its template cannot say. */
function wordsJson(): unknown {
  const of = (language: "en" | "ru") => {
    const ui = UI_WORDS[language];
    const seat = SEAT_WORDS[language];
    return {
      ui: { page: ui.page, panel: ui.panel, yes: ui.yes, no: ui.no, tablePlays: ui.page.waiting(undefined) },
      seat: { sheet: seat.sheet, where: seat.where, log: seat.log, usage: seat.usage, options: seat.options, notAccepted: seat.notAccepted, yourTurn: seat.yourTurn },
      people: { title: PEOPLE_WORDS[language].title },
    };
  };
  return words({ en: of("en"), ru: of("ru") });
}

/** Every golden file, by name, as it should be on disk. */
export function goldens(): Map<string, string> {
  const files = new Map<string, string>();
  for (const tape of TAPES) {
    // Replayed as written, keys sorted: a client whose objects keep no key order (Swift's) reads the
    // same tape the same way, so a screen that follows an object's order (the yard's creatures, the
    // sheet's mark) is the same on both.
    const lines = withActions(tapeLines(tape)).map((l): TapeLine => JSON.parse(canonical(l)));
    const hello = helloOf(tape, lines);
    const tapeFile: TapeLine[] = [{ message: hello }, ...lines];
    files.set(`${tape.name}.tape.jsonl`, tapeFile.map((l) => canonical(l)).join("\n") + "\n");
    const screens: string[] = [];
    let view = step(EMPTY, { message: hello });
    let last: PageView = EMPTY;
    lines.forEach((line, i) => {
      view = step(view, line);
      if (!checkpoint(lines, i, view)) return;
      const screen = screenOf(view);
      const storyFrom = firstChange(last.story, view.story);
      const rolls = Object.fromEntries(Object.entries(view.rolls).filter(([id, r]) => canonical(r) !== canonical(last.rolls[id])));
      if (Object.keys(last.rolls).some((id) => !(id in view.rolls))) throw new Error(`${tape.name}: a roll left the screen at line ${i + 1}`);
      screens.push(canonical({ step: i + 1, seq: view.seq, storyFrom, screen: { ...screen, view: { ...view, story: view.story.slice(storyFrom), rolls } } }));
      last = view;
    });
    files.set(`${tape.name}.screens.jsonl`, screens.join("\n") + "\n");
  }
  files.set("words.json", JSON.stringify(JSON.parse(canonical(wordsJson())), null, 2) + "\n");
  files.set("wire.json", JSON.stringify({ hash: WIRE_HASH, version: WIRE_VERSION }, null, 2) + "\n");
  return files;
}

function write(dir: string, files: Map<string, string>): void {
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  for (const [name, text] of files) writeFileSync(path.join(dir, name), text);
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const files = goldens();
  if (process.argv[2] === "check") {
    const scratch = mkdtempSync(path.join(tmpdir(), "goldens-"));
    write(scratch, files);
    const want = readdirSync(scratch).sort();
    const have = readdirSync(GOLDENS).sort();
    const stale = [...new Set([...want, ...have])].filter((f) => !want.includes(f) || !have.includes(f) || readFileSync(path.join(scratch, f), "utf8") !== readFileSync(path.join(GOLDENS, f), "utf8"));
    rmSync(scratch, { recursive: true, force: true });
    if (stale.length > 0) {
      console.error(`golden screens are stale: ${stale.join(", ")}. Run \`npm run screens:golden\` and commit game/test/goldens/, saying in the PR why they changed.`);
      process.exit(1);
    }
    console.log(`golden screens: ${files.size} files fresh`);
  } else {
    write(GOLDENS, files);
    for (const [name, text] of files) console.log(`${name} ${(text.length / 1024).toFixed(0)} KB`);
  }
}
