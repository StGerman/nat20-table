// What `pack:check` holds a text scene to (MAP-45, design `docs/design/text-scenes-design.md` §5
// item 2). A scene file's `bad_scene` checked handles, anchors and encounters before play; a text
// scene keeps only what can be read without a model: its header's shape (`text-scene.ts`), every
// id in backticks being something the pack or its world really has, and every header deed being
// read somewhere.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { deedKinds, packMap, worldSources } from "../play/deeds.ts";
import type { Adventure } from "./adventure.ts";
import { worldDir } from "./campaign.ts";
import { backticked, type TextScene } from "./text-scene.ts";

/** The Narrator's tools a scene's text may name in backticks. */
const TOOLS = ["place_creature", "start_fight", "becomes", "remember", "request_check", "offer_surrender", "end_combat", "short_rest", "load_scene", "give", "pass_time"];

const jsonFiles = (dir: string): string[] =>
  existsSync(dir)
    ? readdirSync(dir)
        .filter((f) => f.endsWith(".json"))
        .sort()
        .map((f) => path.join(dir, f))
    : [];

const readJson = (file: string): unknown => JSON.parse(readFileSync(file, "utf8"));

/** Walks a JSON value, calling `visit` on every object in it. */
function walk(value: unknown, visit: (object: Record<string, unknown>) => void): void {
  if (Array.isArray(value)) for (const item of value) walk(item, visit);
  else if (typeof value === "object" && value !== null) {
    visit(value as Record<string, unknown>);
    for (const item of Object.values(value)) walk(item, visit);
  }
}

const strings = (value: unknown): string[] => (typeof value === "string" ? [value] : Array.isArray(value) ? value.filter((v): v is string => typeof v === "string") : []);

/**
 * The deeds something reads on the pack's world: a card's or a choice's `if` and `unless`, a
 * person's `remembers`, a place picture's `when`; in the world's files and in the decks of every
 * pack on its map. A pack on no world has its own deck alone.
 */
function deedsRead(dir: string): Set<string> {
  const map = packMap(dir);
  const root = path.dirname(path.resolve(dir));
  const packs = map ? readdirSync(root).map((d) => path.join(root, d)).filter((d) => packMap(d) === map) : [dir];
  const world = map ? worldDir(dir, map) : undefined;
  const files = [
    ...packs.flatMap((p) => jsonFiles(path.join(p, "deck"))),
    ...(world ? [...jsonFiles(path.join(world, "deck")), ...jsonFiles(path.join(world, "places")), path.join(world, "npcs.json")].filter((f) => existsSync(f)) : []),
  ];
  const read = new Set<string>();
  for (const file of files) {
    walk(readJson(file), (o) => {
      for (const deed of [...strings(o.if), ...strings(o.unless), ...strings(o.when)]) read.add(deed);
      if (Array.isArray(o.remembers)) for (const line of o.remembers) for (const deed of strings((line as { deed?: unknown })?.deed)) read.add(deed);
    });
  }
  return read;
}

/** The flags and check ids the pack's scene files and text headers declare. */
function flagsAndChecks(dir: string, textScenes: ReadonlyMap<string, TextScene>): Set<string> {
  const ids = new Set<string>();
  const from = (value: unknown) =>
    walk(value, (o) => {
      if (o.kind === "flag" && typeof o.flag === "string") ids.add(o.flag);
      if (typeof o.when_flag === "string") ids.add(o.when_flag);
    });
  for (const file of jsonFiles(path.join(dir, "scenes"))) {
    const scene = readJson(file) as { checks?: Array<{ id?: unknown }> };
    from(scene);
    for (const check of scene.checks ?? []) if (typeof check.id === "string") ids.add(check.id);
  }
  for (const scene of textScenes.values()) from(scene.header.checks);
  return ids;
}

/** The anchor ids of a place record; none when the record does not read (the place rules say so). */
function placeAnchors(world: string | undefined, place: string): string[] {
  const file = world ? path.join(world, "places", `${place}.json`) : undefined;
  if (!file || !existsSync(file)) return [];
  const anchors = (readJson(file) as { anchors?: Array<{ id?: unknown }> }).anchors ?? [];
  return anchors.flatMap((a) => (typeof a.id === "string" ? [a.id] : []));
}

/** What is wrong with the pack's text scenes, beyond their headers' shape. */
export function textSceneProblems(dir: string, adventure: Adventure, textScenes: ReadonlyMap<string, TextScene>, world: string | undefined): string[] {
  if (textScenes.size === 0) return [];
  const problems: string[] = [];
  if (adventure.stat_blocks.length === 0) {
    problems.push(`${[...textScenes.keys()].join(", ")}: a text scene is stood by the Narrator, and the pack lists no stat_blocks to stand it with`);
  }
  const written = deedKinds(worldSources(dir));
  const read = deedsRead(dir);
  const shared = new Set([
    ...TOOLS,
    ...adventure.stat_blocks.map((s) => s.id),
    ...adventure.npcs.map((n) => n.id),
    ...adventure.scenes.map((s) => s.id),
    ...adventure.party.map((p) => p.handle),
    ...flagsAndChecks(dir, textScenes),
    ...written.outcomes,
    ...written.markers,
  ]);
  for (const scene of textScenes.values()) {
    const known = new Set([...shared, ...placeAnchors(world, scene.header.place)]);
    for (const id of backticked(scene.prose)) {
      if (!known.has(id)) problems.push(`scenes/${scene.id}.md names \`${id}\`, which is no creature-list entry, anchor of ${scene.header.place}, person, scene, check, flag or deed`);
    }
    // Every deed the header writes: its fight's rules, and what its typed checks remember.
    const deeds = scene.header.on_end.map((rule) => rule.remember);
    walk(scene.header.checks, (o) => {
      if (o.kind === "remember" && typeof o.deed === "string") deeds.push(o.deed);
    });
    for (const deed of new Set(deeds)) {
      if (!read.has(deed)) problems.push(`scenes/${scene.id}.md writes the deed ${deed}, which nothing reads`);
    }
  }
  return problems;
}
