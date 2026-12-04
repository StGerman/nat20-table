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
  place: { name: "The mill yard", plate: "the_silent_mill/yard.jpg", plan: "the_silent_mill/yard" },
} as unknown as TableEvent;

test("/art serves what the seat was told of, to the seat's token in a header, and nothing else", async () => {
  const scenarios = folder({ "the_silent_mill/plates/yard.jpg": "yard", "the_silent_mill/plates/cellar.jpg": "cellar" });
  const portraits = folder({ "wolf.jpg": "wolf", "bren.jpg": "bren", "osric_hale.jpg": "osric" });
  const page = folder({ "index.html": "<!doctype html>", "main.js": "//" });
  const listener = await listenTable({ pageDir: page });
  const worlds = folder({ "wend/places/pictures/mill-yard.jpg": "painted yard", "wend/places/pictures/cellar.jpg": "painted cellar", "wend/portraits/osric_hale.jpg": "drawn osric" });
  const seat = new WebSeat("bren", { runDir: mkdtempSync(path.join(tmpdir(), "nat20-run-")), run: "t", art: { scenarios, worlds, portraits } });
  listener.serve("/art/", (req, res) => seat.art(req, res));
  const base = `http://127.0.0.1:${listener.port}/art`;
  const get = (p: string, headers: Record<string, string> = { authorization: `Bearer ${seat.token}` }) => fetch(`${base}/${p}`, { headers });
  try {
    assert.equal((await get("plates/the_silent_mill/yard.jpg")).status, 404, "nothing before the seat is told of it");
    seat.show(yard);
    const plate = await get("plates/the_silent_mill/yard.jpg");
    assert.equal(plate.status, 200);
    assert.equal(await plate.text(), "yard");
    const etag = plate.headers.get("etag")!;
    assert.ok(etag);
    assert.equal((await get("plates/the_silent_mill/yard.jpg", { authorization: `Bearer ${seat.token}`, "if-none-match": etag })).status, 304, "the same picture is not sent twice");
    assert.equal((await get("portraits/wolf.jpg")).status, 200, "a grey wolf seen gives the wolf's face");
    assert.equal((await get("portraits/bren.jpg")).status, 200, "the seat's own face");
    assert.equal((await get("plates/the_silent_mill/cellar.jpg")).status, 404, "a picture of a place not reached");
    assert.equal((await get("portraits/osric_hale.jpg")).status, 404, "a face not met");
    assert.equal((await get("plates/the_silent_mill/..%2F..%2Fplates/yard.jpg")).status, 404, "no way out of the art");
    assert.equal((await get("plates/the_silent_mill/yard.jpg", {})).status, 401, "no token");
    assert.equal((await get("plates/the_silent_mill/yard.jpg", { authorization: "Bearer nope" })).status, 401, "another token");
    assert.equal((await fetch(`${base}/plates/the_silent_mill/yard.jpg?token=${seat.token}`)).status, 400, "the token in a URL is refused");
    assert.equal((await fetch(`${base}/plates/the_silent_mill/yard.jpg?token=${seat.token}`, { headers: { authorization: `Bearer ${seat.token}` } })).status, 400, "even beside the header");
    // A place's picture the table picked (AGT-159), once the place is told with it, and no other.
    assert.equal((await get("places/wend/mill-yard.jpg")).status, 404, "no picture before the opening names it");
    seat.show({ ...yard, place: { ...(yard as { place: object }).place, id: "mill_yard", picture: { art: "places/wend/mill-yard.jpg", focus: { x: 0.5, y: 0.5 }, shows: "A wolf." } } } as unknown as TableEvent);
    const picture = await get("places/wend/mill-yard.jpg");
    assert.equal(picture.status, 200);
    assert.equal(await picture.text(), "painted yard");
    assert.equal((await get("places/wend/cellar.jpg")).status, 404, "another place's picture");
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
