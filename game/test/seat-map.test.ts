// The party's map as a seat may draw it (MAP-40, design §5.2): the Wend's real notes and baked
// layout, cut at what the seat has been told. Rows 1 (only what has been told) and 3 (a seat gets
// the map at its mark, never the latest). No engine, no model.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import type { MarginNoteDm } from "@nat20-table/engine-client";
import { REPO } from "../src/paths.ts";
import { ArtGate } from "../src/seat-wire/art.ts";
import { notesShown, readMapSource, sameMap, seatMapOf, type MapSource } from "../src/table/seat-map.ts";
import type { TableEvent } from "../src/table/types.ts";

const WEND = path.join(REPO, "worlds/wend");
const source = readMapSource(WEND, "pells_mill") as MapSource;

/** The DM's notes as the engine lists them (0104): `shows` from the places known and the deeds remembered. */
function dmNotes(known: ReadonlySet<string>, remembered: ReadonlySet<string>): MarginNoteDm[] {
  const raw = (JSON.parse(readFileSync(path.join(WEND, "margin-notes.json"), "utf8")) as { notes: Array<Record<string, unknown>> }).notes;
  const byId = new Map(raw.map((n) => [n.id as string, n]));
  const shows = (n: Record<string, unknown>): boolean =>
    n.hand === "stranger" ? n.show === "always" || known.has(n.show as string) : remembered.has(n.when as string) && (!n.over || shows(byId.get(n.over as string)!));
  return raw.map((n) => ({ ...(n as unknown as MarginNoteDm), shows: shows(n), struck: false }));
}

const ids = (map: ReturnType<typeof seatMapOf>, sheet: "area" | "region") => map.sheets.find((s) => s.id === sheet)!.pieces.map((p) => p.id);
const known = new Set(["wendford", "pells_mill"]);

test("the Mill's first map: the Dead Man's notes, the places the party knows, the mark at the mill, nothing fresh", () => {
  const map = seatMapOf({ source, language: "ru", notes: dmNotes(known, new Set()), told: () => true, known, here: "pells_mill" });
  assert.equal(map.open, "area");
  assert.equal(map.pieces_art, "map/wend/pieces/ru");
  assert.deepEqual(map.fresh, []);
  const area = map.sheets.find((s) => s.id === "area")!;
  assert.equal(area.name, "Окрестности Вендфорда");
  assert.deepEqual(area.base, { light: "map/wend/area-light.webp", dark: "map/wend/area-dark.webp" });
  assert.ok(area.mark, "the mark is on the area sheet");
  const a = ids(map, "area");
  assert.ok(a.includes("area.line.mill.0") && a.includes("area.drawing.d_mill_dog"));
  assert.ok(!a.some((id) => id.startsWith("area.strike.mill")), "nothing strikes the mill's note yet");
  assert.ok(!a.includes("area.road.highsteads") && !a.includes("area.line.highsteads.0"), "the Highsteads are not known");
  assert.ok(!a.some((id) => area.pieces.find((p) => p.id === id)?.hand === "company"));
  // Drawing order: roads and signs under the margin, a strike last.
  const kinds = area.pieces.map((p) => p.kind);
  assert.ok(kinds.indexOf("sign") < kinds.indexOf("line"));
  const region = ids(map, "region");
  assert.ok(region.includes("region.line.old_channel_fix.0") && region.includes("region.strike.old_channel.0"), "the Dead Man struck his own border");
  assert.ok(!region.includes("region.sign.0"), "Saltmouth is not known");
});

test("a company line waits for the narration that tells its deed, then comes fresh with its strike (row 1)", () => {
  const notes = dmNotes(known, new Set(["yard_to_the_end"]));
  const before = seatMapOf({ source, language: "en", notes, told: () => false, known, here: "pells_mill" });
  assert.ok(!ids(before, "area").includes("area.drawing.d_mill_wolf_end"), "remembered, not yet told: not on the map");
  const after = seatMapOf({ source, language: "en", notes, told: (d) => d === "yard_to_the_end", known, here: "pells_mill" }, before);
  const a = ids(after, "area");
  for (const id of ["area.drawing.d_mill_wolf_end", "area.caption.d_mill_wolf_end.0", "area.strike.mill.0"]) assert.ok(a.includes(id), id);
  assert.ok(!a.includes("area.drawing.d_mill_wolf_yielded"), "the other ending stays off");
  assert.deepEqual(new Set(after.fresh), new Set(["area.strike.mill.0", "area.strike.mill.1", "area.strike.mill.2", "area.drawing.d_mill_wolf_end", "area.caption.d_mill_wolf_end.0"]));
  assert.equal(after.sheets[0]!.pieces.find((p) => p.id === "area.caption.d_mill_wolf_end.0")?.label, "Nobody gave up.");
  assert.ok(!sameMap(before, after));
  assert.ok(sameMap(after, seatMapOf({ source, language: "en", notes, told: () => true, known, here: "pells_mill" }, after)), "fresh aside, the same map");
});

test("a line over another company line shows only while that one is told: the quill waits for its toll (row 3)", () => {
  const notes = dmNotes(known, new Set(["paid_the_toll", "saw_the_company_board"]));
  const quillOnly = notesShown(notes, (d) => d === "saw_the_company_board");
  assert.ok(!quillOnly.has("d_bridge_quill_paid") && !quillOnly.has("bridge_paid"));
  assert.equal(quillOnly.get("bridge")?.struck, false);
  const both = notesShown(notes, () => true);
  assert.ok(both.has("d_bridge_quill_paid"));
  assert.equal(both.get("bridge")?.struck, true);
  assert.equal(both.get("bridge_paid")?.struck, true);
});

test("/art names a map's bases and pieces once the seat's map does, in both themes", () => {
  const map = seatMapOf({ source, language: "en", notes: dmNotes(known, new Set()), told: () => true, known, here: "pells_mill" });
  const gate = new ArtGate();
  assert.ok(!gate.has("map/wend/area-light.webp"));
  gate.see({ kind: "situation", map } as TableEvent);
  assert.ok(gate.has("map/wend/area-dark.webp"));
  assert.ok(gate.has("map/wend/pieces/en/dark/area.line.mill.0.webp"));
  assert.ok(!gate.has("map/wend/pieces/en/light/area.road.highsteads.webp"), "a road the party hasn't heard of");
});
