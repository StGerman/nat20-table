// AGT-159: the table picks a place's picture by time, the party's flags and who stands there
// (registries design §5.1), from the world's real place records. No model.
import assert from "node:assert/strict";
import path from "node:path";
import { test } from "node:test";
import type { State } from "@nat20-table/engine-client";
import { daylightOf, factsOf, pickPicture, readScenePictures } from "../src/pack/place-pick.ts";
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
  assert.equal(pickPicture(green, { ...day, present: ["bertil_pell"] }), undefined, "the reeve is dead: no picture of him standing");
  const cellar = scenes.get("s5_mill_cellar")!;
  assert.equal(pickPicture(cellar, { ...day, present: ["boss"] })?.art, "places/wend/cellar.jpg", "the boss is Gritch, by the scene's npc");
  assert.equal(pickPicture(cellar, { ...day, present: ["goblin_5"] }), undefined);
});

test("the green after: Wenna saved and both standing, else the plain green or none", () => {
  const after = scenes.get("s6_wrap_up")!;
  const pick = (flags: string[], present: string[]) => pickPicture(after, { ...day, flags, present })?.art;
  assert.equal(pick(["wenna_saved"], ["osric_hale", "bertil_pell", "wenna_thorne"]), "places/wend/green-after.jpg");
  assert.equal(pick([], ["osric_hale", "bertil_pell", "wenna_thorne"]), "places/wend/green.jpg", "never the saved Wenna without the deed");
  assert.equal(pick(["wenna_saved"], ["osric_hale", "bertil_pell"]), "places/wend/green.jpg", "Wenna dead: the plain green");
  assert.equal(pick(["wenna_saved"], ["bertil_pell", "wenna_thorne"]), "places/wend/green-after.jpg", "the reeve dead: the green after draws only Bertil and Wenna");
  assert.equal(pick([], ["wenna_thorne"]), undefined, "the miller dead: no picture of him standing");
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

test("day and night from the watch; a run with no clock plays by day", () => {
  assert.equal(daylightOf(undefined), "day");
  assert.equal(daylightOf("dawn"), "day");
  assert.equal(daylightOf("evening"), "day");
  assert.equal(daylightOf("night"), "night");
  assert.equal(daylightOf("small_hours"), "night");
});
