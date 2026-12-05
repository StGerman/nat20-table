// Sketch glyphs for the control picture: small upright drawings of what stands at each place,
// in relief units (1 mile = 14). The painter redraws each one as a miniature at the same spot.
import type { Glyph } from "./lib.ts";

const INK = "#2b2620", PAPER = "#f3ecdc", WATER = "#5b7f92";
const sw = 0.32;

// Deterministic scatter, so the same view always gives the same control picture.
function rng(seed: number) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32); }

function house(x: number, y: number, s: number): string {
  // body and pitched roof, standing on (x, y)
  return `<path d="M${x - s},${y} h${2 * s} v${-1.1 * s} h${-2 * s} z" fill="${PAPER}" stroke="${INK}" stroke-width="${sw}"/>` +
    `<path d="M${x - 1.25 * s},${y - 1.1 * s} L${x},${y - 2.2 * s} L${x + 1.25 * s},${y - 1.1 * s} z" fill="#8a7a62" stroke="${INK}" stroke-width="${sw}"/>`;
}
function tree(x: number, y: number, s: number): string {
  return `<path d="M${x},${y} v${-1.4 * s}" stroke="${INK}" stroke-width="${sw * 1.4}"/>` +
    `<circle cx="${x}" cy="${y - 2.2 * s}" r="${1.2 * s}" fill="#6d7458" stroke="${INK}" stroke-width="${sw}"/>`;
}
function stone(x: number, y: number, w: number, h: number): string {
  return `<path d="M${x - w / 2},${y} L${x - w / 2.4},${y - h} Q${x},${y - h * 1.12} ${x + w / 2.4},${y - h} L${x + w / 2},${y} z" fill="#b8ad98" stroke="${INK}" stroke-width="${sw}"/>`;
}
function mound(x: number, y: number, r: number): string {
  return `<path d="M${x - r},${y} A${r},${0.65 * r} 0 0 1 ${x + r},${y} z" fill="#9c8f70" stroke="${INK}" stroke-width="${sw}"/>`;
}

export function glyphSvg(g: Glyph): string {
  const [x, y] = g.at;
  switch (g.kind) {
    case "village": {
      const n = g.n ?? 12, r = g.r ?? 8, rand = rng(Math.round(x * 31 + y)), pts: [number, number][] = [];
      for (let i = 0; pts.length < n && i < 500; i++) {
        const a = rand() * Math.PI * 2, d = Math.sqrt(rand()) * r, p: [number, number] = [x + Math.cos(a) * d, y + Math.sin(a) * d * 0.8];
        if (pts.every(q => Math.hypot(q[0] - p[0], q[1] - p[1]) > 2.6)) pts.push(p);
      }
      pts.sort((a, b) => a[1] - b[1]); // back to front
      return pts.map(p => house(p[0], p[1], 1.0)).join("");
    }
    case "mill":
      return house(x, y, 1.7) +
        `<circle cx="${x + 2.6}" cy="${y - 1.1}" r="1.5" fill="none" stroke="${INK}" stroke-width="${sw * 1.4}"/>` +
        [0, 45, 90, 135].map(a => { const c = Math.cos(a * Math.PI / 180) * 1.5, s = Math.sin(a * Math.PI / 180) * 1.5; return `<path d="M${x + 2.6 - c},${y - 1.1 - s} L${x + 2.6 + c},${y - 1.1 + s}" stroke="${INK}" stroke-width="${sw}"/>`; }).join("");
    case "farm":
      return `<rect x="${x - 3.2}" y="${y - 0.6}" width="6.4" height="2.4" fill="none" stroke="${INK}" stroke-width="${sw}" stroke-dasharray="0.6 0.5"/>` +
        house(x - 0.9, y, 1.2) + house(x + 1.9, y + 0.6, 0.8) + tree(x - 3.4, y + 0.4, 0.6);
    case "stones": {
      const n = g.n ?? 9, r = g.r ?? 2.6; let s = "";
      const pts = Array.from({ length: n }, (_, i) => { const a = (i / n) * Math.PI * 2; return [x + Math.cos(a) * r, y + Math.sin(a) * r * 0.55] as [number, number]; });
      pts.sort((a, b) => a[1] - b[1]).forEach(p => { s += stone(p[0], p[1], 0.7, 1.7); });
      return s;
    }
    case "stone":
      return stone(x, y, 1.0, 3.0);
    case "mound":
      return mound(x, y, g.r ?? 3) + tree(x, y - 1.7, 1.3);
    case "barrows":
      return [[-4, -3], [3, -5], [6, 1], [-1, 3]].map(([dx, dy]) => mound(x + dx, y + dy, 2.2)).join("");
    case "fire_ring": {
      let s = ""; // cold: grass in the middle, no embers (lore: nobody has lit it in living memory; Zoya 9)
      for (let i = 0; i < 8; i++) { const a = (i / 8) * Math.PI * 2; s += `<circle cx="${x + Math.cos(a) * 1.8}" cy="${y + Math.sin(a) * 1.0}" r="0.42" fill="#b8ad98" stroke="${INK}" stroke-width="${sw * 0.8}"/>`; }
      return s;
    }
    case "town": {
      const r = g.r ?? 9;
      return `<ellipse cx="${x}" cy="${y - 1}" rx="${r + 1}" ry="${(r + 1) * 0.7}" fill="none" stroke="${INK}" stroke-width="${sw * 2}"/>` +
        glyphSvg({ kind: "village", at: [x, y], n: g.n ?? 18, r }) + `<path d="M${x + r * 0.2},${y - 1} v-4.5 h1.6 v4.5" fill="#b8ad98" stroke="${INK}" stroke-width="${sw}"/>`;
    }
    case "bridge":
      return `<path d="M${x - 3},${y} Q${x},${y - 2.4} ${x + 3},${y}" fill="none" stroke="${INK}" stroke-width="${sw * 2.4}"/>`;
    case "spring":
      return `<ellipse cx="${x}" cy="${y}" rx="1.6" ry="0.9" fill="${WATER}" stroke="${INK}" stroke-width="${sw}"/>` + stone(x - 2.0, y + 0.3, 0.7, 1.2) + stone(x + 2.0, y + 0.2, 0.7, 1.0);
  }
}

// Plain surveyor's signs, flat on the ground in the map's own brown ink (Stas 11-28, item 5: the painted
// miniatures clashed with the margin doodles). Houses as block plans, everything small as a dot or a ring; the
// pictures are left to the Dead Man's pencil.
const SIGN = "#3b2c1e";
function block(x: number, y: number, w: number, h: number, a: number): string {
  return `<rect x="${x - w / 2}" y="${y - h / 2}" width="${w}" height="${h}" transform="rotate(${a} ${x} ${y})" fill="${SIGN}" opacity=".88"/>`;
}
const ring = (x: number, y: number, rx: number, ry: number, w = sw) => `<ellipse cx="${x}" cy="${y}" rx="${rx}" ry="${ry}" fill="none" stroke="${SIGN}" stroke-width="${w}"/>`;
const dot = (x: number, y: number, r: number) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${SIGN}"/>`;

export function signSvg(g: Glyph): string {
  const [x, y] = g.at;
  switch (g.kind) {
    case "village": {
      const n = g.n ?? 12, r = g.r ?? 8, rand = rng(Math.round(x * 31 + y)), pts: [number, number][] = [];
      for (let i = 0; pts.length < n && i < 500; i++) {
        const a = rand() * Math.PI * 2, d = Math.sqrt(rand()) * r, p: [number, number] = [x + Math.cos(a) * d, y + Math.sin(a) * d * 0.8];
        if (pts.every(q => Math.hypot(q[0] - p[0], q[1] - p[1]) > 2.2)) pts.push(p);
      }
      return pts.map(p => block(p[0], p[1], 1.3 + rand() * 0.6, 0.8 + rand() * 0.3, (rand() - 0.5) * 50)).join("");
    }
    case "mill":   // the house and the wheel sign beside it
      return block(x, y - 0.6, 2.2, 1.3, -8) + ring(x + 2.2, y - 0.6, 0.8, 0.8, sw * 1.2) + dot(x + 2.2, y - 0.6, 0.22);
    case "farm":
      return block(x - 0.4, y, 1.7, 0.95, 6) + block(x + 1.1, y + 0.9, 0.9, 1.3, 6);
    case "stones": {
      const n = g.n ?? 9, r = g.r ?? 2.6;
      return Array.from({ length: n }, (_, i) => { const a = (i / n) * Math.PI * 2; return dot(x + Math.cos(a) * r, y + Math.sin(a) * r * 0.7, 0.3); }).join("");
    }
    case "stone":
      return dot(x, y, 0.5);
    case "mound":  // a barrow with a tree on it: a ring and a tree in plan (the Dead Man's oak drawing was tried and cut, Stas 11-28)
      return ring(x, y, 2.0, 1.4) + ring(x, y - 0.1, 0.75, 0.75, sw * 0.9) + dot(x, y - 0.1, 0.2);
    case "barrows":
      return [[3, -5], [6, 1], [-1, 3]].map(([dx, dy]) => ring(x + dx, y + dy, 1.3, 0.9)).join(""); // the fourth, biggest is the oak's barrow (the mound sign)
    case "fire_ring": // no sign: the Dead Man's drawing of it is its mark (Zoya round three, doodles.json d_ring_hands)
      return "";
    case "town": {
      const r = g.r ?? 9;
      return `<ellipse cx="${x}" cy="${y}" rx="${r + 1.2}" ry="${(r + 1.2) * 0.8}" fill="none" stroke="${SIGN}" stroke-width="${sw * 1.6}" stroke-dasharray="1.2 .6"/>` +
        signSvg({ kind: "village", at: [x, y], n: g.n ?? 18, r });
    }
    case "bridge":
      return `<path d="M${x - 2.4},${y - 1.3} l.6 .5 h3.6 l.6 -.5 M${x - 2.4},${y + 1.3} l.6 -.5 h3.6 l.6 .5" fill="none" stroke="${SIGN}" stroke-width="${sw * 1.6}"/>`;
    case "spring":
      return `<circle cx="${x}" cy="${y}" r="0.8" fill="${WATER}" stroke="${SIGN}" stroke-width="${sw * 0.8}"/>`;
  }
  return "";
}
