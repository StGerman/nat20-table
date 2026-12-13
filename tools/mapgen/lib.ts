// DEPRECATED(CON-60): the whole of `tools/mapgen/` moves, as it is, to the new repository nat20-studio (Stas's card 2026-12-11); no Rust port.
// Shared helpers for the map bake (MAP-40): paths, JSON, Playwright. Run with `npm run map:bake`.
import { createRequire } from "node:module";
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");

/** Chromium for the bake; PAGE_CHROMIUM names another build, as for the page's e2e tests. */
export const launch = () => chromium.launch(process.env.PAGE_CHROMIUM ? { executablePath: process.env.PAGE_CHROMIUM } : {});

export const HERE = dirname(fileURLToPath(import.meta.url));
export const OUT = join(HERE, "out");

export type Box = [number, number, number, number]; // x, y, w, h

export interface Glyph {
  kind: "village" | "mill" | "farm" | "stones" | "stone" | "mound" | "barrows" | "fire_ring" | "spring" | "town" | "bridge";
  at: [number, number];
  n?: number;     // houses in a village, stones in a ring
  r?: number;     // radius in relief units
  note?: string;  // what stands there, for the prompt
}

export interface View {
  title: string;
  relief: string;          // the coastgen SVG, relative to tools/mapgen
  viewBox: Box;            // crop in relief units (1 mile = 14)
  px: [number, number];    // control render size
  aspect: string;          // FLUX aspect_ratio
  keep: number[][];        // [from, to] ranges of relief layers to keep (indices of the root's children)
  roads: number[][];       // relief layers that are roads: drawn as plain tracks
  glyphs: Glyph[];
  glyphScale?: number;     // miniatures drawn larger than life, so they read at this scale
  angle?: number;          // turn of the map on the sheet, degrees counter-clockwise (-90 = the world of decision 0102)
  pad?: [number, number, number, number]; // empty sheet around the turned map: left, top, right, bottom (relief units)
  sheetBox?: Box;          // area views in a turned world: the window in sheet units of frame(angle); viewBox is then unused
  content: string;         // what the view shows, for the prompt
}

export const readJson = <T>(p: string): T => JSON.parse(readFileSync(p, "utf8")) as T;
export const ensureDir = (p: string) => { mkdirSync(p, { recursive: true }); return p; };
export const inMapgen = (p: string) => join(HERE, p);
/** Whether the module at `url` is the script node was started with: compares paths, so a checkout path with spaces still runs. */
export const isMain = (url: string) => process.argv[1] !== undefined && fileURLToPath(url) === resolve(process.argv[1]);
export { readFileSync, writeFileSync, existsSync, join, resolve };
