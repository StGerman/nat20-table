// The screen's rules that are not the reducer's (CON-42; nat20-app system design §6.1): what «Где
// все» shows and where each name sits on the yard, and how «Лист» reads the seat's sheet. Pure, so
// the page draws from it and the golden script writes it: the app's Swift port is checked against
// the same values. `screenOf` is the whole screen as the goldens hold it. No DOM, no clock.
import type { TableEvent } from "../table/types.ts";
import { chromeOf, named, shownName, ui, type Chrome } from "./chrome.ts";
import { ME_SPOTS, PLACE_SPOTS, placeLabels, TOKEN_SPOTS } from "./labels.ts";
import { meOf, type PageView } from "./reduce.ts";

type Positions = NonNullable<NonNullable<PageView["situation"]>["positions"]>;
type Creature = NonNullable<Extract<TableEvent, { kind: "situation" }>["situation"]>["creatures"][number];

/** What «Где все» shows now: the yard in a fight or wherever positions came, else the road. */
export type Looks = { kind: "yard"; positions: Positions } | { kind: "road"; map: string[] };

export function lensOf(view: PageView): Looks | undefined {
  const s = view.situation;
  const positions = s?.positions;
  const road = s?.situation?.road?.map;
  if (positions && (s?.situation?.mode === "combat" || !road)) return { kind: "yard", positions };
  if (road && road.length > 0) return { kind: "road", map: road };
  return undefined;
}

/** A name on the yard: where its baseline starts and how it is anchored, in the yard's feet from its top left. */
export interface Label {
  x: number;
  y: number;
  anchor: "middle" | "start" | "end";
}

/** One standing on the yard, as the lens draws it. */
export interface YardToken {
  handle: string;
  name: string;
  /** The engine's name for its kind, for its face. */
  kind?: string;
  x: number;
  y: number;
  /** Its side, `gone` once the panel no longer lists it, and ` down` when it is down. */
  cls: string;
  /** The hover title: the name, and the health band the panel shows. */
  title: string;
  label: Label & { text: string };
}

/** The yard drawn from the engine's positions and the scene's anchors, in feet, north up. */
export interface Yard {
  /** The yard's size in feet. */
  width: number;
  height: number;
  /** How far the human may still walk this turn, drawn as a ring; 0 for none. */
  walk: number;
  me: YardToken;
  who: YardToken[];
  anchors: Array<{ id: string; name: string; x: number; y: number; label: Label }>;
}

/** The yard for the lens: every mark in the yard's feet, and each name where no other name or mark covers it (Stas, 2026-11-21). */
export function yardOf(view: PageView, p: Positions): Yard {
  const words = ui(view);
  const s = view.situation?.situation;
  const me = view.hello?.handle ?? "";
  const who = Object.entries(p.creatures).map(([handle, at]) => ({ handle, at, c: s?.creatures.find((x) => x.handle === handle) }));
  const budget = view.dock.form === "moves" && view.dock.prompt.kind === "combat_turn" ? view.dock.options?.budget : undefined;
  const walk = budget?.movement_ft ?? 0;
  const xs = [p.me.x_ft - walk, p.me.x_ft + walk, ...who.map((w) => w.at.x_ft), ...p.anchors.map((a) => a.position_ft.x_ft)];
  const ys = [p.me.y_ft - walk, p.me.y_ft + walk, ...who.map((w) => w.at.y_ft), ...p.anchors.map((a) => a.position_ft.y_ft)];
  const pad = 8;
  const [x0, x1, y0, y1] = [Math.min(...xs) - pad, Math.max(...xs) + pad, Math.min(...ys) - pad, Math.max(...ys) + pad];
  // North is up: the engine's y grows away from the viewer, the screen's grows down.
  const X = (x: number) => x - x0;
  const Y = (y: number) => y1 - y;
  const names = who.map(({ handle }) => shownName(view, s, handle));
  const placed = new Map(
    placeLabels(
      [
        { key: `who:${me}`, text: words.page.you, size: 1.3, x: X(p.me.x_ft), y: Y(p.me.y_ft), spots: ME_SPOTS },
        ...who.map(({ handle, at }, i) => ({ key: `who:${handle}`, text: names[i]!, size: 1.3, x: X(at.x_ft), y: Y(at.y_ft), spots: TOKEN_SPOTS })),
        ...p.anchors.map((a) => ({ key: `place:${a.id}`, text: a.name, size: 1.3, x: X(a.position_ft.x_ft), y: Y(a.position_ft.y_ft), spots: PLACE_SPOTS })),
      ],
      [{ x: X(p.me.x_ft), y: Y(p.me.y_ft), r: 1.9 }, ...who.map(({ at }) => ({ x: X(at.x_ft), y: Y(at.y_ft), r: 1.9 })), ...p.anchors.map((a) => ({ x: X(a.position_ft.x_ft), y: Y(a.position_ft.y_ft), r: 0.75 }))],
    ).map((l) => [l.key, l]),
  );
  const label = (key: string): Label => {
    const l = placed.get(key)!;
    return { x: l.x, y: l.y, anchor: l.anchor };
  };
  const token = (handle: string, name: string, at: { x_ft: number; y_ft: number }, cls: string, title: string, text: string, kind?: string): YardToken => ({
    handle,
    name,
    ...(kind !== undefined ? { kind } : {}),
    x: X(at.x_ft),
    y: Y(at.y_ft),
    cls,
    title,
    label: { ...label(`who:${handle}`), text },
  });
  const health = (c: Creature | undefined) => (c ? words.panel.health[c.health] : undefined);
  return {
    width: x1 - x0,
    height: y1 - y0,
    walk,
    me: token(me, named(view, me), p.me, "me", named(view, me), words.page.you),
    // One the panel no longer lists has left the fight: drawn faded where it was last.
    who: who.map(({ handle, at, c }, i) => token(handle, names[i]!, at, `${c?.side ?? "gone"}${!c || c.health === "down" ? " down" : ""}`, [names[i], health(c)].filter(Boolean).join(" · "), names[i]!, c?.kind)),
    anchors: p.anchors.map((a) => ({ id: a.id, name: a.name, x: X(a.position_ft.x_ft), y: Y(a.position_ft.y_ft), label: label(`place:${a.id}`) })),
  };
}

/** A row of «Лист»: the stats line as tiles (a word over its number), or a label over its parts. */
export type SheetRow = { tiles: Array<{ label: string; value: string }> } | { label?: string; parts: string[] };

/** «Лист» (design §5.2): the character sheet the seat showed last, read into its parts. */
export interface SheetView {
  /** The seat's first line, cut into the name and who the character is. */
  title?: string;
  sub?: string;
  /** No sheet yet, or one older than the character: «Лист» says a fresh one comes later. */
  later: boolean;
  rows: SheetRow[];
}

export function sheetOf(view: PageView): SheetView {
  const words = ui(view).page;
  const [head, ...rows] = (view.sheet?.text ?? "").split("\n").filter((r) => r.trim() !== "");
  const old = view.sheet !== undefined && view.sheet.me !== meOf(view);
  const me = view.situation?.situation?.me;
  // The seat's first line is the name, then who the character is: «Брен: человек, воин, уровень 2», "Bren, level 2 human fighter".
  const cut = head ? /^(.+?)(?::|,)\s+(.+)$/.exec(head) : null;
  const [title, sub] = cut ? [cut[1], cut[2]] : [head, undefined];
  return {
    ...(title !== undefined ? { title } : {}),
    ...(sub !== undefined ? { sub } : {}),
    later: !view.sheet || old,
    rows: !view.sheet
      ? []
      : rows.map((row): SheetRow => {
          // "Label: value" rows read as a label over their parts; the stats line is parts alone.
          const m = /^([^:·]{1,40}):\s+(.*)$/.exec(row);
          const parts = (m ? m[2]! : row).split(" · ");
          // The stats line («Здоровье 20 из 20 · Защита 19 · …») reads as tiles: a word over its number.
          const tiles = !m && parts.length > 1 ? parts.map((part) => /^(\D+?)\s+([-+]?\d.*)$/.exec(part)) : [];
          // The seat's sheet leads that line with Hit Points: on an old sheet they are the panel's, as
          // the capsule shows them, so the window never says two healths at once (Vera, 2026-11-21).
          if (tiles.length > 0 && tiles.every(Boolean)) return { tiles: tiles.map((t, j) => ({ label: t![1]!, value: j === 0 && old && me ? words.hp(me.hp, me.hp_max) : t![2]! })) };
          return { ...(m ? { label: m[1]! } : {}), parts };
        }),
  };
}

/** The whole screen as the goldens hold it: the reducer's view, the controls, the lens and «Лист». */
export interface Screen {
  view: PageView;
  chrome: Chrome;
  lens?: { road: string[] } | { yard: Yard };
  sheet: SheetView;
}

export function screenOf(view: PageView): Screen {
  const looks = lensOf(view);
  const lens = looks?.kind === "road" ? { road: looks.map } : looks ? { yard: yardOf(view, looks.positions) } : undefined;
  return { view, chrome: chromeOf(view), ...(lens ? { lens } : {}), sheet: sheetOf(view) };
}
