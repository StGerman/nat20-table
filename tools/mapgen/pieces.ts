// The app's map (MAP-40, design §5.1 and §10.10): bare bases and baked pieces, per sheet, language and theme.
// A base carries no sign, name, note, drawing or track to a place the party may not know; everything else is a
// cut-out the app lays over it by id, at the box `layout.json` gives. The dark theme is the light bake with its
// lightness turned over and its paper drawn toward slate, so each hand keeps its own hue (design §6.2).
// Writes worlds/wend/sheets/{area,region}-{light,dark}.webp, pieces/<lang>/<theme>/<id>.webp and layout.json.
// Usage: npm run map:pieces   (about two minutes; PAGE_CHROMIUM names another Chromium build). Commit its output.
import { mkdirSync, rmSync } from "node:fs";
import { launch, readJson, readFileSync, writeFileSync, join, HERE } from "./lib.ts";
import { workingCopy } from "./working.ts";
import { marginNotes, type NotePiece } from "./notes.ts";
import { wordsHash } from "./words.ts";

const K = 0.043;
const WORLD = join(HERE, "..", "..", "worlds", "wend");
const SHEETS = join(WORLD, "sheets");
const VIEWS: Record<string, string> = { area: "wendford-area-turned", region: "wend-region" };
const LANGS = ["en", "ru"] as const;
const THEMES = ["light", "dark"] as const;
const PAPER = "#efe5cf";

type Piece = { id: string; kind: string; box: [number, number, number, number]; png: string; hand?: string; note?: string; place?: string; label?: string };

/** The deed sets that between them put every company line and drawing on the sheet once: lines over one note are
 *  alternatives, so state i takes the i-th of each; the first state is the start, for drawings the company covers. */
function states(): string[][] {
  const notes = readJson<{ notes: any[] }>(join(WORLD, "margin-notes.json")).notes.filter(n => n.hand === "company");
  const groups = new Map<string, string[]>();
  for (const n of notes) { const g = groups.get(n.over ?? n.id) ?? []; if (!g.includes(n.when)) g.push(n.when); groups.set(n.over ?? n.id, g); }
  const most = Math.max(...[...groups.values()].map(g => g.length));
  return [[], ...Array.from({ length: most }, (_, i) => [...new Set([...groups.values()].map(g => g[i % g.length]))])];
}

const data = (png: Buffer) => "data:image/png;base64," + png.toString("base64");

async function bake() {
  const views = readJson<Record<string, any>>(join(HERE, "views.json"));
  const words = wordsHash(WORLD);
  const browser = await launch(), page = await browser.newPage();
  // image work in the page: a road cut from two sheets, the dark turn, WebP
  const road = (withRoad: string, bare: string) => page.evaluate(async ({ withRoad, bare }: any) => {
    const load = async (s: string) => { const i = new Image(); i.src = s; await i.decode(); const c = document.createElement("canvas");
      c.width = i.width; c.height = i.height; const x = c.getContext("2d")!; x.drawImage(i, 0, 0); return x.getImageData(0, 0, i.width, i.height); };
    const a = await load(withRoad), b = await load(bare), W = a.width, H = a.height;
    let x0 = W, y0 = H, x1 = 0, y1 = 0;
    const alpha = new Uint8ClampedArray(W * H);
    for (let i = 0; i < W * H; i++) { const d = Math.abs(a.data[i * 4] - b.data[i * 4]) + Math.abs(a.data[i * 4 + 1] - b.data[i * 4 + 1]) + Math.abs(a.data[i * 4 + 2] - b.data[i * 4 + 2]);
      if (d < 12) continue; alpha[i] = Math.min(255, d * 3); const x = i % W, y = (i - x) / W;
      x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); }
    if (x1 < x0) return null;
    const w = x1 - x0 + 1, h = y1 - y0 + 1, c = document.createElement("canvas"); c.width = w; c.height = h;
    const ctx = c.getContext("2d")!, out = ctx.createImageData(w, h);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const s = (y + y0) * W + x + x0, t = (y * w + x) * 4;
      out.data[t] = a.data[s * 4]; out.data[t + 1] = a.data[s * 4 + 1]; out.data[t + 2] = a.data[s * 4 + 2]; out.data[t + 3] = alpha[s]; }
    ctx.putImageData(out, 0, 0);
    return { box: [x0, y0, w, h], png: c.toDataURL("image/png") };
  }, { withRoad, bare });
  // the dark turn: HSL lightness turned over (c + 255 - max - min keeps hue and saturation), then whatever came out
  // dark (the paper) drawn toward slate #2e333d; the pencil comes out warm light grey and the ink pale blue
  const webp = (png: string, dark: boolean, q = 0.85) => page.evaluate(async ({ png, dark, q }: any) => {
    const i = new Image(); i.src = png; await i.decode(); const c = document.createElement("canvas"); c.width = i.width; c.height = i.height;
    const x = c.getContext("2d")!; x.drawImage(i, 0, 0);
    if (dark) { const im = x.getImageData(0, 0, c.width, c.height), d = im.data, slate = [46, 51, 61], paper = [48, 38, 16];
      for (let j = 0; j < d.length; j += 4) { const r = d[j], g = d[j + 1], b = d[j + 2], k = 255 - Math.max(r, g, b) - Math.min(r, g, b);
        const o = [r + k, g + k, b + k], L = (Math.max(...o) + Math.min(...o)) / 2, w = Math.max(0, Math.min(1, (170 - L) / (170 - 34)));
        for (let ch = 0; ch < 3; ch++) d[j + ch] = o[ch] + (slate[ch] - paper[ch]) * w; }
      x.putImageData(im, 0, 0); }
    return c.toDataURL("image/webp", q);
  }, { png, dark, q });
  const save = (file: string, uri: string) => { mkdirSync(join(file, ".."), { recursive: true }); writeFileSync(file, Buffer.from(uri.split(",")[1], "base64")); };

  rmSync(join(SHEETS, "pieces"), { recursive: true, force: true });
  const layout: any = { _comment: "The party map's layout (MAP-40), written by npm run map:pieces: each sheet's name for the switch (per language), size and bases, and per language every piece's id, kind and box (x, y, w, h in sheet px). A piece's file is pieces/<lang>/<theme>/<id>.webp. place: the place whose discovery shows a sign, road or name; note: the margin note a line, strike, caption, drawing or leader belongs to (a strike belongs to the note it crosses, and hand is the striker's); label: its words, for VoiceOver. words: a hash of the notes' and names' words laid out.", words, sheets: {} };
  for (const [sheet, view] of Object.entries(VIEWS)) {
    const v = views[view], placeOf = new Map<string, string>(v.glyphs.map((g: any) => [g.note ?? g.kind, g.place ?? g.tie]));
    await workingCopy(view, K, true, true);                       // the fullest sheet: notes.ts lays out against it
    const bare = await workingCopy(view, K, false, true, { bare: true });
    const signs = await workingCopy(view, K, true, true, { signPieces: true });
    const common: Piece[] = signs.pieces.map(p => ({ id: `${sheet}.sign.${p.i}`, kind: "sign", place: p.place, box: p.box, png: data(p.png) }));
    for (const [i, place] of Object.entries<string>(v.hiddenRoads ?? {})) {
      const withRoad = await workingCopy(view, K, false, true, { bare: true, roads: [Number(i)] });
      const cut = await road(data(readFileSync(withRoad.png)), data(readFileSync(bare.png)));
      if (cut) common.push({ id: `${sheet}.road.${place}`, kind: "road", place, box: cut.box as any, png: cut.png });
    }
    const size = await page.evaluate(async (s: string) => { const i = new Image(); i.src = s; await i.decode(); return [i.width, i.height]; }, data(readFileSync(bare.png)));
    layout.sheets[sheet] = { name: v.name, size, base: { light: `${sheet}-light.webp`, dark: `${sheet}-dark.webp` }, pieces: {} };
    for (const theme of THEMES) save(join(SHEETS, `${sheet}-${theme}.webp`), await webp(data(readFileSync(bare.png)), theme === "dark"));
    for (const lang of LANGS) {
      const byId = new Map<string, Piece>();
      for (const deeds of states()) {
        const { parts } = await marginNotes(view, K, true, lang, deeds, false, true, true) as { parts: NotePiece[] };
        for (const p of parts) { const id = `${sheet}.${p.id}`; if (byId.has(id)) continue;
          byId.set(id, { id, kind: p.kind, box: p.box, png: p.png, hand: p.hand === "party" ? "company" : p.hand, note: p.note,
            place: p.kind === "name" ? placeOf.get(p.key!.slice(5)) : undefined, label: p.text }); }
      }
      const all = [...common, ...byId.values()];
      for (const theme of THEMES) for (const p of all) save(join(SHEETS, "pieces", lang, theme, `${p.id}.webp`), await webp(p.png, theme === "dark", 0.9));
      layout.sheets[sheet].pieces[lang] = all.map(({ png, ...meta }) => Object.fromEntries(Object.entries(meta).filter(([, x]) => x !== undefined)));
    }
  }
  await browser.close();
  writeFileSync(join(SHEETS, "layout.json"), JSON.stringify(layout, null, 1) + "\n");
  return layout;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const layout = await bake();
  for (const [s, x] of Object.entries<any>(layout.sheets)) console.log(s, x.size, Object.entries<any>(x.pieces).map(([l, p]) => `${l}: ${p.length} pieces`).join(", "));
}
