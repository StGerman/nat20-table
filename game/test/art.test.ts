// `GET /art/<path>` (CON-42; nat20-app system design §7): the seat's token in a header, never in the
// URL, and only art this seat's data has named: a place's picture once a scene opened there, a
// portrait once the character has seen that creature or met that person. A guessed name gets what a
// missing file gets. No engine, no model.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { listenTable } from "../src/play/listener.ts";
import { ArtGate } from "../src/seat-wire/art.ts";
import { WebSeat } from "../src/seat-wire/web-seat.ts";
import type { TableEvent } from "../src/table/types.ts";

function folder(files: Record<string, string>): string {
  const dir = mkdtempSync(path.join(tmpdir(), "nat20-art-"));
  for (const [name, text] of Object.entries(files)) {
    mkdirSync(path.dirname(path.join(dir, name)), { recursive: true });
    writeFileSync(path.join(dir, name), text);
  }
  return dir;
}

const me = { handle: "bren", name: "Bren", hp: 20, hp_max: 20, temp_hp: 0, conditions: [], life_state: "alive", effects: [] };
const yard: TableEvent = {
  kind: "situation",
  situation: { mode: "combat", next: [], me, creatures: [{ handle: "wolf_2", name: "Wolf 2", kind: "Grey wolf", side: "hostile", health: "unhurt", conditions: [], distance_ft: 10, in_reach: false }], down: [], people: [] },
  place: { name: "The mill yard", plate: "wend/mill-yard.jpg", plan: "wend/mill_yard", id: "mill_yard", picture: { art: "places/wend/mill-yard.jpg", focus: { x: 0.5, y: 0.5 }, shows: "A wolf." }, plan_art: { light: "plans/wend/mill-yard-day-light.jpg" }, plan_frame_ft: { west_ft: -55, east_ft: 52.5, south_ft: -18, north_ft: 62.5 }, drawing: { light: "chapter/wend/light/mill_dog.webp", dark: "chapter/wend/dark/mill_dog.webp" } },
} as unknown as TableEvent;

test("/art serves what the seat was told of, to the seat's token in a header, and nothing else", async () => {
  const portraits = folder({ "wolf.jpg": "wolf", "bren.jpg": "bren", "osric_hale.jpg": "osric" });
  const page = folder({ "index.html": "<!doctype html>", "main.js": "//" });
  const listener = await listenTable({ pageDir: page });
  const worlds = folder({ "wend/places/pictures/mill-yard.jpg": "painted yard", "wend/places/pictures/cellar.jpg": "painted cellar", "wend/portraits/osric_hale.jpg": "drawn osric", "wend/places/plans/mill-yard-day-light.jpg": "plan", "wend/places/plans/green-day-light.jpg": "other plan", "wend/chapter/light/mill_dog.webp": "dog", "wend/chapter/dark/mill_dog.webp": "dark dog", "wend/chapter/light/mill_wolf.webp": "wolf" });
  const seat = new WebSeat("bren", { runDir: mkdtempSync(path.join(tmpdir(), "nat20-run-")), run: "t", art: { worlds, portraits } });
  listener.serve("/art/", (req, res) => seat.art(req, res));
  const base = `http://127.0.0.1:${listener.port}/art`;
  const get = (p: string, headers: Record<string, string> = { authorization: `Bearer ${seat.token}` }) => fetch(`${base}/${p}`, { headers });
  try {
    assert.equal((await get("places/wend/mill-yard.jpg")).status, 404, "nothing before the seat is told of it");
    seat.show(yard);
    const plate = await get("places/wend/mill-yard.jpg");
    assert.equal(plate.status, 200);
    assert.equal(await plate.text(), "painted yard");
    const etag = plate.headers.get("etag")!;
    assert.ok(etag);
    assert.equal((await get("places/wend/mill-yard.jpg", { authorization: `Bearer ${seat.token}`, "if-none-match": etag })).status, 304, "the same picture is not sent twice");
    assert.equal((await get("portraits/wolf.jpg")).status, 200, "a grey wolf seen gives the wolf's face");
    assert.equal((await get("portraits/bren.jpg")).status, 200, "the seat's own face");
    assert.equal((await get("places/wend/cellar.jpg")).status, 404, "a picture of a place not reached");
    assert.equal((await get("portraits/osric_hale.jpg")).status, 404, "a face not met");
    assert.equal((await get("places/wend/..%2F..%2Fplaces/mill-yard.jpg")).status, 404, "no way out of the art");
    assert.equal((await get("places/wend/mill-yard.jpg", {})).status, 401, "no token");
    assert.equal((await get("places/wend/mill-yard.jpg", { authorization: "Bearer nope" })).status, 401, "another token");
    assert.equal((await fetch(`${base}/places/wend/mill-yard.jpg?token=${seat.token}`)).status, 400, "the token in a URL is refused");
    assert.equal((await fetch(`${base}/places/wend/mill-yard.jpg?token=${seat.token}`, { headers: { authorization: `Bearer ${seat.token}` } })).status, 400, "even beside the header");
    assert.equal(await (await get("plans/wend/mill-yard-day-light.jpg")).text(), "plan", "the plan the place was told with");
    assert.equal((await get("plans/wend/green-day-light.jpg")).status, 404, "another place's plan");
    assert.equal(await (await get("chapter/wend/dark/mill_dog.webp")).text(), "dark dog", "the chapter page's drawing the place was told with (MAP-52)");
    assert.equal((await get("chapter/wend/light/mill_wolf.webp")).status, 404, "a drawing whose state the game has not reached");
    // A place told with no picture fitting names none (AGT-159): a title page.
    seat.show({ ...yard, place: { name: "The cellar", plate: "wend/mill_cellar", plan: "wend/mill_cellar", id: "mill_cellar" } } as unknown as TableEvent);
    assert.equal((await get("places/wend/cellar.jpg")).status, 404, "a place told without its picture");
    assert.equal((await get("places/wend/..%2Fportraits/bren.jpg")).status, 404, "no way out of the pictures");
    // People the character has met get their faces; one only heard of does not.
    seat.show({ ...yard, place: undefined, situation: { ...(yard as { situation: object }).situation, people: [{ id: "osric_hale", name: "Osric", forms: ["Osric"], state: "elsewhere", remembers: [] }, { id: "bertil_pell", name: "Bertil", forms: [], state: "heard", remembers: [] }] } } as unknown as TableEvent);
    const osric = await get("portraits/osric_hale.jpg");
    assert.equal(osric.status, 200);
    assert.equal(await osric.text(), "drawn osric", "a person's drawn face from the world's people comes first (MAP-38)");
  } finally {
    await listener.close();
  }
});

test("the English seat names a placed creature's kind only as its name (situationOf), and that still gives its face", () => {
  const gate = new ArtGate();
  gate.see({ ...yard, place: undefined, situation: { ...(yard as { situation: object }).situation, creatures: [{ handle: "grey_1", name: "Grey wolf", side: "hostile", health: "unhurt", conditions: [], distance_ft: 10, in_reach: false }] } } as unknown as TableEvent);
  assert.ok(gate.has("portraits/wolf.jpg"), "«Grey wolf» gives the wolf's face");
});
