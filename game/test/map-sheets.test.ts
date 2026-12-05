// The party map's baked sheets (MAP-40 PR 2, design §2 rows 2 and 4): the layout is fresh against the words it laid
// out, every note and drawing has its pieces on its sheet in both languages, every piece has its file in both themes,
// and the bases stay under their cap. Bake again with `npm run map:pieces` when a row fails.
import assert from "node:assert/strict";
import { existsSync, readFileSync, statSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { REPO } from "../src/engine.ts";
import { wordsHash } from "../../tools/mapgen/words.ts";

const WORLD = path.join(REPO, "worlds/wend");
const SHEETS = path.join(WORLD, "sheets");
const layout = JSON.parse(readFileSync(path.join(SHEETS, "layout.json"), "utf8"));
const notes: Array<{ id: string; sheet: string; drawing?: boolean; en: string[] }> = JSON.parse(readFileSync(path.join(WORLD, "margin-notes.json"), "utf8")).notes;
const places = new Set<string>(JSON.parse(readFileSync(path.join(WORLD, "map.json"), "utf8")).places.map((p: { id: string }) => p.id));

test("the layout was baked from today's words (row 4)", () => {
  assert.equal(layout.words, wordsHash(WORLD), "notes or names changed since the bake: run npm run map:pieces");
});

test("every note and drawing has its pieces on its sheet, in both languages (row 4)", () => {
  for (const [sheet, s] of Object.entries<any>(layout.sheets)) for (const lang of ["en", "ru"]) {
    const pieces: Array<{ kind: string; note?: string }> = s.pieces[lang];
    for (const n of notes.filter((n) => n.sheet === sheet)) {
      const kinds = new Set(pieces.filter((p) => p.note === n.id).map((p) => p.kind));
      const wanted = n.drawing ? "drawing" : "line";
      assert.ok(kinds.has(wanted), `${sheet} ${lang}: ${n.id} has no ${wanted} piece`);
      if (n.drawing && n.en.length) assert.ok(kinds.has("caption"), `${sheet} ${lang}: ${n.id} has no caption`);
    }
    for (const p of pieces as Array<{ id: string; kind: string; note?: string; place?: string }>) {
      if (p.note) assert.ok(notes.some((n) => n.id === p.note), `${p.id} names note ${p.note}, which the notes file lacks`);
      if (p.place) assert.ok(places.has(p.place), `${p.id} names place ${p.place}, which the map lacks`);
      if (p.kind === "sign" || p.kind === "road") assert.ok(p.place, `${p.id} has no place to show with`);
    }
  }
});

test("every piece has its file in both themes, and the bases stay under 450 KB", () => {
  for (const [sheet, s] of Object.entries<any>(layout.sheets)) {
    for (const theme of ["light", "dark"]) {
      const base = path.join(SHEETS, s.base[theme]);
      assert.ok(statSync(base).size <= 450 * 1024, `${sheet}-${theme} base is over 450 KB`);
    }
    for (const [lang, pieces] of Object.entries<Array<{ id: string }>>(s.pieces))
      for (const p of pieces) for (const theme of ["light", "dark"])
        assert.ok(existsSync(path.join(SHEETS, "pieces", lang, theme, `${p.id}.webp`)), `${lang}/${theme}/${p.id}.webp is missing`);
  }
});

test("a road held off the bare bases leads to a place the party starts without, and gets its own piece (0106)", () => {
  const map = JSON.parse(readFileSync(path.join(REPO, "worlds/wend/map.json"), "utf8")) as { places: Array<{ id: string; discovered?: boolean }> };
  const unknown = new Set(map.places.filter((p) => !p.discovered).map((p) => p.id));
  const views = JSON.parse(readFileSync(path.join(REPO, "tools/mapgen/views.json"), "utf8")) as Record<string, { hiddenRoads?: Record<string, string> }>;
  const layout = JSON.parse(readFileSync(path.join(REPO, "worlds/wend/sheets/layout.json"), "utf8")) as { sheets: Record<string, { pieces: Record<string, Array<{ id: string }>> }> };
  for (const [view, sheet] of [["wend-region", "region"], ["wendford-area-turned", "area"]] as const) {
    for (const place of Object.values(views[view]!.hiddenRoads ?? {})) {
      assert.ok(unknown.has(place), `${view}: the road held off the base leads to ${place}, which the party starts knowing`);
      assert.ok(layout.sheets[sheet]!.pieces.en!.some((p) => p.id === `${sheet}.road.${place}`), `${sheet}: no road piece to ${place}`);
    }
  }
});
