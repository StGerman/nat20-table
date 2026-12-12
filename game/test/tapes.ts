// The tapes the golden screens and the resume test are made from (CON-42; nat20-app system design
// §6.1): the recorded seat wires in fixtures/, and the narrated fight of page-wires.ts.
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { TapeLine } from "../src/page/tape.ts";
import { SeatRecord } from "../src/seat-wire/seat-record.ts";
import { WIRE_HASH, WIRE_VERSION, type HostMessage } from "../src/seat-wire/schema.ts";
import { narratedFight } from "./page-wires.ts";

const FIXTURES = path.join(path.dirname(fileURLToPath(import.meta.url)), "../../crates/nat20-duel/tests/fixtures");

export interface Tape {
  name: string;
  language: "en" | "ru";
  /** The wire as `seat-wire.jsonl` holds it. */
  jsonl(): string;
}

const fixture = (file: string) => () => readFileSync(path.join(FIXTURES, file), "utf8");

export const TAPES: readonly Tape[] = [
  { name: "green", language: "ru", jsonl: fixture("green.seat-wire.jsonl") },
  { name: "yard", language: "en", jsonl: fixture("yard.seat-wire.jsonl") },
  { name: "night-wolves-ru", language: "ru", jsonl: fixture("night-wolves-ru.seat-wire.jsonl") },
  { name: "the-way-back-ru", language: "ru", jsonl: fixture("the-way-back-ru.seat-wire.jsonl") },
  { name: "narrated-fight-ru", language: "ru", jsonl: narratedFight },
  // AGT-159: the green with its picked picture, then the mill road told with no picture fitting (a title page).
  { name: "place-pictures-ru", language: "ru", jsonl: fixture("place-pictures-ru.seat-wire.jsonl") },
  // MAP-40: the party map on the green and the mill road, then the yard's end told and the company's ink fresh.
  { name: "party-map-ru", language: "ru", jsonl: fixture("party-map-ru.seat-wire.jsonl") },
];

export function tapeLines(tape: Tape): TapeLine[] {
  return tape
    .jsonl()
    .trim()
    .split("\n")
    .map((l) => JSON.parse(l) as TapeLine);
}

/** The `hello` a live host sends for this tape: the seat, and how it names each of the party who speaks or acts in it. */
export function helloOf(tape: Tape, lines: readonly TapeLine[]): Extract<HostMessage, { type: "hello" }> {
  const seat = lines.find((l) => "seat" in l && l.seat)?.["seat" as never] as string | undefined;
  const handle = seat ?? "bren";
  const handles = new Set<string>([handle]);
  for (const l of lines) {
    if (!("event" in l)) continue;
    const e = l.event as { speaker?: string; to?: string };
    for (const h of [e.speaker, e.to]) if (h && h !== "dm" && !h.includes(":")) handles.add(h);
  }
  const { named } = new SeatRecord(handle, { language: tape.language });
  return { type: "hello", wire: WIRE_VERSION, hash: WIRE_HASH, run: tape.name, language: tape.language, handle, title: "", names: Object.fromEntries([...handles].map((h) => [h, named(h)])) };
}
