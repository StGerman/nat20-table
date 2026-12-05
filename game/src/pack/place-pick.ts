// The picture of a scene's place (AGT-159, registries design §5.1): the first of its place record's
// pictures whose time fits, whose flag the party holds and whose people all stand in the loaded
// scene; none, and the window draws a title page. The pick is a pure function of the record and
// the party's facts, so a test with no model holds it.
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import type { State, Watch } from "@nat20-table/engine-client";
import type { Adventure } from "./adventure.ts";
import { readPlaceRecords, type PlaceRecord } from "./place-records.ts";
import { packWorld } from "./read.ts";

/** One picture of a place, as the table picks it; `art` is the path the seat fetches it by. */
export interface PlacePicture {
  art: string;
  time: "day" | "night" | "any";
  when?: string;
  people: string[];
  shows: string;
  focus: { x: number; y: number };
}

/** The ground a painted plan covers, in feet in the place's frame, north up (CON-30). */
export interface PlanFrame {
  west_ft: number;
  east_ft: number;
  south_ft: number;
  north_ft: number;
}

/** One painted plan of a place; `art` is the path the seat fetches it by. */
export interface PlacePlan {
  art: string;
  time: "day" | "night";
  theme: "light" | "dark";
  frame_ft: PlanFrame;
}

/** A scene's place with its pictures in pick order, and which of the scene's creatures is which person. */
export interface ScenePictures {
  id: string;
  /** The place on the world's map it lies in (MAP-40: the party map's mark); none for a stretch of road. */
  in?: string;
  /** The world's folder name, for the page's paths. */
  world: string;
  name: string;
  look: string;
  pictures: PlacePicture[];
  plans: PlacePlan[];
  /** Creature handle → person id, from the scene file and its spawns. */
  people: Record<string, string>;
}

/** What the party's state says, for a pick. */
export interface PickFacts {
  daylight: "day" | "night";
  flags: readonly string[];
  /** The handles of the creatures in the loaded scene: the engine has dropped the dead. */
  present: readonly string[];
  /**
   * The world's people the run has there, by person id, alive: those who live in the place the
   * scene lies in (`npcs.json` `place`) and the open card's cast. A resident stands in no scene
   * file, and the table places them only once the Narrator names them, after the opening.
   */
  people?: readonly string[];
}

/**
 * Day or night from the living world's watch: dawn to evening is day, the small hours and the
 * night are night. A run with no world clock (a one-shot) plays by day.
 */
export function daylightOf(watch: Watch | undefined): "day" | "night" {
  return watch === "night" || watch === "small_hours" ? "night" : "day";
}

/**
 * The painted plans for this time of day (MAP-39, CON-30): the light one and, where drawn, the dark
 * one, with the ground they cover. None when the place has no plan for it: Who's where draws its
 * own layout. There are no night-dark plans (Stas, 2026-11-28): the app dims the light one.
 */
export function plansFor(scene: ScenePictures, daylight: "day" | "night"): { art: { light: string; dark?: string }; frame_ft: PlanFrame } | undefined {
  const light = scene.plans.find((p) => p.time === daylight && p.theme === "light");
  if (!light) return undefined;
  const dark = scene.plans.find((p) => p.time === daylight && p.theme === "dark");
  return { art: { light: light.art, ...(dark ? { dark: dark.art } : {}) }, frame_ft: light.frame_ft };
}

/**
 * The seat's place with the painted plan for this watch (MAP-39): the plan follows the clock
 * within a scene, the picture stays the one picked as it opened. The same object when nothing changed.
 */
export function planAt<P extends { plan_art?: { light: string; dark?: string }; plan_frame_ft?: PlanFrame }>(place: P, scene: ScenePictures, watch: Watch): P {
  if (scene.plans.length === 0) return place;
  const plan = plansFor(scene, daylightOf(watch));
  if (JSON.stringify(plan?.art) === JSON.stringify(place.plan_art) && JSON.stringify(plan?.frame_ft) === JSON.stringify(place.plan_frame_ft)) return place;
  const { plan_art: _art, plan_frame_ft: _frame, ...rest } = place;
  return { ...rest, ...(plan ? { plan_art: plan.art, plan_frame_ft: plan.frame_ft } : {}) } as P;
}

/**
 * The pick's facts from the DM's view of the loaded scene: a picture's `when` is held when it is a
 * session flag or a deed (an encounter's `on_end.remember`, such as `snitt_yielded`, is a deed, not
 * a flag): one the campaign's world remembers, or one this session wrote (`deeds`, from its
 * `deed_remembered` events: a site session, the one-shot Mill, has no world in `get_state`); the
 * creatures in the scene; the world's people who live in the place the scene lies in (`placeIn`)
 * and the open card's cast, alive; day or night from the clock.
 */
export function factsOf(state: Extract<State, { view: "dm" }> | undefined, deeds: Iterable<string> = [], placeIn?: string): PickFacts {
  const npcs = state?.world?.npcs ?? [];
  const alive = new Set(npcs.filter((n) => n.alive).map((n) => n.id));
  const residents = placeIn ? npcs.filter((n) => n.alive && n.place === placeIn).map((n) => n.id) : [];
  const cast = (state?.world?.card?.cast ?? []).filter((id) => alive.has(id));
  const people = [...new Set([...residents, ...cast])];
  return {
    daylight: daylightOf(state?.world?.clock.watch),
    flags: [...new Set([...(state?.flags ?? []), ...(state?.world?.deeds ?? []).map((d) => d.deed), ...deeds])],
    present: state?.creatures.map((c) => c.handle) ?? [],
    ...(people.length > 0 ? { people } : {}),
  };
}

/** The first picture that fits, or none. */
export function pickPicture(scene: ScenePictures, facts: PickFacts): PlacePicture | undefined {
  // A world person placed in the scene stands under their own id as handle; a pack's person by the scene file's `npc`.
  const here = new Set([...facts.present.map((handle) => scene.people[handle] ?? handle), ...(facts.people ?? [])]);
  return scene.pictures.find(
    (p) => (p.time === "any" || p.time === facts.daylight) && (!p.when || facts.flags.includes(p.when)) && p.people.every((who) => here.has(who)),
  );
}

/**
 * Each scene's place pictures, by scene id, in the run's language: for every scene that names a
 * place of the pack's world. None for a pack in no world.
 */
export function readScenePictures(dir: string, adventure: Adventure, language: "en" | "ru"): Map<string, ScenePictures> {
  const world = packWorld(dir, adventure);
  if (!world) return new Map();
  const { places } = readPlaceRecords(world);
  const worldName = path.basename(world);
  const out = new Map<string, ScenePictures>();
  for (const scene of adventure.scenes) {
    const place = scene.place ? places.get(scene.place) : undefined;
    if (!place) continue;
    out.set(scene.id, shownOf(place, worldName, language, peopleOf(dir, scene.id)));
  }
  return out;
}

function shownOf(place: PlaceRecord, world: string, language: "en" | "ru", people: Record<string, string>): ScenePictures {
  const ru = language === "ru";
  return {
    id: place.id,
    ...(place.in ? { in: place.in } : {}),
    world,
    name: ru ? place.name_ru : place.name,
    look: ru ? place.look_ru : place.look,
    pictures: place.pictures.map((p) => ({
      art: `places/${world}/${p.file}`,
      time: p.time,
      ...(p.when ? { when: p.when } : {}),
      people: p.people,
      shows: ru ? p.shows_ru : p.shows,
      focus: p.focus,
    })),
    plans: place.plans.map((p) => ({ art: `plans/${world}/${p.file}`, time: p.time, theme: p.theme, frame_ft: p.frame_ft })),
    people,
  };
}

interface SceneCreature {
  handle: string;
  npc?: string;
}

/** The scene file's creatures and spawned creatures that are people, handle → person id. */
function peopleOf(dir: string, sceneId: string): Record<string, string> {
  const file = path.join(dir, "scenes", `${sceneId}.json`);
  if (!existsSync(file)) return {};
  const scene = JSON.parse(readFileSync(file, "utf8")) as { creatures?: SceneCreature[]; spawns?: Array<{ creatures?: SceneCreature[] }> };
  const all = [...(scene.creatures ?? []), ...(scene.spawns ?? []).flatMap((s) => s.creatures ?? [])];
  return Object.fromEntries(all.flatMap((c) => (c.npc ? [[c.handle, c.npc]] : [])));
}
