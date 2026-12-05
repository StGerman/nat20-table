// The party's map as one seat may draw it (MAP-40, design §5.2): the engine's margin notes (0104)
// joined with the baked layout (`worlds/<world>/sheets/layout.json`, `npm run map:pieces`) and the
// places the party knows, cut at what this seat has been told.
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import type { MarginNoteDm } from "@nat20-table/engine-client";
import type { Adventure } from "../pack/adventure.ts";
import { packWorld } from "../pack/read.ts";
import type { SeatMap, SeatMapPiece, SeatMapSheet } from "./seat-data.ts";

type Lang = "en" | "ru";
type SheetId = SeatMapSheet["id"];

/** One piece as `layout.json` lists it: `box` is x, y, w, h in sheet px. */
interface LayoutPiece {
  id: string;
  kind: SeatMapPiece["kind"];
  box: [number, number, number, number];
  hand?: "stranger" | "company";
  note?: string;
  place?: string;
  label?: string;
}

export interface MapLayout {
  sheets: Record<SheetId, { name: Record<Lang, string>; size: [number, number]; base: { light: string; dark: string }; pieces: Record<Lang, LayoutPiece[]> }>;
}

/** What the table reads once per run to draw a world's map. */
export interface MapSource {
  /** The world's folder name, for art paths. */
  world: string;
  layout: MapLayout;
  /** The place a site session plays at (`adventure.json` `site.place`): the party knows it. */
  site?: string;
}

/** The world's baked map, or undefined for a world with none. */
export function readMapSource(worldDir: string, site?: string): MapSource | undefined {
  const file = path.join(worldDir, "sheets", "layout.json");
  if (!existsSync(file)) return undefined;
  return { world: path.basename(worldDir), layout: JSON.parse(readFileSync(file, "utf8")) as MapLayout, ...(site ? { site } : {}) };
}

/** The baked map of a pack's world, with its site for a one-shot; undefined for a pack in no world. */
export function packMap(dir: string, adventure: Adventure): MapSource | undefined {
  const world = packWorld(dir, adventure);
  return world ? readMapSource(world, adventure.site?.place) : undefined;
}

/**
 * The notes that show to a seat and whether each is struck. The engine says which show now (0104,
 * `shows`); a company note shows to the seat only once its deed is told (`told`), and only while
 * the note it is written over shows. A note is struck when a note that shows is written over it.
 */
export function notesShown(notes: readonly MarginNoteDm[], told: (deed: string) => boolean): Map<string, { struck: boolean }> {
  const byId = new Map(notes.map((n) => [n.id, n]));
  const shown = new Set(notes.filter((n) => n.shows && (n.hand === "stranger" || !n.when || told(n.when))).map((n) => n.id));
  for (let changed = true; changed; ) {
    changed = false;
    for (const id of shown) {
      const over = byId.get(id)?.over;
      if (byId.get(id)?.hand === "company" && over && !shown.has(over)) {
        shown.delete(id);
        changed = true;
      }
    }
  }
  const struck = new Set(notes.filter((n) => shown.has(n.id) && n.over).map((n) => n.over!));
  return new Map([...shown].map((id) => [id, { struck: struck.has(id) }]));
}

/** Drawing order: the roads under the signs, the names, then the margin, a strike last. */
const ORDER: readonly SeatMapPiece["kind"][] = ["road", "sign", "name", "leader", "drawing", "line", "caption", "strike"];

export interface MapInput {
  source: MapSource;
  language: Lang;
  /** Every margin note of the world, as the DM's state lists it. */
  notes: readonly MarginNoteDm[];
  /** Whether this seat has been told the deed. */
  told: (deed: string) => boolean;
  /** The map places the party knows: their signs, names and roads show. */
  known: ReadonlySet<string>;
  /** The map place the party is at, for the mark. */
  here?: string;
}

/** The seat's map now; `last` is the map last sent to this seat this session, for `fresh`. */
export function seatMapOf(input: MapInput, last?: SeatMap): SeatMap {
  const { source, language } = input;
  const shown = notesShown(input.notes, input.told);
  const known = new Set([...input.known, ...(source.site ? [source.site] : [])]);
  const visible = (p: LayoutPiece): boolean => {
    switch (p.kind) {
      case "road":
      case "sign":
      case "name":
        return !p.place || known.has(p.place);
      case "strike":
        return shown.get(p.note ?? "")?.struck ?? false;
      default:
        return shown.has(p.note ?? "");
    }
  };
  const sheets = (Object.entries(source.layout.sheets) as Array<[SheetId, MapLayout["sheets"][SheetId]]>).map(([id, sheet]): SeatMapSheet => {
    const listed = sheet.pieces[language] ?? [];
    const sign = input.here ? listed.find((p) => p.kind === "sign" && p.place === input.here) : undefined;
    const pieces = listed
      .filter(visible)
      .map((p, i) => ({ p, i }))
      .sort((a, b) => ORDER.indexOf(a.p.kind) - ORDER.indexOf(b.p.kind) || a.i - b.i)
      .map(({ p }): SeatMapPiece => ({
        id: p.id,
        kind: p.kind,
        at: [p.box[0], p.box[1]],
        box: [p.box[2], p.box[3]],
        ...(p.hand ? { hand: p.hand } : {}),
        ...(p.label ? { label: p.label } : {}),
        ...(p.note ? { note: p.note } : {}),
      }));
    return {
      id,
      name: sheet.name[language],
      base: { light: `map/${source.world}/${sheet.base.light}`, dark: `map/${source.world}/${sheet.base.dark}` },
      size: sheet.size,
      ...(sign ? { mark: [Math.round(sign.box[0] + sign.box[2] / 2), Math.round(sign.box[1] + sign.box[3])] as [number, number] } : {}),
      pieces,
    };
  });
  const open = sheets.find((s) => s.id === "area" && s.mark) ?? sheets.find((s) => s.mark) ?? sheets.find((s) => s.id === "area") ?? sheets[0]!;
  const before = last ? new Set(last.sheets.flatMap((s) => s.pieces.map((p) => p.id))) : undefined;
  const fresh = before ? sheets.flatMap((s) => s.pieces.filter((p) => p.hand === "company" && !before.has(p.id)).map((p) => p.id)) : [];
  return { open: open.id, pieces_art: `map/${source.world}/pieces/${language}`, sheets, fresh };
}

/** Whether two maps draw the same: `fresh` aside. */
export function sameMap(a: SeatMap | undefined, b: SeatMap): boolean {
  return a !== undefined && JSON.stringify({ ...a, fresh: [] }) === JSON.stringify({ ...b, fresh: [] });
}

/** Every art path a map names: its bases, and each piece in both themes. */
export function mapArt(map: SeatMap): string[] {
  return map.sheets.flatMap((s) => [s.base.light, s.base.dark, ...s.pieces.flatMap((p) => [`${map.pieces_art}/light/${p.id}.webp`, `${map.pieces_art}/dark/${p.id}.webp`])]);
}
