// Projections of the Wend relief. Two steps, both plain functions, so the painting and the vector layer
// (pins, roads, the party's route) always go through the same numbers:
// 1. Frame: turn the map by `angle` degrees counter-clockwise on the sheet (the world keeps its north; the
//    sheet's N arrow turns). Sheet coordinates (u, v) are relief units, v down the sheet.
// 2. Projection: sheet x stays exact (screen u = u), and each sheet row v goes to screen y = G(v) - S(v) * height.
//    Front-to-back column rendering, so hills hide what is behind them. High ground belongs at the back (top).
//   plan     G = v,              S = 0               strict plan from above (option A)
//   oblique  G = v,              S = k               plan oblique relief, Jenny and Patterson 2007 (option B)
//   skyline  G = int cos a(v),   S = k + ex*sin a    B, and only the band above `cut` tilts up to a horizon
//                                                    (Lev 11-28: B plus E's skyline)
//   horizon  G = int cos a(v),   S = ex * sin a(v)   tilt grows from the bottom edge to the top (option E)
import { launch, readFileSync } from "./lib.ts";

export interface Proj { mode: string; ex: number; aSouth: number; aNorth: number; k: number; top: number; cut?: number }
export const DEFAULTS: Record<string, Proj> = {
  plan: { mode: "plan", ex: 0, aSouth: 0, aNorth: 0, k: 0, top: 0 },
  oblique: { mode: "oblique", ex: 1, aSouth: 0, aNorth: 0, k: 0.043, top: 40 },          // k: relief units of lift per metre
  horizon: { mode: "horizon", ex: 0.045, aSouth: 8, aNorth: 72, k: 0, top: 120 },
  skyline: { mode: "skyline", ex: 0.06, aSouth: 0, aNorth: 78, k: 0.043, top: 90, cut: 80 },
};
export const MAP: [number, number] = [1000, 1500]; // relief units; 1 mile = 14

export interface Frame { angle: number; W: number; H: number; pad: Pad; toSheet(X: number, Y: number): [number, number]; toMap(u: number, v: number): [number, number] }
export type Pad = [number, number, number, number]; // left, top, right, bottom: empty sheet around the turned map
export function frame(angle = 0, pad: Pad = [0, 0, 0, 0]): Frame {
  const t = (angle * Math.PI) / 180, c = Math.cos(t), s = Math.sin(t), [w, h] = MAP;
  const r = (x: number) => Math.round(x * 1e9) / 1e9;
  const Wm = r(Math.abs(w * c) + Math.abs(h * s)), Hm = r(Math.abs(w * s) + Math.abs(h * c)), cx = w / 2, cy = h / 2;
  const [pl, pt, pr, pb] = pad;
  return {
    angle, W: Wm + pl + pr, H: Hm + pt + pb, pad,
    toSheet: (X, Y) => [pl + Wm / 2 + (X - cx) * c + (Y - cy) * s, pt + Hm / 2 - (X - cx) * s + (Y - cy) * c],
    toMap: (u, v) => [cx + (u - pl - Wm / 2) * c - (v - pt - Hm / 2) * s, cy + (u - pl - Wm / 2) * s + (v - pt - Hm / 2) * c],
  };
}

// Screen y (relief units, before the top margin) of sheet row v, and the lift per metre at that row.
export function rowFns(p: Proj, H: number) {
  const a = (v: number) => {
    if (p.mode === "skyline") { const t = Math.max(0, 1 - v / (p.cut ?? 80)); return (p.aNorth * t * t * Math.PI) / 180; }
    const t = 1 - v / H; return ((p.aSouth + (p.aNorth - p.aSouth) * t * t) * Math.PI) / 180;
  };
  const tilt = p.mode === "horizon" || p.mode === "skyline";
  const G = new Float64Array(Math.ceil(H * 4) + 1);
  for (let i = 1; i < G.length; i++) { const v = i / 4; G[i] = tilt ? G[i - 1] + Math.cos(a(v)) / 4 : v; }
  const g = (v: number) => G[Math.max(0, Math.min(G.length - 1, Math.round(v * 4)))];
  const s = (v: number) => (p.mode === "horizon" ? p.ex * Math.sin(a(v)) : p.mode === "skyline" ? p.k + p.ex * Math.sin(a(v)) : p.mode === "oblique" ? p.k : 0);
  return { g, s, height: g(H) + p.top };
}

export type Heights = { data: Float64Array; rows: number; cols: number };
export function readNpy(file: string): Heights {
  const buf = readFileSync(file);
  const hlen = buf.readUInt16LE(8), header = buf.subarray(10, 10 + hlen).toString();
  const [rows, cols] = header.match(/\((\d+), (\d+)\)/)!.slice(1).map(Number);
  const data = new Float64Array(buf.buffer.slice(buf.byteOffset + 10 + hlen, buf.byteOffset + 10 + hlen + rows * cols * 8));
  return { data, rows, cols };
}

// Height in metres at relief point (X, Y), bilinear, sea and off-map clamped to 0.
export function heightAt(h: Heights, X: number, Y: number) {
  if (X < 0 || Y < 0 || X > MAP[0] || Y > MAP[1]) return 0;
  const fx = Math.max(0, Math.min(h.cols - 1.001, X / 2)), fy = Math.max(0, Math.min(h.rows - 1.001, Y / 2));
  const x0 = Math.floor(fx), y0 = Math.floor(fy), dx = fx - x0, dy = fy - y0, at = (r: number, c: number) => Math.max(0, h.data[r * h.cols + c]);
  return (at(y0, x0) * (1 - dx) + at(y0, x0 + 1) * dx) * (1 - dy) + (at(y0 + 1, x0) * (1 - dx) + at(y0 + 1, x0 + 1) * dx) * dy;
}

// A map point to the screen, in relief units. Pins and roads go through this.
export type HeightFn = (X: number, Y: number) => number; // metres at a map point, off-map included
export function projectPoint(p: Proj, f: Frame, h: Heights, X: number, Y: number, hf?: HeightFn): [number, number] {
  const [u, v] = f.toSheet(X, Y), r = rowFns(p, f.H);
  return [u, p.top + r.g(v) - r.s(v) * (hf ? hf(X, Y) : heightAt(h, X, Y))];
}

// colour: a plan picture of map box `src` (map units, north up). The result shows sheet columns
// [inBox.u, +w) and screen rows [outY, outY + outH), at `scale` px a unit. Defaults: the whole sheet.
export async function renderProjection(p: Proj, f: Frame, colour: { png: string; box: [number, number, number, number] }, npy: string,
  scale = 2, inBox?: [number, number, number, number], outY = 0, outH?: number,
  opts: { fills?: { box: [number, number, number, number]; color: string }[]; height?: HeightFn;
    feathers?: { x0: number; x1: number; color: string }[] } = {}): Promise<Buffer> {
  const h = readNpy(npy), r = rowFns(p, f.H);
  const [iu, iv, iw, ih] = inBox ?? [0, 0, f.W, f.H];
  const W = Math.round(iw * scale), Hin = Math.round(ih * scale), Hout = Math.ceil((outH ?? r.height) * scale);
  const gRow = new Float64Array(Hin), sRow = new Float64Array(Hin);
  for (let i = 0; i < Hin; i++) { const v = iv + (i + 0.5) / scale; gRow[i] = (p.top + r.g(v) - outY) * scale; sRow[i] = r.s(v) * scale; }
  // heights on the sheet grid, sampled through the frame
  const Hs = new Float32Array(W * Hin);
  for (let i = 0; i < Hin; i++) for (let j = 0; j < W; j++) { const [X, Y] = f.toMap(iu + (j + 0.5) / scale, iv + (i + 0.5) / scale); Hs[i * W + j] = opts.height ? opts.height(X, Y) : heightAt(h, X, Y); }
  const [cu, cv] = f.toSheet(MAP[0] / 2, MAP[1] / 2);
  const b = await launch(); const page = await b.newPage();
  const src = "data:image/png;base64," + readFileSync(colour.png).toString("base64");
  const hsB64 = Buffer.from(Hs.buffer).toString("base64");
  const out: string = await page.evaluate(async ({ src, W, Hin, Hout, gRow, sRow, hsB64, scale, iu, iv, cu, cv, angle, box, mapC, fills, feathers }: any) => {
    const raw = Uint8Array.from(atob(hsB64), ch => ch.charCodeAt(0)); const Hs = new Float32Array(raw.buffer);
    const img = new Image(); img.src = src; await img.decode();
    const ci = document.createElement("canvas"); ci.width = W; ci.height = Hin;
    const cx = ci.getContext("2d")!; cx.fillStyle = "#ece6d8"; cx.fillRect(0, 0, W, Hin);
    for (const fl of fills) { cx.fillStyle = fl.color; cx.fillRect((fl.box[0] - iu) * scale, (fl.box[1] - iv) * scale, fl.box[2] * scale, fl.box[3] * scale); }
    cx.translate((cu - iu) * scale, (cv - iv) * scale); cx.rotate((-angle * Math.PI) / 180);
    cx.drawImage(img, (box[0] - mapC[0]) * scale, (box[1] - mapC[1]) * scale, box[2] * scale, box[3] * scale);
    cx.setTransform(1, 0, 0, 1, 0, 0);
    for (const fe of feathers) { // soften a seam between the map and a pad: full colour at x0, clear at x1
      const a = (fe.x0 - iu) * scale, z = (fe.x1 - iu) * scale, gr = cx.createLinearGradient(a, 0, z, 0);
      gr.addColorStop(0, fe.color); gr.addColorStop(1, fe.color + "00"); cx.fillStyle = gr;
      cx.fillRect(Math.min(a, z), 0, Math.abs(z - a), Hin);
    }
    const inp = cx.getImageData(0, 0, W, Hin).data;
    const co = document.createElement("canvas"); co.width = W; co.height = Hout;
    const ox = co.getContext("2d")!; const outImg = ox.createImageData(W, Hout); const o = outImg.data;
    for (let i = 0; i < o.length; i += 4) { o[i] = 236; o[i + 1] = 230; o[i + 2] = 216; o[i + 3] = 255; } // paper above the horizon
    for (let c = 0; c < W; c++) {
      let ybuf = Hout;
      for (let r = Hin - 1; r >= 0; r--) {               // bottom of the sheet (front) to top (back)
        const sy = Math.floor(gRow[r] - sRow[r] * Hs[r * W + c]);
        if (sy < ybuf) {
          const k = (r * W + c) * 4, top = Math.max(0, sy);
          for (let y = top; y < ybuf; y++) { const j = (y * W + c) * 4; o[j] = inp[k]; o[j + 1] = inp[k + 1]; o[j + 2] = inp[k + 2]; }
          ybuf = top; if (ybuf === 0) break;
        }
      }
    }
    ox.putImageData(outImg, 0, 0); return co.toDataURL("image/png");
  }, { src, W, Hin, Hout, gRow: Array.from(gRow), sRow: Array.from(sRow), hsB64, scale, iu, iv, cu, cv, angle: f.angle, box: colour.box, mapC: [MAP[0] / 2, MAP[1] / 2], fills: opts.fills ?? [], feathers: opts.feathers ?? [] });
  await b.close();
  return Buffer.from(out.split(",")[1], "base64");
}

// A few decided places and the river, to show the vector layer landing on the projected relief.
export const PINS: [string, number, number][] = [
  ["Wendford", 425, 350], ["Pell's mill", 429, 337], ["Highsteads", 420, 210], ["Barrow Oak", 431, 186], ["Nine Maidens", 300, 92],
  ["Millbeck bridge", 430, 520], ["Midwend", 432, 715], ["Saltmouth", 455, 912], ["Old Light", 442, 926], ["gallows", 440, 1106],
];
export const RIVER: [number, number][] = [[528, 118], [528, 150], [528, 175], [528, 205], [528, 235], [528, 265], [528, 295], [512, 316], [494, 334], [470, 340], [448, 336], [434, 336], [430, 350], [445, 430], [452, 520], [448, 600], [440, 700], [458, 790], [462, 860], [455, 905], [452, 930]];
