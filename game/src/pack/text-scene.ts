// A scene that is text (MAP-45, decision 0115, design `docs/design/text-scenes-design.md` §3):
// one file `scenes/<id>.md`, a short header and then the prose the Narrator reads. The header holds
// only what the engine or another scene reads later; who stands where and how a fight starts are
// sentences, and the Narrator stands the scene from them. The skeleton lists such a scene by its id
// alone; this module fills the rest of its entry in from the header, so the game reads one shape.
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import { parse as parseYaml } from "yaml";
import { z } from "zod";
import type { EndRule } from "@nat20-table/engine-client";

const id = z.string().regex(/^[a-z0-9_]+$/, "a plain snake_case id");

const OnEnd = z
  .strictObject({
    when: z.enum(["surrender", "won"]).describe("`surrender`: the fight ended in surrender; `won`: any other party win."),
    remember: id.describe("The deed the engine writes."),
  })
  .describe("One rule of the scene's fight: the first that holds writes its deed and no other does.");

export const TextSceneHeader = z
  .strictObject({
    place: id.describe("The scene's place: a record in `worlds/<world>/places/<id>.json`. Its anchors are the scene's."),
    title: z.string().min(1),
    title_ru: z.string().min(1).optional().describe("The title a Russian run's seat shows."),
    beat: z.enum(["social", "exploration", "fight", "narrative"]).default("narrative"),
    target_minutes: z.number().int().positive().optional().describe("The scene's share of the run, for the run report."),
    rest: z.literal("short").optional().describe("The Narrator offers a Short Rest here."),
    enter: id.optional().describe("The place anchor the party comes in by; without it, the place's first door or edge."),
    here: z.array(id).default([]).describe("People who stand in the scene at its opening: the Narrator places each as that person before the opening is told."),
    later: z.array(id).default([]).describe("People who may come, or whom a creature may come to be: nothing is placed for them."),
    on_end: z.array(OnEnd).default([]).describe("What the world remembers when the scene's fight ends. The table sends it with every fight the Narrator starts here; the engine writes the deed."),
    checks: z
      .array(z.looseObject({ id }))
      .default([])
      .describe("Checks a deed or coin hangs on, in the engine's scene-file type: copied into the generated scene file."),
    draw: z.record(z.string(), z.unknown()).optional().describe("A drawn scene's draw (zone, moment, if, unless), in the card's own type. Read from MAP-41 on."),
    decision: z.record(z.string(), z.unknown()).optional().describe("A drawn scene's choices and their effects, in the card's own type. Read from MAP-41 on."),
  })
  .refine((h) => new Set(h.on_end.map((r) => r.remember)).size === h.on_end.length, { message: "on_end names a deed twice", path: ["on_end"] })
  .refine((h) => new Set([...h.here, ...h.later]).size === h.here.length + h.later.length, { message: "a person is listed twice in here and later", path: ["here"] })
  .describe("The header of a text scene.");

export type TextSceneHeader = z.infer<typeof TextSceneHeader>;

/** A text scene as read: its header, and the whole file's prose after it. */
export interface TextScene {
  id: string;
  header: TextSceneHeader;
  prose: string;
}

/** The scene's file, relative to the pack folder. */
export function textSceneFile(sceneId: string): string {
  return `scenes/${sceneId}.md`;
}

/** A text scene's header and prose, or what is wrong with the file. */
export function parseTextScene(sceneId: string, text: string): TextScene | { problems: string[] } {
  const at = textSceneFile(sceneId);
  const m = /^---\r?\n([\s\S]*?)\r?\n---\r?\n?([\s\S]*)$/.exec(text);
  if (!m) return { problems: [`${at} has no header: it starts with --- and the header ends with ---`] };
  let raw: unknown;
  try {
    raw = parseYaml(m[1]!);
  } catch (error) {
    return { problems: [`${at}: its header is not YAML: ${(error as Error).message.split("\n")[0]}`] };
  }
  const parsed = TextSceneHeader.safeParse(raw ?? {});
  if (!parsed.success) return { problems: parsed.error.issues.map((issue) => `${at} ${issue.path.join(".") || "(header)"}: ${issue.message}`) };
  return { id: sceneId, header: parsed.data, prose: m[2]!.trim() };
}

/** A skeleton scene entry that is only an id: the scene is `scenes/<id>.md`. */
function bareEntry(entry: unknown): string | undefined {
  if (typeof entry !== "object" || entry === null || Array.isArray(entry)) return undefined;
  const keys = Object.keys(entry).filter((k) => k !== "_comment");
  const sceneId = (entry as { id?: unknown }).id;
  return keys.length === 1 && typeof sceneId === "string" && /^[A-Za-z0-9_-]+$/.test(sceneId) ? sceneId : undefined;
}

/** The skeleton entry a text scene stands for: what the rest of the game reads of a scene. */
function entryOf(scene: TextScene): Record<string, unknown> {
  const h = scene.header;
  return {
    id: scene.id,
    title: h.title,
    ...(h.title_ru ? { title_ru: h.title_ru } : {}),
    beat: h.beat,
    ...(h.target_minutes ? { target_minutes: h.target_minutes } : {}),
    prose: textSceneFile(scene.id),
    npcs: [...h.here, ...h.later],
    place: h.place,
    ...(h.rest ? { rest: h.rest } : {}),
    // The ways out are sentences in the text, with the next scene's id in backticks.
    exits: [],
  };
}

/** A skeleton with each id-only scene entry filled in from its text file, and the text scenes read. */
export interface Expanded {
  raw: unknown;
  scenes: Map<string, TextScene>;
  problems: string[];
}

/**
 * Fills in the skeleton's id-only scene entries from `scenes/<id>.md`. An entry whose file is
 * missing or does not read stays as it is, with the reason among `problems`.
 */
export function expandTextScenes(dir: string, raw: unknown): Expanded {
  const scenes = new Map<string, TextScene>();
  const problems: string[] = [];
  const list = (raw as { scenes?: unknown } | null)?.scenes;
  if (!Array.isArray(list)) return { raw, scenes, problems };
  const filled = list.map((entry) => {
    const sceneId = bareEntry(entry);
    if (sceneId === undefined) return entry;
    const file = path.join(dir, textSceneFile(sceneId));
    if (!existsSync(file)) {
      problems.push(`scene ${sceneId} is listed by its id alone and has no ${textSceneFile(sceneId)}`);
      return entry;
    }
    const read = parseTextScene(sceneId, readFileSync(file, "utf8"));
    if ("problems" in read) {
      problems.push(...read.problems);
      return entry;
    }
    scenes.set(sceneId, read);
    return entryOf(read);
  });
  return { raw: { ...(raw as object), scenes: filled }, scenes, problems };
}

/** The header's `on_end` as the engine's rules: a surrender rule names nobody, so any surrender counts. */
export function endRules(header: TextSceneHeader): EndRule[] {
  return header.on_end.map((rule) => ({ when: rule.when === "surrender" ? { kind: "surrender" } : { kind: "won" }, remember: rule.remember }));
}

/**
 * The ids in backticks in a scene's prose, in the skeleton's own id syntax (letters, digits, `_`
 * and `-`): what `pack:check` holds to the pack's own lists.
 */
export function backticked(prose: string): string[] {
  return [...new Set([...prose.matchAll(/`([A-Za-z0-9_-]+)`/g)].map((m) => m[1]!))];
}

/** What the table reads of each text scene's header, with each person's name in the run's language. */
export function textSceneTerms(
  pack: { textScenes: ReadonlyMap<string, TextScene>; adventure: { npcs: ReadonlyArray<{ id: string; name?: string; name_ru?: string }> } },
  language: "en" | "ru",
): Map<string, { here: string[]; later: string[]; onEnd: EndRule[]; names: Record<string, string> }> {
  const called = new Map(pack.adventure.npcs.map((n) => [n.id, (language === "ru" ? n.name_ru : undefined) ?? n.name ?? n.id]));
  return new Map(
    [...pack.textScenes].map(([sceneId, scene]) => {
      const people = [...scene.header.here, ...scene.header.later];
      return [sceneId, { here: scene.header.here, later: scene.header.later, onEnd: endRules(scene.header), names: Object.fromEntries(people.map((p) => [p, called.get(p) ?? p])) }];
    }),
  );
}
