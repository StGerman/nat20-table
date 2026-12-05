// The chapter page's drawing (MAP-52; nat20-app design §7.2, decisions 23 to 29): which drawing a place opens
// with is the table's fact. No engine, no model.
import assert from "node:assert/strict";
import path from "node:path";
import { test } from "node:test";
import { REPO } from "../src/paths.ts";
import { chapterDrawing, chapterPlace, readChapterBook } from "../src/pack/chapter-drawing.ts";
import { existsSync } from "node:fs";

const book = readChapterBook(path.join(REPO, "worlds", "wend"))!;
const none = { met: new Set<string>(), opened: new Set<string>() };

test("every drawing the Wend book names is baked for both themes", () => {
  for (const entries of Object.values(book.places))
    for (const e of entries) for (const theme of ["light", "dark"]) assert.ok(existsSync(path.join(REPO, "worlds", "wend", "chapter", theme, `${e.art}.webp`)), `${theme}/${e.art}`);
});

test("the mill opens with the dog until the party has met the goblins and their wolves, then with the wolf", () => {
  assert.equal(chapterDrawing(book, "pells_mill", none)?.light, "chapter/wend/light/mill_dog.webp");
  const goblinsOnly = { ...none, met: new Set(["goblin warrior"]) };
  assert.equal(chapterDrawing(book, "pells_mill", goblinsOnly)?.light, "chapter/wend/light/mill_dog.webp");
  // By the engine's names, whatever the handles: a card's goblin_warrior_1 or a DM's own "snitt".
  const both = { ...none, met: new Set(["goblin warrior", "wolf"]) };
  assert.deepEqual(chapterDrawing(book, "pells_mill", both), { light: "chapter/wend/light/mill_wolf.webp", dark: "chapter/wend/dark/mill_wolf.webp" });
  assert.equal(chapterDrawing(book, "pells_mill", { ...none, met: new Set(["goblin boss", "dire wolf"]) })?.light, "chapter/wend/light/mill_wolf.webp");
  assert.equal(chapterDrawing(book, "pells_mill", { ...none, met: new Set(["hobgoblin", "werewolf"]) })?.light, "chapter/wend/light/mill_dog.webp", "a word, not a part of one");
});

test("a saved party that ended the mill yard opens the mill with the wolf, as its map shows the ink", () => {
  assert.equal(chapterDrawing(book, "pells_mill", { ...none, deeds: ["yard_to_the_end"] })?.light, "chapter/wend/light/mill_wolf.webp");
  assert.equal(chapterDrawing(book, "pells_mill", { ...none, deeds: ["snitt_yielded"] })?.light, "chapter/wend/light/mill_wolf.webp");
});

test("Saltmouth opens with the quiet gull the first time and the squawking one after", () => {
  assert.equal(chapterDrawing(book, "wendmouth", none)?.light, "chapter/wend/light/saltmouth_gull.webp");
  assert.equal(chapterDrawing(book, "wendmouth", { ...none, opened: new Set(["wendmouth"]) })?.light, "chapter/wend/light/saltmouth_gull_squawk.webp");
});

test("a place takes its map place's drawing; a stretch of road the next place on the way that has one", () => {
  assert.equal(chapterPlace(book, "wendford", undefined), "wendford");
  assert.equal(chapterPlace(book, "salt_flats", undefined), undefined, "a map place with no drawing has none");
  // Wendford to the bridge, on toward Midwend and Saltmouth: the next drawn place is Saltmouth, not Wendford behind.
  assert.equal(chapterPlace(book, undefined, { kind: "on_road", road: "river_road", came_from: "millbeck_bridge", miles_left: 6 }), "wendmouth");
  assert.equal(chapterPlace(book, undefined, { kind: "on_road", road: "bridge_road", came_from: "millbeck_bridge", miles_left: 6 }), "wendford");
  // A road's far end with nothing drawn beyond it: the nearest from where the caravan set out.
  assert.equal(chapterPlace(book, undefined, { kind: "on_road", road: "salt_road", came_from: "wendmouth", miles_left: 3 }), "wendmouth");
  assert.equal(chapterPlace(book, undefined, { kind: "at", place: "millbeck_bridge" }), "wendford");
});
