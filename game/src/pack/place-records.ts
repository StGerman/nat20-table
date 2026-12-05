// The world's place records (MAP-39, registries design §4.2): one file per place in
// `worlds/<world>/places/<id>.json`, shared by every pack whose scenes stand there. A scene's
// skeleton entry names its `place` and the place anchors it shows (`anchors_used`); its engine file
// keeps an `anchors` list generated from the two (`npm run pack:places`), so the engine's scene
// format does not change and `pack:check` fails on a stale file (Stas, 2026-11-28).
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { z } from "zod";

const id = z.string().regex(/^[a-z0-9_]+$/, "a plain snake_case id");
const file = z.string().regex(/^[a-z0-9-]+\.jpg$/, "<name>.jpg: lower-case letters, digits and -");
const line = z
  .string()
  .min(1)
  .refine((t) => !/[\n\r\u2028\u2029]/.test(t), "one line");
const feet = z.strictObject({ x_ft: z.number(), y_ft: z.number(), z_ft: z.number() });

const PlaceAnchor = z
  .strictObject({
    _comment: z.string().optional(),
    id,
    name: line.describe("What the characters call it, as the engine sends it."),
    name_ru: line.describe("The same in a Russian run."),
    kind: z.enum(["prop", "door", "edge", "landmark"]).describe("A thing that stands (prop), a way into another place (door), a way off the plan (edge), or a named point."),
    position_ft: feet.describe("Where it is, in feet, in the place's own frame."),
    footprint_ft: z
      .array(z.tuple([z.number(), z.number()]))
      .min(3)
      .optional()
      .describe("A prop's outline on the ground, (x, y) in feet in the place's frame. Read from «Walls and cover» on."),
    solid: z.boolean().optional().describe("A prop: whether it blocks movement."),
    cover: z.enum(["half", "three_quarters", "total"]).optional().describe("A prop: the cover it gives; none when absent."),
    height_ft: z.number().positive().optional().describe("A prop: how tall it stands."),
    leads_to: id.optional().describe("A door, or an edge that is one: the place id on its far side. Never reaches the seat."),
  })
  .refine((a) => a.kind !== "prop" || (a.footprint_ft !== undefined && a.solid !== undefined && a.height_ft !== undefined), {
    message: "a prop needs footprint_ft, solid and height_ft",
  })
  .refine((a) => a.kind === "prop" || (a.footprint_ft === undefined && a.solid === undefined && a.cover === undefined && a.height_ft === undefined), {
    message: "only a prop has footprint_ft, solid, cover or height_ft",
  })
  .refine((a) => a.kind !== "door" || a.leads_to !== undefined, { message: "a door needs leads_to" })
  .refine((a) => a.leads_to === undefined || a.kind === "door" || a.kind === "edge", { message: "only a door or an edge leads to a place" });

const Picture = z.strictObject({
  file: file.describe("The picture in `pictures/`: 1200 by 1600, at most 450 KB."),
  time: z.enum(["day", "night", "any"]),
  when: id.optional().describe("A scene flag the party must hold for this picture, such as snitt_yielded."),
  people: z.array(id).describe("The person ids it draws: all must stand in the scene for it to be picked."),
  shows: line.describe("What it shows, told to the Narrator as fact. Nothing countable the scene does not say."),
  shows_ru: line,
  focus: z.strictObject({ x: z.number().min(0).max(1), y: z.number().min(0).max(1) }).describe("Where the eye goes, for a crop."),
});

const Plan = z.strictObject({
  file: file.describe("The painted plan in `plans/`. Nothing countable, no person."),
  time: z.enum(["day", "night"]),
  theme: z.enum(["light", "dark"]),
  frame_ft: z
    .strictObject({ west_ft: z.number(), east_ft: z.number(), south_ft: z.number(), north_ft: z.number() })
    .refine((f) => f.east_ft > f.west_ft && f.north_ft > f.south_ft, { message: "east past west and north past south" })
    .describe("The ground the whole picture covers, in feet in the place's frame, north up: fitted by hand to where the anchors are drawn (CON-30)."),
});

const PlaceRecord = z
  .strictObject({
    _comment: z.string().optional(),
    id,
    in: id.optional().describe("The place on the world's map.json it lies in; none for a stretch of road."),
    name: line,
    name_ru: line,
    ground: z.enum(["open", "yard", "indoors", "cellar"]).describe("Whether a sky is drawn, and which plan base."),
    look: line.describe("What you see on arrival, nothing hidden: the Narrator's brief and a title page read it."),
    look_ru: line,
    anchors: z.array(PlaceAnchor).min(1),
    pictures: z.array(Picture).default([]).describe("In pick order: the first whose time, flag and people fit."),
    plans: z.array(Plan).default([]),
  })
  .describe("One place of a world (MAP-39).");
export type PlaceRecord = z.infer<typeof PlaceRecord>;

/** One place anchor a scene shows, as its skeleton entry lists it. */
export const AnchorUsed = z
  .strictObject({
    anchor: id.describe("The place anchor's id."),
    id: id.optional().describe("The id this scene knows it by, when that differs (the wagon packs' the_well is the green's green_well)."),
    name: line.optional().describe("The scene's own name for it, such as Odda's empty stall."),
  })
  .describe("A place anchor the scene shows: a scene filters and renames, it never moves one.");
export type AnchorUsed = z.infer<typeof AnchorUsed>;

/** A start point of one scene's own, not a thing of the place. */
export const Spot = z.strictObject({
  id,
  name: line.refine((t) => !/^\p{L}$/u.test(t.trim()), "a spot is named, never lettered"),
  position_ft: feet,
});
export type Spot = z.infer<typeof Spot>;

/** An anchor as the engine's scene file holds it. */
interface EngineAnchor {
  id: string;
  name: string;
  position_ft: { x_ft: number; y_ft: number; z_ft: number };
}

/** The world's place records, by id, with each file's problems; none for a world with no `places/`. */
export function readPlaceRecords(worldDir: string): { places: Map<string, PlaceRecord>; problems: string[] } {
  const dir = path.join(worldDir, "places");
  const places = new Map<string, PlaceRecord>();
  const problems: string[] = [];
  if (!existsSync(dir)) return { places, problems };
  for (const name of readdirSync(dir).filter((f) => f.endsWith(".json")).sort()) {
    let raw: unknown;
    try {
      raw = JSON.parse(readFileSync(path.join(dir, name), "utf8"));
    } catch (error) {
      problems.push(`places/${name} is not JSON: ${(error as Error).message}`);
      continue;
    }
    const parsed = PlaceRecord.safeParse(raw);
    if (!parsed.success) {
      for (const issue of parsed.error.issues) problems.push(`places/${name} ${issue.path.join(".") || "(root)"}: ${issue.message}`);
      continue;
    }
    if (`${parsed.data.id}.json` !== name) problems.push(`places/${name}: its id is ${parsed.data.id}`);
    places.set(parsed.data.id, parsed.data);
  }
  return { places, problems };
}

/** The scene's engine anchors: the place anchors it shows, in its order, then its own spots. */
function sceneAnchors(place: PlaceRecord, used: readonly AnchorUsed[], spots: readonly Spot[]): EngineAnchor[] {
  const byId = new Map(place.anchors.map((a) => [a.id, a]));
  return [
    ...used.map((u) => {
      const a = byId.get(u.anchor);
      if (!a) throw new Error(`place ${place.id} has no anchor ${u.anchor}`);
      return { id: u.id ?? a.id, name: u.name ?? a.name, position_ft: a.position_ft };
    }),
    ...spots.map((s) => ({ id: s.id, name: s.name, position_ft: s.position_ft })),
  ];
}

/** What is wrong with one place record against the world: its map place, its files, its doors. */
function placeProblems(place: PlaceRecord, worldDir: string, mapPlaces: ReadonlySet<string>, placeIds: ReadonlySet<string>, people: ReadonlySet<string>): string[] {
  const problems: string[] = [];
  const at = `place ${place.id}`;
  if (place.in && !mapPlaces.has(place.in)) problems.push(`${at} lies in ${place.in}, which the map does not have`);
  const ids = place.anchors.map((a) => a.id);
  for (const twice of new Set(ids.filter((a, i) => ids.indexOf(a) !== i))) problems.push(`${at} names anchor ${twice} twice`);
  for (const a of place.anchors) if (a.leads_to && !placeIds.has(a.leads_to)) problems.push(`${at}: ${a.id} leads to ${a.leads_to}, which is no place`);
  for (const p of place.pictures) {
    if (!existsSync(path.join(worldDir, "places", "pictures", p.file))) problems.push(`${at}: picture pictures/${p.file} is missing`);
    for (const who of p.people) if (!people.has(who)) problems.push(`${at}: picture ${p.file} draws ${who}, whom the people file doesn't record`);
  }
  for (const p of place.plans) if (!existsSync(path.join(worldDir, "places", "plans", p.file))) problems.push(`${at}: plan plans/${p.file} is missing`);
  return problems;
}

/**
 * A scene file as JSON in the repo's layout (Python's `json.dumps(indent=4)`, the files' writer):
 * 4 spaces, and every whole number of feet written with `.0`.
 */
function sceneJson(scene: unknown): string {
  return JSON.stringify(scene, null, 4).replace(/("[a-z_]*_ft": )(-?\d+)(?=,?\n)/g, "$1$2.0") + "\n";
}

/** Writes `anchors` of one scene file from its place; true when the file changed. */
function writeSceneAnchors(sceneFile: string, anchors: EngineAnchor[]): boolean {
  const before = readFileSync(sceneFile, "utf8");
  const scene = JSON.parse(before) as { anchors?: EngineAnchor[] };
  scene.anchors = anchors;
  const after = sceneJson(scene);
  if (after === before) return false;
  writeFileSync(sceneFile, after);
  return true;
}

/** What a text scene's header gives its engine file (MAP-45): the way in and its typed checks. */
export interface BareScene {
  enter?: string;
  checks: unknown[];
}

/** A skeleton scene's place links, as `adventure.ts` reads them. */
interface ScenePlace {
  id: string;
  place?: string;
  anchors_used: AnchorUsed[];
  spots: Spot[];
  /** A text scene: its whole engine file is generated from the place and the header. */
  bare?: BareScene;
}

/**
 * A text scene's engine file (MAP-45, design §3.3 step 1): every anchor of its place, the way in
 * as the one `party_start` (the engine stands the rest of the party around it), and the header's
 * typed checks. Nobody stands in it: the Narrator places who the text says is there.
 */
function bareScene(sceneId: string, place: PlaceRecord, bare: BareScene): { scene: Record<string, unknown> } | { problem: string } {
  const enter = bare.enter ?? place.anchors.find((a) => a.kind === "door" || a.kind === "edge")?.id;
  if (!enter) return { problem: `scene ${sceneId}: place ${place.id} has no door or edge to come in by; name one with enter` };
  if (!place.anchors.some((a) => a.id === enter)) return { problem: `scene ${sceneId} enters by ${enter}, which place ${place.id} doesn't have` };
  return {
    scene: {
      id: sceneId,
      description: `Generated by npm run pack:places from place ${place.id} and the header of scenes/${sceneId}.md. Do not edit by hand.`,
      anchors: place.anchors.map((a) => ({ id: a.id, name: a.name, position_ft: a.position_ft })),
      party_start: [enter],
      ...(bare.checks.length > 0 ? { checks: bare.checks } : {}),
    },
  };
}

/** The map's place ids, or none when the world has no readable map. */
function mapPlaceIds(worldDir: string): Set<string> {
  const file = path.join(worldDir, "map.json");
  if (!existsSync(file)) return new Set();
  const places = (JSON.parse(readFileSync(file, "utf8")) as { places?: Array<{ id: string }> }).places ?? [];
  return new Set(places.map((p) => p.id));
}

/**
 * The place rules of one pack (MAP-39, design §8.2): every scene of a pack that plays in a world
 * names a place; each place record is valid against the map, the people and its files; a scene
 * uses only its place's anchors and spots of its own, never lettered and never within 5 ft of a
 * prop; and each scene file's `anchors` are the ones its place gives (`fresh`, else stale).
 */
export function packPlaceProblems(dir: string, worldDir: string | undefined, scenes: readonly ScenePlace[], people: ReadonlySet<string>): string[] {
  const problems: string[] = [];
  if (!worldDir) {
    for (const s of scenes) if (s.place) problems.push(`scene ${s.id} names place ${s.place}, and the pack plays in no world`);
    return problems;
  }
  const { places, problems: read } = readPlaceRecords(worldDir);
  problems.push(...read);
  const mapPlaces = mapPlaceIds(worldDir);
  const placeIds = new Set(places.keys());
  for (const place of places.values()) problems.push(...placeProblems(place, worldDir, mapPlaces, placeIds, people));
  for (const s of scenes) {
    if (!s.place) {
      problems.push(`scene ${s.id} names no place, and the pack plays in a world`);
      continue;
    }
    const place = places.get(s.place);
    if (!place) {
      problems.push(`scene ${s.id} names place ${s.place}, which worlds/${path.basename(worldDir)}/places/ doesn't hold`);
      continue;
    }
    const file = path.join(dir, "scenes", `${s.id}.json`);
    if (s.bare) {
      const made = bareScene(s.id, place, s.bare);
      if ("problem" in made) problems.push(made.problem);
      else if (!existsSync(file) || readFileSync(file, "utf8") !== sceneJson(made.scene)) {
        problems.push(`scenes/${s.id}.json is not the scene place ${place.id} and the header of scenes/${s.id}.md give: run npm run pack:places`);
      }
      continue;
    }
    const known = new Set(place.anchors.map((a) => a.id));
    const missing = s.anchors_used.filter((u) => !known.has(u.anchor));
    for (const u of missing) problems.push(`scene ${s.id} uses anchor ${u.anchor}, which place ${place.id} doesn't have`);
    if (missing.length > 0) continue;
    const props = place.anchors.filter((a) => a.kind === "prop");
    for (const spot of s.spots) {
      const near = props.find((p) => clearance(spot.position_ft, p) < 5);
      if (near) problems.push(`scene ${s.id}: spot ${spot.id} starts within 5 ft of ${near.id}`);
    }
    const anchors = sceneAnchors(place, s.anchors_used, s.spots);
    const ids = anchors.map((a) => a.id);
    for (const twice of new Set(ids.filter((a, i) => ids.indexOf(a) !== i))) problems.push(`scene ${s.id} shows anchor ${twice} twice`);
    if (!existsSync(file)) continue;
    const have = (JSON.parse(readFileSync(file, "utf8")) as { anchors?: EngineAnchor[] }).anchors ?? [];
    if (JSON.stringify(have) !== JSON.stringify(anchors)) problems.push(`scenes/${s.id}.json: its anchors are not the ones place ${place.id} gives: run npm run pack:places`);
  }
  return problems;
}

/** How far a point stands from a prop, in feet: 0 inside its footprint, else to its nearest edge. */
function clearance(at: { x_ft: number; y_ft: number }, prop: PlaceRecord["anchors"][number]): number {
  const poly = prop.footprint_ft ?? [[prop.position_ft.x_ft, prop.position_ft.y_ft]];
  const { x_ft: x, y_ft: y } = at;
  let inside = false;
  let best = Infinity;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [xi, yi] = poly[i]!;
    const [xj, yj] = poly[j]!;
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) inside = !inside;
    const dx = xj - xi;
    const dy = yj - yi;
    const t = dx === 0 && dy === 0 ? 0 : Math.max(0, Math.min(1, ((x - xi) * dx + (y - yi) * dy) / (dx * dx + dy * dy)));
    best = Math.min(best, Math.hypot(x - (xi + t * dx), y - (yi + t * dy)));
  }
  return inside && poly.length >= 3 ? 0 : best;
}

/** Writes every scene file's anchors from its place; the files changed. Throws on a bad record or an unknown place, writing nothing. */
export function writePackPlaces(dir: string, worldDir: string, scenes: readonly ScenePlace[]): string[] {
  const { places, problems } = readPlaceRecords(worldDir);
  const unknown = scenes.filter((s) => s.place && !places.has(s.place)).map((s) => `scene ${s.id} names place ${s.place}, which no valid record holds`);
  if (problems.length + unknown.length > 0) throw new Error([...problems, ...unknown].join("\n"));
  const changed: string[] = [];
  for (const s of scenes) {
    const place = s.place ? places.get(s.place) : undefined;
    if (!place) continue;
    const file = path.join(dir, "scenes", `${s.id}.json`);
    if (s.bare) {
      const made = bareScene(s.id, place, s.bare);
      if ("problem" in made) throw new Error(made.problem);
      const after = sceneJson(made.scene);
      if (existsSync(file) && readFileSync(file, "utf8") === after) continue;
      writeFileSync(file, after);
      changed.push(file);
      continue;
    }
    if (writeSceneAnchors(file, sceneAnchors(place, s.anchors_used, s.spots))) changed.push(file);
  }
  return changed;
}
