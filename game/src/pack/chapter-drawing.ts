// The drawing a new place opens its chapter page with (MAP-52; nat20-app design §7.2, decisions 23 to 29): the one
// its map place has on the party's map, or one drawn for the page alone, repainted in the page's inks by
// `npm run map:chapter`. Which drawing holds is the table's fact, never the phone's: the mill's dog until the party
// has met the goblins and their wolves, the wolf after; Saltmouth's quiet gull the first time, the squawking one
// after; a stretch of road the next place on the way that has a drawing, else the nearest. A pure function of the
// world's book and what the party has done, so a test with no model holds it.
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import type { WorldPosition } from "@nat20-table/engine-client";
import type { Adventure } from "./adventure.ts";
import { packWorld } from "./read.ts";

/**
 * One drawing a map place may open with: it holds once the party has met these kinds (a word of a creature's
 * name: `goblin` for a Goblin Warrior), or holds one of `deeds` (a saved party's earlier game), or on a later opening.
 */
export interface ChapterEntry {
  art: string;
  met?: string[];
  deeds?: string[];
  again?: boolean;
}

/** A world's chapter drawings, its map's roads to walk a stretch of road by, and the world's folder name. */
export interface ChapterBook {
  world: string;
  places: Record<string, ChapterEntry[]>;
  roads: ReadonlyArray<{ from: string; to: string; id: string }>;
}

/** What the party has done that a drawing turns on. */
export interface ChapterFacts {
  /** The engine's names of the creatures the party has fought or seen yield, in lower case (`goblin warrior`, `wolf`). */
  met: ReadonlySet<string>;
  /** The deeds the party holds, this game's and a saved party's. */
  deeds?: readonly string[];
  /** The map places a chapter page opened at before, this game. */
  opened: ReadonlySet<string>;
}

/** The drawing's art paths at `GET /art/…`, one per theme. */
export interface ChapterDrawing {
  light: string;
  dark: string;
}

/** The world's book, or none when the world has no chapter drawings. */
export function readChapterBook(worldDir: string): ChapterBook | undefined {
  const file = path.join(worldDir, "chapter", "drawings.json");
  if (!existsSync(file)) return undefined;
  const book = JSON.parse(readFileSync(file, "utf8")) as { places: Record<string, ChapterEntry[]> };
  const map = JSON.parse(readFileSync(path.join(worldDir, "map.json"), "utf8")) as { roads: ChapterBook["roads"] };
  return { world: path.basename(worldDir), places: book.places, roads: map.roads };
}

/** The pack's world's book, or none. */
export function packChapter(dir: string, adventure: Adventure): ChapterBook | undefined {
  const world = packWorld(dir, adventure);
  return world ? readChapterBook(world) : undefined;
}

/**
 * The map place whose drawing a scene's place opens with: the one it lies `in`; for a stretch of road, the
 * next place on the way that has a drawing, walking on from the road's far end, else the nearest from where
 * the caravan set out. None when no place near has one.
 */
export function chapterPlace(book: ChapterBook, placeIn: string | undefined, at: WorldPosition | undefined): string | undefined {
  if (placeIn) return book.places[placeIn] ? placeIn : undefined;
  if (!at) return undefined;
  if (at.kind === "at") return nearest(book, at.place, new Set());
  const road = book.roads.find((r) => r.id === at.road);
  if (!road) return undefined;
  const ahead = road.from === at.came_from ? road.to : road.from;
  return nearest(book, ahead, new Set([at.came_from])) ?? nearest(book, at.came_from, new Set());
}

/** The first place with a drawing, walking the roads out from `start` fewest roads first, never through `behind`. */
function nearest(book: ChapterBook, start: string, behind: ReadonlySet<string>): string | undefined {
  const seen = new Set([start, ...behind]);
  for (let ring = [start]; ring.length > 0; ) {
    const found = ring.find((p) => book.places[p]);
    if (found) return found;
    const next: string[] = [];
    for (const p of ring)
      for (const r of book.roads) {
        const other = r.from === p ? r.to : r.to === p ? r.from : undefined;
        if (other && !seen.has(other)) seen.add(other), next.push(other);
      }
    ring = next;
  }
  return undefined;
}

/** The drawing a map place opens with now: the last of its entries whose conditions hold. */
export function chapterDrawing(book: ChapterBook, place: string, facts: ChapterFacts): ChapterDrawing | undefined {
  const met = (kind: string) => [...facts.met].some((name) => name.split(/[\s_-]+/).includes(kind));
  const earned = (e: ChapterEntry) => (e.met ?? []).every(met) || (e.deeds ?? []).some((d) => facts.deeds?.includes(d));
  const holds = (e: ChapterEntry) => earned(e) && (!e.again || facts.opened.has(place));
  const entry = (book.places[place] ?? []).filter(holds).at(-1);
  if (!entry) return undefined;
  return { light: `chapter/${book.world}/light/${entry.art}.webp`, dark: `chapter/${book.world}/dark/${entry.art}.webp` };
}
