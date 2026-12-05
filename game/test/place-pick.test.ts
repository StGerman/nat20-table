// AGT-159: the table picks a place's picture by time, the party's flags and who stands there
// (registries design §5.1), from the world's real place records. No model.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import type { State } from "@nat20-table/engine-client";
import { daylightOf, factsOf, pickPicture, planAt, plansFor, readScenePictures, type ScenePictures } from "../src/pack/place-pick.ts";
import { readSkeleton } from "../src/pack/read.ts";
import { REPO } from "../src/paths.ts";

const mill = path.join(REPO, "scenarios/the_silent_mill");
const scenes = readScenePictures(mill, readSkeleton(mill), "en");
const ru = readScenePictures(mill, readSkeleton(mill), "ru");
const day = { daylight: "day" as const, flags: [] as string[], present: [] as string[] };

test("every scene of the Mill gets its place record, in the run's language", () => {
  assert.deepEqual([...scenes.keys()], ["s1_village_green", "s2_mill_road", "s3_mill_yard", "s4_captured_goblin", "s5_mill_cellar", "s6_wrap_up"]);
  assert.equal(scenes.get("s3_mill_yard")?.id, "mill_yard");
  assert.match(ru.get("s3_mill_yard")!.look, /\p{Script=Cyrillic}/u);
  assert.match(ru.get("s3_mill_yard")!.pictures[0]!.shows, /\p{Script=Cyrillic}/u);
});

test("the mill yard: the lookouts' picture only when the party comes on them unseen", () => {
  const yard = scenes.get("s3_mill_yard")!;
  assert.equal(pickPicture(yard, day)?.art, "places/wend/mill-yard.jpg");
  assert.equal(pickPicture(yard, { ...day, flags: ["party_ambushes"] })?.art, "places/wend/mill-road-lookouts.jpg");
  assert.equal(pickPicture(yard, { ...day, daylight: "night" }), undefined, "a day picture never at night: a title page");
});

test("the Snitt storeroom both ways", () => {
  const storeroom = scenes.get("s4_captured_goblin")!;
  assert.equal(pickPicture(storeroom, { ...day, flags: ["snitt_yielded"] })?.art, "places/wend/storeroom-snitt.jpg");
  assert.equal(pickPicture(storeroom, day)?.art, "places/wend/storeroom.jpg");
});

test("a picture draws only people who stand in the scene: the dead are dropped", () => {
  const green = scenes.get("s1_village_green")!;
  assert.equal(pickPicture(green, { ...day, present: ["osric_hale", "bertil_pell"] })?.art, "places/wend/green.jpg");
  assert.equal(pickPicture(green, { ...day, present: ["bertil_pell"] })?.art, "places/wend/wendford-day.jpg", "the reeve is dead: the empty green, never him standing");
  assert.equal(pickPicture(green, { ...day, present: ["osric_hale"] })?.art, "places/wend/wendford-osric.jpg", "the miller absent: the reeve alone");
  assert.equal(pickPicture(green, { ...day, daylight: "night", present: ["osric_hale", "bertil_pell"] })?.art, "places/wend/wendford-night.jpg");
  const cellar = scenes.get("s5_mill_cellar")!;
  assert.equal(pickPicture(cellar, { ...day, present: ["boss"] })?.art, "places/wend/cellar.jpg", "the boss is Gritch, by the scene's npc");
  assert.equal(pickPicture(cellar, { ...day, present: ["goblin_5"] }), undefined);
});

test("the green after: Wenna saved and both standing, else the plain green or the empty one", () => {
  const after = scenes.get("s6_wrap_up")!;
  const pick = (flags: string[], present: string[]) => pickPicture(after, { ...day, flags, present })?.art;
  assert.equal(pick(["wenna_saved"], ["osric_hale", "bertil_pell", "wenna_thorne"]), "places/wend/green-after.jpg");
  assert.equal(pick([], ["osric_hale", "bertil_pell", "wenna_thorne"]), "places/wend/green.jpg", "never the saved Wenna without the deed");
  assert.equal(pick(["wenna_saved"], ["osric_hale", "bertil_pell"]), "places/wend/green.jpg", "Wenna dead: the plain green");
  assert.equal(pick(["wenna_saved"], ["bertil_pell", "wenna_thorne"]), "places/wend/green-after.jpg", "the reeve dead: the green after draws only Bertil and Wenna");
  assert.equal(pick([], ["wenna_thorne"]), "places/wend/wendford-day.jpg", "the miller dead: the empty green, never him standing");
});

test("a deed the world remembers counts as held: the Snitt storeroom after his surrender, the green after Wenna is saved", () => {
  // An encounter's on_end.remember writes a deed, which the DM view keeps in world.deeds, not in flags.
  const dm = (flags: string[], deeds: string[], creatures: string[]) =>
    ({ view: "dm", flags, creatures: creatures.map((handle) => ({ handle })), world: { clock: { watch: "morning" }, deeds: deeds.map((deed) => ({ deed, by: [], contract: 1, day: 1 })) } }) as unknown as Extract<State, { view: "dm" }>;
  assert.deepEqual(factsOf(dm(["party_ambushes"], ["snitt_yielded"], ["snitt"])), { daylight: "day", flags: ["party_ambushes", "snitt_yielded"], present: ["snitt"] });
  assert.equal(pickPicture(scenes.get("s4_captured_goblin")!, factsOf(dm([], ["snitt_yielded"], [])))?.art, "places/wend/storeroom-snitt.jpg");
  assert.equal(pickPicture(scenes.get("s6_wrap_up")!, factsOf(dm([], ["wenna_saved"], ["osric_hale", "bertil_pell", "wenna_thorne"])))?.art, "places/wend/green-after.jpg");
  assert.deepEqual(factsOf(undefined), { daylight: "day", flags: [], present: [] });
  // A site session (the one-shot Mill) has no world in get_state: the deeds it wrote come from its events.
  const site = { view: "dm", flags: [], creatures: [], world: null } as unknown as Extract<State, { view: "dm" }>;
  assert.equal(pickPicture(scenes.get("s4_captured_goblin")!, factsOf(site, ["snitt_yielded"]))?.art, "places/wend/storeroom-snitt.jpg");
});

test("the painted plan for the time of day, light and dark, with the ground it covers; none where none is painted (MAP-39)", () => {
  const yard = scenes.get("s3_mill_yard")!;
  const day = plansFor(yard, "day")!;
  assert.deepEqual(day.art, { light: "plans/wend/mill-yard-day-light.jpg", dark: "plans/wend/mill-yard-day-dark.jpg" });
  // The mill door (0, 45) and the gate (0, 0) lie inside the ground the plan covers.
  assert.ok(day.frame_ft.west_ft < 0 && day.frame_ft.east_ft > 35 && day.frame_ft.south_ft < 0 && day.frame_ft.north_ft > 45);
  assert.deepEqual(plansFor(yard, "night")!.art, { light: "plans/wend/mill-yard-night-light.jpg" }, "no night-dark plan: the app dims the light one");
  assert.equal(plansFor(scenes.get("s5_mill_cellar")!, "day"), undefined);
});

test("the plan follows the clock within a scene: evening to night swaps the day plan for the night one, the picture stays (MAP-39)", () => {
  const yard = scenes.get("s3_mill_yard")!;
  const opened = { name: "The mill yard", plate: "wend/mill-yard.jpg", plan: "wend/mill_yard", picture: { art: "places/wend/mill-yard.jpg", focus: { x: 0.5, y: 0.5 }, shows: "x" }, plan_art: plansFor(yard, "day")!.art, plan_frame_ft: plansFor(yard, "day")!.frame_ft };
  assert.equal(planAt(opened, yard, "evening"), opened, "the same watch's half: nothing changes");
  const night = planAt(opened, yard, "night");
  assert.deepEqual(night.plan_art, { light: "plans/wend/mill-yard-night-light.jpg" });
  assert.equal(night.picture, opened.picture);
  const bare: { name: string; plan_art?: { light: string } } = { name: "Cellar" };
  const cellar = planAt(bare, scenes.get("s5_mill_cellar")!, "night");
  assert.ok(!("plan_art" in cellar), "no plan painted, none sent");
});

test("every anchor of a painted place lies inside its plan's frame (MAP-39)", () => {
  for (const [id, scene] of scenes) {
    const plan = plansFor(scene, "day");
    if (!plan) continue;
    const record = JSON.parse(readFileSync(path.join(REPO, "worlds/wend/places", `${scene.id}.json`), "utf8")) as { anchors: Array<{ id: string; kind: string; position_ft: { x_ft: number; y_ft: number } }> };
    for (const a of record.anchors.filter((a) => a.kind !== "edge")) {
      const { x_ft: x, y_ft: y } = a.position_ft;
      const f = plan.frame_ft;
      assert.ok(x > f.west_ft && x < f.east_ft && y > f.south_ft && y < f.north_ft, `${id}: ${a.id} at (${x}, ${y}) is off the plan`);
    }
  }
});

test("day and night from the watch; a run with no clock plays by day", () => {
  assert.equal(daylightOf(undefined), "day");
  assert.equal(daylightOf("dawn"), "day");
  assert.equal(daylightOf("evening"), "day");
  assert.equal(daylightOf("night"), "night");
  assert.equal(daylightOf("small_hours"), "night");
});

test("a world person who lives in the place counts as there from the opening, and the open card's cast too; the dead never", () => {
  // Residents stand in no scene file: the table places them only once the Narrator names them, after the picture is picked.
  const quay: ScenePictures = {
    id: "wendmouth_quay",
    in: "wendmouth",
    world: "wend",
    name: "Saltmouth",
    look: "",
    pictures: [
      { art: "places/wend/quay-brannock.jpg", time: "day", people: ["warden_brannock"], shows: "", focus: { x: 0.5, y: 0.5 } },
      { art: "places/wend/quay-night.jpg", time: "night", people: [], shows: "", focus: { x: 0.5, y: 0.5 } },
    ],
    plans: [],
    people: {},
  };
  const dm = (npcs: Array<{ id: string; place?: string; alive: boolean }>, cast?: string[]) =>
    ({ view: "dm", flags: [], creatures: [], world: { clock: { watch: "morning" }, deeds: [], npcs, ...(cast ? { card: { cast } } : {}) } }) as unknown as Extract<State, { view: "dm" }>;
  const brannock = { id: "warden_brannock", place: "wendmouth", alive: true };
  assert.equal(pickPicture(quay, factsOf(dm([brannock]), [], "wendmouth"))?.art, "places/wend/quay-brannock.jpg");
  assert.deepEqual(factsOf(dm([brannock, { id: "shepherd_gwyn", place: "highsteads", alive: true }]), [], "wendmouth").people, ["warden_brannock"], "only this place's residents");
  assert.equal(pickPicture(quay, factsOf(dm([{ ...brannock, alive: false }]), [], "wendmouth")), undefined, "the warden dead: no picture of him");
  assert.equal(pickPicture(quay, factsOf(dm([brannock]))), undefined, "a stretch of road lies in no place: no residents");
  assert.equal(pickPicture(quay, factsOf(dm([{ id: "warden_brannock", alive: true }], ["warden_brannock", "owner"])))?.art, "places/wend/quay-brannock.jpg", "a card's cast stands there too");
  // Once named, a world person stands in the scene under their own id.
  assert.equal(pickPicture(quay, { daylight: "day", flags: [], present: ["warden_brannock"] })?.art, "places/wend/quay-brannock.jpg");
});
