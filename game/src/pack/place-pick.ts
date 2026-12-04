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

/** A scene's place with its pictures in pick order, and which of the scene's creatures is which person. */
export interface ScenePictures {
  id: string;
  /** The world's folder name, for the page's paths. */
  world: string;
  name: string;
  look: string;
  pictures: PlacePicture[];
  /** Creature handle → person id, from the scene file and its spawns. */
  people: Record<string, string>;
}

/** What the party's state says, for a pick. */
export interface PickFacts {
  daylight: "day" | "night";
  flags: readonly string[];
  /** The handles of the creatures in the loaded scene: the engine has dropped the dead. */
  present: readonly string[];
}

/**
 * Day or night from the living world's watch: dawn to evening is day, the small hours and the
 * night are night. A run with no world clock (a one-shot) plays by day.
 */
export function daylightOf(watch: Watch | undefined): "day" | "night" {
  return watch === "night" || watch === "small_hours" ? "night" : "day";
}

/**
 * The pick's facts from the DM's view of the loaded scene: a picture's `when` is held when it is a
 * session flag or a deed (an encounter's `on_end.remember`, such as `snitt_yielded`, is a deed, not
 * a flag): one the campaign's world remembers, or one this session wrote (`deeds`, from its
 * `deed_remembered` events: a site session, the one-shot Mill, has no world in `get_state`); the
 * creatures in the scene; day or night from the clock.
 */
export function factsOf(state: Extract<State, { view: "dm" }> | undefined, deeds: Iterable<string> = []): PickFacts {
  return {
    daylight: daylightOf(state?.world?.clock.watch),
    flags: [...new Set([...(state?.flags ?? []), ...(state?.world?.deeds ?? []).map((d) => d.deed), ...deeds])],
    present: state?.creatures.map((c) => c.handle) ?? [],
  };
}

/** The first picture that fits, or none. */
export function pickPicture(scene: ScenePictures, facts: PickFacts): PlacePicture | undefined {
  const here = new Set(facts.present.flatMap((handle) => (scene.people[handle] ? [scene.people[handle]] : [])));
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
