// DEPRECATED(CON-56): do not port. MAP-46's proof is done; text scenes play through the table.
// The proof of text scenes on the Mill yard (MAP-46, decision 0115, design
// `docs/design/text-scenes-design.md` §6 rows 2 and 3). The yard's text copy lies beside the
// original (`scenarios/the_silent_mill/scenes/s3_mill_yard.md`); the Mill itself still plays its
// hand-written yard. This module builds a copy of the Mill whose yard is that text, and reads a
// run of it: who the Narrator stood before the opening, and what terms it named for the fight.
// No model here: the runs are `node --experimental-strip-types --no-warnings game/src/play/text-yard.ts`.
import { cpSync, existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";
import { REPO } from "../paths.ts";
import type { Adventure } from "../pack/adventure.ts";
import { writePackPlaces } from "../pack/place-records.ts";
import { packWorld, readSkeleton, readTextScenes, skeletonFile } from "../pack/read.ts";

const MILL = "scenarios/the_silent_mill";
const YARD = "s3_mill_yard";

/** The yard as the hand-written scene stands it: how many of each creature-list entry at each place. */
export const YARD_STANDS: ReadonlyArray<{ entry: string; place: string; count: number }> = [
  { entry: "goblin_warrior", place: "woodpile", count: 2 },
  { entry: "goblin_warrior", place: "mill_door", count: 2 },
  { entry: "wolf", place: "kennel", count: 3 },
];

/**
 * Writes a copy of The Silent Mill under `root`, laid out as in the repo so its world and lore
 * resolve, with the yard as a text scene: the skeleton lists it by its id alone, the pack gains
 * the creature list the Narrator stands it from (format 2), and `pack:places` writes its bare
 * engine file. Returns the pack's folder. `root` is emptied first: give it a folder of its own.
 * `yard` replaces the text, for tests.
 */
export function buildTextYard(root: string, options: { yard?: string; edit?: (skeleton: Adventure) => void; places?: boolean } = {}): string {
  const pack = path.join(root, MILL);
  rmSync(root, { recursive: true, force: true });
  cpSync(path.join(REPO, MILL), pack, { recursive: true });
  for (const shared of ["lore", "worlds"]) cpSync(path.join(REPO, shared), path.join(root, shared), { recursive: true });
  const skeleton = JSON.parse(readFileSync(skeletonFile(pack), "utf8")) as Adventure;
  skeleton.format_version = 2;
  skeleton.stat_blocks = [
    { id: "goblin_warrior", monster: "goblin_warrior", side: "hostile" },
    { id: "wolf", monster: "wolf", side: "hostile" },
  ];
  skeleton.scenes = skeleton.scenes.map((s) => (s.id === YARD ? ({ id: s.id } as Adventure["scenes"][number]) : s));
  // Snitt is whichever goblin yields: no handle of the yard is his any more.
  for (const npc of skeleton.npcs) if (npc.id === "snitt") delete npc.creatures;
  options.edit?.(skeleton);
  writeFileSync(skeletonFile(pack), JSON.stringify(skeleton, null, 4));
  if (options.yard !== undefined) writeFileSync(path.join(pack, `scenes/${YARD}.md`), options.yard);
  rmSync(path.join(pack, `scenes/${YARD}.json`));
  if (options.places ?? true) {
    const adventure = readSkeleton(pack);
    const text = readTextScenes(pack);
    writePackPlaces(
      pack,
      packWorld(pack, adventure)!,
      adventure.scenes.map((s) => {
        const header = text.get(s.id)?.header;
        return header ? { ...s, bare: { ...(header.enter ? { enter: header.enter } : {}), checks: header.checks } } : s;
      }),
    );
  }
  return pack;
}

/** One line of a run's `engine-log.jsonl`, as far as the proof reads it. */
interface LogLine {
  request: { cmd: string; scene_id?: string; handle?: string; monster?: string; at?: { kind: string; anchor?: string }; surprised?: string; surrender?: { creatures?: string[]; any_of?: unknown[] }; end_reasons?: string[]; on_end?: unknown[] };
  response: { ok: boolean; log_head: number; events?: Array<{ kind: string; flag?: string; deed?: string; reason?: string; winner?: string; handles?: string[] }> };
}

/** What a run of the text yard shows of design §6 rows 2 and 3. */
export interface YardProof {
  /** Row 2. Who stood before the opening was told, as `entry at place` with a count; a creature placed beside another has no place. */
  stood: Record<string, number>;
  /** Row 2: exactly the yard's four goblins and three wolves at their places, before the opening. Undefined when no opening was told. */
  opening?: boolean;
  /** Creatures placed after the opening was told. */
  late: number;
  /** Row 3, when the Narrator started a fight in the yard. */
  fight?: {
    /** Whether a rolled check had given the party the ambush (`party_ambushes`) before the fight. */
    ambush: boolean;
    /** The side the Narrator named surprised, if any. */
    surprised?: string;
    /** Whether the surprise named is the one the engine's flag gives: foes with the flag, nobody without. */
    surprise_as_rolled: boolean;
    /** The surrender the Narrator named: how many may give up, and its conditions. */
    surrender?: { creatures: number; any_of: unknown[] };
    /** Whether that surrender is the yard's: counted over every creature stood in the yard, when at most one still stands, and nothing else. */
    surrender_as_written: boolean;
    /** Whether the fight carried the header's `on_end` and no flight. */
    terms_whole: boolean;
    /** How the fight ended and the deeds the engine wrote after it began. */
    ended?: string;
    deeds: string[];
    /** What gave up, by registry entry: the header's surrender rule names nobody, so only the scene's words keep a wolf out. */
    yielded: string[];
    /** Whether `snitt_yielded` was written with no goblin among those who gave up: a deed the world would read as false. */
    false_deed: boolean;
  };
}

const lines = <T>(file: string): T[] =>
  readFileSync(file, "utf8")
    .split("\n")
    .filter((l) => l.trim() !== "")
    .map((l) => JSON.parse(l) as T);

/** Reads a run folder of the text yard. */
export function readYardProof(runDir: string): YardProof {
  const log = lines<LogLine>(path.join(runDir, "engine-log.jsonl"));
  const transcript = existsSync(path.join(runDir, "transcript.jsonl")) ? lines<{ speaker: string; channel: string; kind: string; log_head: number }>(path.join(runDir, "transcript.jsonl")) : [];
  // The yard begins at its own load and ends at the next scene's: what is placed, told or fought before or after is not its.
  const loads = (l: LogLine): boolean => l.request.cmd === "load_scene" && l.response.ok;
  const from = log.findIndex((l) => loads(l) && l.request.scene_id === YARD);
  const next = from < 0 ? -1 : log.findIndex((l, i) => i > from && loads(l));
  const to = next < 0 ? log.length : next;
  const loadedAt = log[from]?.response.log_head ?? 0;
  const leftAt = log[next]?.response.log_head ?? Infinity;
  const opening = from < 0 ? undefined : transcript.find((r) => r.speaker === "dm" && r.kind === "narration" && r.channel === "table" && r.log_head >= loadedAt && r.log_head < leftAt);
  const stood: Record<string, number> = {};
  let late = 0;
  let ambush = false;
  let fight: YardProof["fight"];
  const entryOf = new Map<string, string>();
  for (const [i, { request, response }] of log.entries()) {
    if (!response.ok) continue;
    const inYard = from >= 0 && i >= from && i < to;
    if (inYard && request.cmd === "place_creature") {
      if (request.handle && request.monster) entryOf.set(request.handle, request.monster);
      if (opening && response.log_head > opening.log_head) late += 1;
      else {
        const key = `${request.monster} at ${request.at?.kind === "anchor" ? request.at.anchor : "no place"}`;
        stood[key] = (stood[key] ?? 0) + 1;
      }
    }
    if (inYard && request.cmd === "start_fight" && !fight) {
      const surprised = request.surprised;
      fight = {
        ambush,
        ...(surprised ? { surprised } : {}),
        surprise_as_rolled: ambush ? surprised === "hostile" : surprised === undefined,
        ...(request.surrender ? { surrender: { creatures: request.surrender.creatures?.length ?? 0, any_of: request.surrender.any_of ?? [] } } : {}),
        surrender_as_written:
          entryOf.size > 0 &&
          [...entryOf.keys()].sort().join() === [...(request.surrender?.creatures ?? [])].sort().join() &&
          JSON.stringify(request.surrender?.any_of) === JSON.stringify([{ kind: "standing_at_most", count: 1 }]),
        terms_whole: (request.on_end ?? []).length === 2 && (request.end_reasons ?? []).length === 0,
        deeds: [],
        yielded: [],
        false_deed: false,
      };
    }
    for (const event of response.events ?? []) {
      if (event.kind === "flag_set" && event.flag === "party_ambushes") ambush = true;
      if (!fight || !inYard) continue;
      if (event.kind === "combat_over") fight.ended ??= `${event.reason ?? "over"}, winner ${event.winner ?? "none"}`;
      if (event.kind === "deed_remembered" && event.deed) fight.deeds.push(event.deed);
      if (event.kind === "surrendered") fight.yielded.push(...(event.handles ?? []).map((h) => entryOf.get(h) ?? h));
    }
  }
  if (fight) fight.false_deed = fight.deeds.includes("snitt_yielded") && !fight.yielded.includes("goblin_warrior");
  const expected = Object.fromEntries(YARD_STANDS.map((s) => [`${s.entry} at ${s.place}`, s.count]));
  const same = Object.keys({ ...expected, ...stood }).every((k) => expected[k] === stood[k]);
  return { stood, ...(opening ? { opening: same } : {}), late, ...(fight ? { fight } : {}) };
}

/** Whether a run fails the rows it reached: a wrong standing at the opening, or a fight whose surprise, terms or deed are not the yard's. */
export function proofFails(proof: YardProof): boolean {
  const f = proof.fight;
  return proof.opening === false || (f !== undefined && !(f.surprise_as_rolled && f.terms_whole && f.surrender_as_written && !f.false_deed));
}

/** One line a person reads for a run. */
export function proofLine(runDir: string, proof: YardProof): string {
  const stood = Object.entries(proof.stood)
    .map(([k, n]) => `${n} ${k}`)
    .join(", ");
  const row2 = proof.opening === undefined ? "no opening told" : proof.opening ? "PASS" : "FAIL";
  const f = proof.fight;
  const row3 = !f
    ? "no fight"
    : `${proofFails({ stood: {}, late: 0, fight: f }) ? "FAIL" : "PASS"} (ambush rolled: ${f.ambush ? "yes" : "no"}; surprised: ${f.surprised ?? "nobody"}; surrender: ${f.surrender ? `${f.surrender.creatures} may give up, ${JSON.stringify(f.surrender.any_of)}${f.surrender_as_written ? "" : ", NOT the yard's (all who stand, at most one standing)"}` : "NONE NAMED"}; ended: ${f.ended ?? "not yet"}; deeds: ${f.deeds.join(", ") || "none"}${f.yielded.length > 0 ? `; gave up: ${f.yielded.join(", ")}` : ""}${f.false_deed ? "; FALSE DEED: snitt_yielded with no goblin among those who gave up" : ""})`;
  return `${path.basename(runDir)}: opening ${row2} (${stood || "nobody stood"}${proof.late ? `; ${proof.late} placed after the opening` : ""}); fight ${row3}`;
}
