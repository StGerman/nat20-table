// A scenario pack as the DM agent reads it (M6 spec §3.2, §4, D3): the skeleton and every prose
// file, in one text for its system prompt. Nothing here reaches a player: the pack is DM-only.
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import { Adventure } from "./adventure.ts";
import { worldDir, worldNames } from "./campaign.ts";
import { expandTextScenes, type TextScene } from "./text-scene.ts";

export interface PackText {
  dir: string;
  adventure: Adventure;
  /** The whole pack in play order: skeleton, adventure prose, lore, scenes, NPCs. */
  text: string;
  /** The pack's scenes that are text (MAP-45), by id: header and prose. Empty for a pack with none. */
  textScenes: Map<string, TextScene>;
  /** The world's place NPCs' and places' Russian names, `id: name`, for the DM's name line (AGT-38, AGT-85): none outside a campaign. */
  placeNames?: string[];
}

/**
 * The pack's skeleton file: `campaign.json` in a living-world pack (MAP-7, the adventure.json
 * format with the engine's `world` block and `day_limit`, one file and not a second), else
 * `adventure.json`.
 */
export function skeletonFile(dir: string): string {
  const campaign = path.join(dir, "campaign.json");
  return existsSync(campaign) ? campaign : path.join(dir, "adventure.json");
}

/** One person of a world's people file, as a pack's NPC entry reads it (MAP-38). */
export interface PersonRecord {
  id: string;
  name: string;
  name_ru?: string;
  names?: string[];
  look?: string;
  look_ru?: string;
  portrait?: string;
}

/** The world a pack plays in: its campaign's map, else its site's (ENG-44); none for a pack with neither. */
export function packWorld(dir: string, adventure: Adventure): string | undefined {
  const map = (adventure.world as { map?: unknown } | undefined)?.map;
  const name = typeof map === "string" ? map : adventure.site?.map;
  return name ? worldDir(dir, name) : undefined;
}

/** The people file of the pack's world, by id; empty when there is none. */
export function worldPeople(dir: string, adventure: Adventure): Map<string, PersonRecord> {
  const world = packWorld(dir, adventure);
  const file = world ? path.join(world, "npcs.json") : undefined;
  if (!file || !existsSync(file)) return new Map();
  const people = (JSON.parse(readFileSync(file, "utf8")) as { npcs?: unknown }).npcs ?? [];
  if (!Array.isArray(people) || people.some((p) => typeof p?.id !== "string" || typeof p?.name !== "string")) {
    throw new Error(`${file}: npcs is not a list of records with an id and a name`);
  }
  return new Map((people as PersonRecord[]).map((p) => [p.id, p]));
}

/**
 * The skeleton with each NPC that names a `person` (MAP-38) given that record's name, Russian name
 * and name forms; the entry's own `names` (its title forms) follow the record's. An unknown person
 * is left as it is, for `pack:check` to report.
 */
export function withPeople(dir: string, adventure: Adventure): Adventure {
  if (!adventure.npcs.some((n) => n.person)) return adventure;
  const people = worldPeople(dir, adventure);
  const npcs = adventure.npcs.map((npc) => {
    const record = npc.person ? people.get(npc.person) : undefined;
    if (!record) return npc;
    const names = [...new Set([...(record.names ?? []), ...(npc.names ?? [])])];
    return { ...npc, name: record.name, ...(record.name_ru ? { name_ru: record.name_ru } : {}), ...(names.length > 0 ? { names } : {}) };
  });
  return { ...adventure, npcs };
}

/**
 * The skeleton as the game reads it: each id-only scene entry filled in from its text file
 * (MAP-45), parsed, and its people filled in from the world's records (MAP-38). Throws on a text
 * scene that does not read; `pack:check` lists each fault.
 */
function parseSkeleton(dir: string, raw: unknown): { adventure: Adventure; textScenes: Map<string, TextScene> } {
  const expanded = expandTextScenes(dir, raw);
  if (expanded.problems.length > 0) throw new Error(expanded.problems.join("\n"));
  return { adventure: withPeople(dir, Adventure.parse(expanded.raw)), textScenes: expanded.scenes };
}

/** The pack's skeleton, parsed, its text scenes and its people filled in. */
export function readSkeleton(dir: string): Adventure {
  return parseSkeleton(dir, JSON.parse(readFileSync(skeletonFile(dir), "utf8"))).adventure;
}

/** The pack's scenes that are text (MAP-45), by id. */
export function readTextScenes(dir: string): Map<string, TextScene> {
  if (!existsSync(skeletonFile(dir))) return new Map();
  return expandTextScenes(dir, JSON.parse(readFileSync(skeletonFile(dir), "utf8"))).scenes;
}

export function readPack(dir: string): PackText {
  const skeleton = skeletonFile(dir);
  const raw = readFileSync(skeleton, "utf8");
  const { adventure, textScenes } = parseSkeleton(dir, JSON.parse(raw));
  const file = (name: string) => readFileSync(path.resolve(dir, name), "utf8").trim();
  const text = [
    `# ${adventure.title}`,
    "",
    `## The skeleton (${path.basename(skeleton)})`,
    "",
    "Scene order, exits, NPCs, which scene check fits which intent, and the prose each part points to.",
    "",
    "```json",
    raw.trim(),
    "```",
    "",
    "## The adventure",
    "",
    ...adventure.prose.map(file),
    ...(adventure.lore.length > 0 ? ["", "## Lore", "", ...adventure.lore.map(file)] : []),
    "",
    "## Scenes",
    ...adventure.scenes.flatMap((scene, i) => ["", `### Scene ${i + 1}: ${scene.title} (${scene.id})`, "", file(scene.prose)]),
    "",
    "## NPCs",
    ...adventure.npcs.flatMap((npc) => ["", `### ${npc.name ?? npc.id} (${npc.id})`, "", file(npc.prose)]),
  ].join("\n");
  const placeNames = worldNames(dir);
  return { dir, adventure, text, textScenes, ...(placeNames.length > 0 ? { placeNames } : {}) };
}
