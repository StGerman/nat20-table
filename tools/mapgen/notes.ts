// Margin notes: the old stranger's map (Stas 2026-11-28; Lev's design notes/lev-margin-notes-2026-11-28.md, words by
// Zoya, read by Vera). An earlier traveller annotated this working copy in pencil; when the party learns better, the
// company strikes a note through and writes its own line beneath it, in ink. Data: worlds/wend/margin-notes.json, the file the engine reads.
//   hand: "stranger" (grey pencil, Bad Script) or "party" (blue-black ink, Caveat; Stas 2026-11-28); fonts SIL OFL 1.1, files in fonts/.
//   show: a stranger note shows "always" or once its place id is discovered.
//   when: a party note shows once its deed has been written.
//   over: the note this one is written beneath. A note is struck if and only if a showing note is over it.
// Each place's notes are laid out as one block beside the place, clear of the symbols, the roads and rivers, and each
// other, with a short pencil leader. Drawings (`drawing: true` in the same file; drawn by an image model in the project files, cleaned PNGs in input/drawings/) are laid out the same way, with
// no leader; the owner's mark sits at a fixed spot (sheetAt).
// Usage: NODE_USE_ENV_PROXY=1 node --experimental-strip-types notes.ts <view> [k] [--all] [--lang=en|ru] [--deeds=a,b]
//   --all: every place discovered (uses the -all sheet). --deeds: the deeds the party has written.
//   --freeze: lay out this (fullest) state afresh and save every block's place to out/<view>-notes-layout-<lang>-k<k>.json;
//   without it, saved places are reused, so nothing moves between states.
//   --signs: over the plain-signs sheet (working.ts --signs), with its own layout file; writes -working-notes-signs.
//   Writes out/<view>-working-notes[-signs][-all][-deeds]-<lang>-k<k>.png. NOTES=<file> reads another notes file.
import { launch, readJson, readFileSync, writeFileSync, existsSync, join, HERE, OUT, type View } from "./lib.ts";

const WORLD = join(HERE, "..", "..", "worlds", "wend");
import { frame, heightAt, projectPoint, readNpy, MAP, type HeightFn } from "./project.ts";

type Note = { id: string; hand: "stranger" | "party"; sheet?: "area" | "region"; at?: [number, number];
  show?: string; when?: string; over?: string; check?: string;
  away?: [number, number]; leader?: boolean; offset?: [number, number]; sheetAt?: [number, number]; en: string[]; ru: string[] };
type Doodle = { id: string; img?: string; hand: "stranger" | "party"; sheet: "area" | "region"; at: [number, number]; show?: string; when?: string;
  on?: string; over?: string; mark?: boolean; anchor?: [number, number]; flip?: boolean; exact?: boolean; scale?: number;
  caption_en?: string | string[] | null; caption_ru?: string | string[] | null }; // a caption of several lines is an array

const DISCOVERED = ["wendford", "pells_mill"]; // known from the start (Zoya, map round item 25)

/** The notes that show, grouped into one block per place: the root note, then each note written beneath it in turn. */
export function blocks(all: Note[], found: (place: string) => boolean, deeds: string[]) {
  let showing = all.filter(n => n.hand === "party" ? !!n.when && deeds.includes(n.when) : n.show === "always" || (!!n.show && found(n.show)));
  // a company line shows only beside a note that shows (Zoya: one board line per bridge line, exactly one applies)
  for (let ids = new Set<string>(); ;) { ids = new Set(showing.map(n => n.id));
    const kept = showing.filter(n => n.hand !== "party" || !n.over || ids.has(n.over)); if (kept.length === showing.length) break; showing = kept; }
  const ids = new Set(showing.map(n => n.id));
  const roots = showing.filter(n => !n.over);
  for (const n of showing) if (n.over && !ids.has(n.over)) throw new Error(`note ${n.id} is over ${n.over}, which is not showing`);
  return roots.map(root => { const chain = [root];
    for (let cur = root; ;) { const next = showing.filter(n => n.over === cur.id);
      if (next.length > 1) throw new Error(`two notes over ${cur.id}: ${next.map(n => n.id)}`);
      if (!next.length) break; chain.push(next[0]); cur = next[0]; }
    return chain; });
}

/** One cut-out the app lays over the bare base (MAP-40, design §10.10): its id, kind, hand, the note it belongs to,
 *  its box on the sheet and a transparent PNG data URI. */
export interface NotePiece { id: string; kind: "name" | "line" | "strike" | "caption" | "drawing" | "leader"; hand?: string; note?: string;
  key?: string; text?: string; box: [number, number, number, number]; png: string }

export async function marginNotes(view: string, k = 0.043, all = false, lang: "en" | "ru" = "en", deeds: string[] = [], freeze = false, signs = false, cut = false) {
  const v = readJson<Record<string, View & any>>(join(HERE, "views.json"))[view];
  const sheet = v.sheetBox ? "area" : "region";
  const stem = join(OUT, `${view}-working-%${all ? "-all" : ""}-k${k}`);
  const info = readJson<any>(stem.replace("%", signs ? "signs" : "code") + "-feet.json");
  const base = signs ? stem.replace("%", "signs") + ".png" : [stem.replace("%", "mini") + ".png", stem.replace("%", "code") + ".png"].find(existsSync)!;
  const f = frame(v.angle ?? 0, v.pad ?? [0, 0, 0, 0]), h = readNpy(join(HERE, "input", "heights-seed23.npy"));
  const hf: HeightFn | undefined = sheet === "region" ? (X, Y) => (Y < 0 ? heightAt(h, Math.min(MAP[0], Math.max(0, X)), 0) + Math.min(220, -Y * 2.5) : heightAt(h, X, Y)) : undefined;
  const [x0, outY] = info.window, s = info.scale;
  // worlds/<world>/margin-notes.json, the file the engine reads (decision 0104): notes and drawings in one list, the
  // company's hand named `company` there (`party` here, as the layout was frozen with it)
  const file = readJson<{ notes: any[] }>(process.env.NOTES ?? join(WORLD, "margin-notes.json")).notes
    .map(n => ({ ...n, hand: n.hand === "company" ? "party" : n.hand }));
  const every: Note[] = file.filter(n => !n.drawing);
  const groups = blocks(every, p => all || DISCOVERED.includes(p), deeds).filter(g => g[0].sheet === sheet)
    .map(g => { const r = g[0], [u, sy] = r.sheetAt ? [0, 0] : projectPoint(info.projection, f, h, r.at![0], r.at![1], hf);
      return { id: r.id, key: r.id, away: r.away, leader: r.leader, offset: r.offset, exact: (r as any).exact, sheetAt: r.sheetAt, px: [(u - x0) * s, (sy - outY) * s],
        items: g.map(n => ({ id: n.id, hand: n.hand, lines: n[lang] })) } as any; });
  // drawings (`drawing: true`): shown like notes; the company's ink drawn onto one of the Dead
  // Man's doodles takes its place. A drawing `over` a note strikes it as a company note would, and shows only while that
  // note shows; a `mark` drawing stands on its place in place of the place's sign (working.ts draws none there).
  const found = (p: string) => all || DISCOVERED.includes(p);
  const doodles: Doodle[] = file.filter(n => n.drawing).map(n => ({ ...n, caption_en: n.en.length ? n.en : null, caption_ru: n.ru.length ? n.ru : null }));
  const dshow = doodles.filter(d => d.sheet === sheet &&
    (d.hand === "party" ? !!d.when && deeds.includes(d.when) : d.show === "always" || (!!d.show && found(d.show))));
  const showingNotes = new Set(groups.flatMap((g: any) => g.items.map((i: any) => i.id)));
  for (const d of dshow.filter(d => !dshow.some(e => e.on === d.id)).filter(d => !d.on || dshow.some(e => e.id === d.on))
    .filter(d => !d.over || showingNotes.has(d.over))) {
    const img = join(HERE, "input", "drawings", `${d.img ?? d.id}.png`); if (!existsSync(img)) { console.warn("not drawn yet:", d.id); continue; }
    if (d.over) { const blk = groups.find((g: any) => g.items?.some((i: any) => i.id === d.over));
      if (blk.items[blk.items.length - 1].id !== d.over) throw new Error(`${d.id} strikes ${d.over}, which is already struck`);
      if (blk.struckBy) throw new Error(`two drawings strike ${d.over}`); blk.struckBy = d.hand; }
    const [u, sy] = projectPoint(info.projection, f, h, d.at[0], d.at[1], hf);
    groups.push({ id: d.id, key: d.on ?? d.id, leader: false, mark: !!d.mark, exact: (d as any).exact ?? (d.on ? (dshow.find(e => e.id === d.on) as any)?.exact : undefined), away: (d as any).away, offset: (d as any).offset ?? (d.on ? (dshow.find(e => e.id === d.on) as any)?.offset : undefined), px: [(u - x0) * s, (sy - outY) * s], doodle: { hand: d.hand, caption: d[`caption_${lang}`] ?? null, anchor: d.anchor ?? [0.5, 0.5], flip: !!d.flip, scale: d.scale ?? 1,
      src: "data:image/png;base64," + readFileSync(img).toString("base64") } }); }
  // the surveyor's names (worlds/wend/sheets/names.json): lettered beside a sign while the sign shows, never ahead of it
  const nfile = join(WORLD, "sheets", "names.json");
  const names = (existsSync(nfile) ? readJson<{ names: any[] }>(nfile).names : []).filter(n => n.sheet === sheet && (n.at || info.feetPx[n.sign]))
    .map(n => ({ key: "name:" + (n.sign ?? n.id), text: n[lang], settle: !!n.settle, upright: !!n.upright, water: !!n.water, terrain: !!n.terrain, small: !!n.small, side: n.side, offset: n.offset,
      at: n.at ?? null, rot: n.rot ?? 0, px: n.at ?? info.feetPx[n.sign], box: n.sign ? info.boxes.find((b: any) => b.name === n.sign)?.box ?? null : null }));
  const survey = ["latin", "latin-ext", "cyrillic"].flatMap(sub => ["normal", "italic"].map(st =>
    `@font-face{font-family:survey;font-style:${st};font-weight:500;src:url(data:font/woff2;base64,${readFileSync(join(HERE, "fonts", "literata", `lit-${sub}-500-${st}.woff2`)).toString("base64")})}`)).join("");
  // a real map never moves what is written on it: the fullest state is laid out once (--freeze) and every other state
  // of this sheet and language puts each block where it stood there (left edge, or right edge for flush-right text)
  const layoutFile = join(HERE, "layouts", `${view}-notes-layout${signs ? "-signs" : ""}-${lang}-k${k}.json`);
  const frozen = !freeze && existsSync(layoutFile) ? readJson<Record<string, any>>(layoutFile) : {};
  const font = (file: string) => "data:font/ttf;base64," + readFileSync(join(HERE, "fonts", file)).toString("base64");
  const fonts = [font("BadScript.ttf"), font("Caveat-400.ttf")]; // [stranger, party]
  const b = await launch(), page = await b.newPage();
  await page.setContent(`<html><head><style>@font-face{font-family:stranger;src:url(${fonts[0]})}@font-face{font-family:party;src:url(${fonts[1]})}${survey}</style></head><body><span style="font-family:stranger">a</span><span style="font-family:party">a</span><span style="font-family:survey">aб</span><i style="font-family:survey">aб</i></body></html>`);
  await page.evaluate(() => document.fonts.ready);
  const { png: out, pos, parts } = await page.evaluate(async ({ sheetSrc, groups, boxes, region, fonts, frozen, names, survey, cut }: any) => {
    const img = new Image(); img.src = sheetSrc; await img.decode();
    const W = img.width, H = img.height, size = region ? 42 : 52, margin = 40;
    for (const g of groups) if (g.sheetAt) g.px = [g.sheetAt[0] * W, g.sheetAt[1] * H];
    for (const g of groups) if (g.doodle) { const im = new Image(); im.src = g.doodle.src; await im.decode(); // a doodle is about a note's height
      const T = (region ? 110 : 140) * g.doodle.scale; g.doodle.ih = Math.min(T, T * 1.5 * im.height / im.width); g.doodle.iw = g.doodle.ih * im.width / im.height; }
    // the stranger's later pencil is a touch smaller; the company's ink is set in under the note. Bad Script (pencil) has a
    // tall x-height (0.52 em) and caps (0.98 em), Caveat (ink) a short one (0.36 em): the pencil is set smaller in px and
    // looser, so on the sheet it still reads the larger hand. base: baseline below the row top; mid: the strike's height.
    const fmt = (hand: string, j: number) => { if (hand === "party") return { fam: "party", sz: size * 0.94, lh: size * 0.94 * 1.06, indent: size * 0.55, base: 0.82, mid: 0.52 };
      const sz = size * 0.8 * (j ? 0.94 : 1); return { fam: "stranger", sz, lh: sz * 1.18, indent: j ? size * 0.4 : 0, base: 0.92, mid: 0.64 }; };
    const cv = document.createElement("canvas").getContext("2d")!;
    const meas = (t: string, fam: string, sz: number) => { cv.font = `${sz}px ${fam}`; return cv.measureText(t).width; };
    // where the sheet already carries ink (hachures, trees, rivers, tracks): sharp local contrast, not the smooth wash.
    // A traveller writes in the empty paper, so ink under a note costs. Summed-area table for fast rectangle sums.
    const pc = document.createElement("canvas"); pc.width = W; pc.height = H; const px = pc.getContext("2d")!; px.drawImage(img, 0, 0);
    const d = px.getImageData(0, 0, W, H).data, L = new Float32Array(W * H);
    for (let i = 0; i < W * H; i++) L[i] = 0.3 * d[i * 4] + 0.59 * d[i * 4 + 1] + 0.11 * d[i * 4 + 2];
    const sat = (v: (i: number) => number) => { const T = new Float64Array((W + 1) * (H + 1));
      for (let y = 0; y < H; y++) { let row = 0; for (let x = 0; x < W; x++) { row += v(y * W + x); T[(y + 1) * (W + 1) + x + 1] = T[y * (W + 1) + x + 1] + row; } } return T; };
    const sum = (T: Float64Array, r: number[]) => { const x0 = Math.max(0, Math.floor(r[0])), y0 = Math.max(0, Math.floor(r[1])), x1 = Math.min(W, Math.ceil(r[0] + r[2])), y1 = Math.min(H, Math.ceil(r[1] + r[3]));
      return x1 <= x0 || y1 <= y0 ? 0 : T[y1 * (W + 1) + x1] - T[y0 * (W + 1) + x1] - T[y1 * (W + 1) + x0] + T[y0 * (W + 1) + x0]; };
    const E = sat(i => { const x = i % W; return x + 2 < W && i + 2 * W < W * H && Math.abs(L[i] - L[i + 2]) + Math.abs(L[i] - L[i + 2 * W]) > 40 ? 1 : 0; });
    const Wt = sat(i => (d[i * 4 + 2] - d[i * 4] > 14 ? 1 : 0)); // river, channel and coast wash
    // thicken both by 5 px, so a thin road or river under a line of writing costs as much as it spoils; water costs 5x
    const S = sat(i => { const x = i % W, y = (i - x) / W, r = [x - 5, y - 5, 11, 11]; return sum(Wt, r) > 0 ? 5 : sum(E, r) > 0 ? 1 : 0; });
    const ink = (r: number[]) => sum(S, r);
    // the lines of writing in a block, top-left at (0, 0)
    const layout = (g: any) => { const rows: any[] = []; let y = 0;
      if (g.doodle) { const c = g.doodle.caption, m = fmt(g.doodle.hand, 0), sz = m.sz;
        return (c ? [c].flat() : []).map((t: string, i: number) => ({ x: 0, y: g.doodle.ih + 4 + i * m.lh, w: meas(t, m.fam, sz), h: m.lh, sz, base: m.base, mid: m.mid, t, j: 0 })); }
      g.items.forEach((it: any, j: number) => { const m = fmt(it.hand, j);
        it.lines.forEach((t: string) => { rows.push({ x: m.indent, y, w: meas(t, m.fam, m.sz), h: m.lh, sz: m.sz, base: m.base, mid: m.mid, t, j }); y += m.lh; });
        y += j < g.items.length - 1 ? size * 0.08 : 0; });
      return rows; };
    // a line of the sheet (road, river, contour) may pass between two lines of writing, never through one: a person
    // writes above the line
    const alongLine = (ox: number, oy: number, rows: any[]) => { for (const q of rows) for (let y = oy + q.y + q.sz * 0.18; y < oy + q.y + q.sz * 0.92; y += 3) {
      const strip = [ox + q.x, y, q.w, 4]; if ((sum(E, strip) + sum(Wt, strip)) / (q.w * 4) > 0.3) return true; } return false; };
    // a road, river or contour running right through a drawing, either way
    const lineThrough = (r: number[]) => { for (let y = r[1] + 4; y < r[1] + r[3] - 4; y += 3) if ((sum(E, [r[0], y, r[2], 4]) + sum(Wt, [r[0], y, r[2], 4])) / (r[2] * 4) > 0.25) return true;
      for (let x = r[0] + 4; x < r[0] + r[2] - 4; x += 3) if ((sum(E, [x, r[1], 4, r[3]]) + sum(Wt, [x, r[1], 4, r[3]])) / (r[3] * 4) > 0.25) return true; return false; };
    // ink the leader would cross: a note across a hillside from its place reads as the hill's
    const across = (x0: number, y0: number, x1: number, y1: number) => { const n = Math.ceil(Math.hypot(x1 - x0, y1 - y0) / 4); let c = 0;
      for (let t = 1; t < n; t++) { const x = x0 + (x1 - x0) * t / n, y = y0 + (y1 - y0) * t / n; if (sum(E, [x - 1, y - 1, 3, 3]) > 0) c++; } return c; };
    const obstacles: number[][] = boxes.map((bx: any) => [bx.box[0] - 16, bx.box[1] - 16, bx.box[2] + 32, bx.box[3] + 32]);
    const ov = (a: number[], c: number[]) => Math.max(0, Math.min(a[0] + a[2], c[0] + c[2]) - Math.max(a[0], c[0])) * Math.max(0, Math.min(a[1] + a[3], c[1] + c[3]) - Math.max(a[1], c[1]));
    // 0. the surveyor's names first, beside their signs where the paper is clearest; the notes then keep off them
    // drawings that stand where they were set (on their place, by hand, or frozen) are fixed before any name is lettered
    const fixedArt: number[][] = [];
    for (const g of groups) if (g.doodle) { const rows = layout(g), w = Math.max(g.doodle.iw, ...rows.map((q: any) => q.x + q.w)),
      hgt = rows.reduce((a: number, q: any) => Math.max(a, q.y + q.h), g.doodle.ih), [ax, ay] = g.px, fr = frozen[g.key];
      if (fr && fr.cx != null) fixedArt.push([fr.cx - w / 2, fr.y, w, hgt]);
      else if (g.mark) { const [fx, fy] = g.doodle.anchor; fixedArt.push([ax - (w - g.doodle.iw) / 2 - g.doodle.iw * fx, ay - g.doodle.ih * fy, w, hgt]); }
      else if (g.offset && g.exact) fixedArt.push([ax + g.offset[0], ay + g.offset[1], w, hgt]); }
    const nsz = region ? 25 : 31, placed: any[] = [];
    for (const n of names) {
      // settlements upright and a size up; water italic and letter-spaced, as a surveyor letters a river; generic words smaller
      // a range of hills: upright, a size up and widely spaced across the relief, as a surveyor letters country, not a point
      const sz = n.settle ? nsz * 1.12 : n.terrain ? nsz * 1.2 : n.small ? nsz * 0.86 : nsz, font = `${n.settle || n.upright || n.terrain ? "normal" : "italic"} 500 ${sz}px survey`; cv.font = font;
      const ls = n.water ? sz * 0.12 : n.terrain ? sz * 0.32 : 0, w = cv.measureText(n.text).width + ls * (n.text.length - 1), h = sz * 1.05, b = n.box ?? [n.px[0] - 4, n.px[1] - 4, 8, 8], gap = 7;
      const at: Record<string, number[]> = { right: [b[0] + b[2] + gap, b[1] + b[3] / 2 - h / 2], left: [b[0] - gap - w, b[1] + b[3] / 2 - h / 2],
        above: [b[0] + b[2] / 2 - w / 2, b[1] - gap - h], below: [b[0] + b[2] / 2 - w / 2, b[1] + b[3] + gap],
        upright: [b[0] + b[2] + gap, b[1] - h], downright: [b[0] + b[2] + gap, b[1] + b[3]], upleft: [b[0] - gap - w, b[1] - h], downleft: [b[0] - gap - w, b[1] + b[3]] };
      const fr = frozen[n.key];
      let best: any = null;
      if (n.at) best = { r: [n.at[0] - w / 2, n.at[1] - h / 2, w, h] }; // lettered by hand along its water, centred on `at`
      else if (fr) best = { r: [fr.x, fr.y, w, h] };
      else if (n.offset) best = { r: [n.px[0] + n.offset[0], n.px[1] + n.offset[1], w, h] };
      else for (const [side, [x, y]] of Object.entries(at)) { const r = [x, y, w, h];
        let sc = ink(r) + (side === (n.side ?? "right") ? 0 : 40) + (side === "above" || side === "below" ? 15 : side.length > 5 ? 25 : 0);
        for (const a of fixedArt) sc += ov(r, [a[0] - 6, a[1] - 6, a[2] + 12, a[3] + 12]) * 8;
        for (const o of boxes) if ("name:" + o.name !== n.key) sc += ov(r, [o.box[0] - 4, o.box[1] - 4, o.box[2] + 8, o.box[3] + 8]) * 6;
        for (const p of placed) sc += ov(r, p.r) * 5;
        if (r[0] < margin || r[1] < margin || r[0] + w > W - margin || r[1] + h > H - margin) sc += 1e6;
        if (!best || sc < best.sc) best = { r, sc }; }
      placed.push({ ...n, r: best.r, font, sz, ls });
      const [cx, cy] = [best.r[0] + w / 2, best.r[1] + h / 2], a = (n.rot || 0) * Math.PI / 180;
      const bw = Math.abs(w * Math.cos(a)) + Math.abs(h * Math.sin(a)), bh = Math.abs(w * Math.sin(a)) + Math.abs(h * Math.cos(a));
      obstacles.push([cx - bw / 2 - 10, cy - bh / 2 - 8, bw + 20, bh + 16]);
    }
    for (const g of groups) obstacles.push([g.px[0] - 26, g.px[1] - 26, 52, 52]);
    // whose symbol is whose: each drawn symbol belongs to the noted place whose point lies on or by it; a symbol of no
    // noted place (a farm, the barrows) counts as someone else's too
    const rd = (a: number[], b: number[]) => Math.hypot(Math.max(0, a[0] - b[0] - b[2], b[0] - a[0] - a[2]), Math.max(0, a[1] - b[1] - b[3], b[1] - a[1] - a[3]));
    const pt = (g: any) => [g.px[0] - 10, g.px[1] - 10, 20, 20];
    const owner = boxes.map((bx: any) => { let best: any = null, bd = 80;
      for (const g of groups) { const dd = rd(pt(g), bx.box); if (dd < bd) { bd = dd; best = g; } } return best; });
    const same = (a: any, c: any) => !!a && !!c && Math.hypot(a.px[0] - c.px[0], a.px[1] - c.px[1]) < 1;
    const mine = (g: any) => [pt(g), ...boxes.filter((_: any, i: number) => same(owner[i], g)).map((bx: any) => bx.box)];
    const theirs = (g: any) => [...groups.filter((m: any) => !same(m, g)).map(pt), ...boxes.filter((_: any, i: number) => !same(owner[i], g)).map((bx: any) => bx.box)];
    const hash = (str: string) => [...str].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7);
    // 1. every block's candidate spots, each with what it costs on its own: distance, side, ink under it, a line along
    //    its writing, symbols under it, a neighbour's place nearer than its own, hillside crossed by the leader
    const prep = groups.map((g: any) => {
      const rows = layout(g), w = Math.max(g.doodle?.iw ?? 0, ...rows.map((q: any) => q.x + q.w)), hgt = rows.reduce((a: number, q: any) => Math.max(a, q.y + q.h), g.doodle?.ih ?? 0);
      const [ax, ay] = g.px, away = g.away ?? [0, 1], al = Math.hypot(away[0], away[1]) || 1, cands: any[] = [];
      const spot = (r: number[], base: number) => {
        let sc = base + ink([r[0] - 10, r[1] - 16, r[2] + 20, r[3] + 32]) * 0.09;
        if (alongLine(r[0], r[1], rows)) sc += 3000;
        if (g.doodle && lineThrough([r[0] + (r[2] - g.doodle.iw) / 2, r[1], g.doodle.iw, g.doodle.ih])) sc += 3000; // nor a drawing on a road
        if (rows.some((q: any) => sum(Wt, [r[0] + q.x, r[1] + q.y + q.sz * 0.2, q.w, q.sz * 0.7]) > 40)) sc += 1500; // nor across water
        for (const o of obstacles) sc += ov(r, o) * 0.6;
        // a note must read as its own place's: no one else's symbol nearer to its edge than its own (Stas: the brothers'
        // note read as the hill's)
        const own = Math.min(...mine(g).map(o => rd(o, r))), other = Math.min(Infinity, ...theirs(g).map(o => rd(o, r)));
        if (other + 20 < own) sc += 400 + (own - other) * 4;
        const lx = Math.max(r[0] - 12, Math.min(r[0] + r[2] + 12, ax)), ly = Math.max(r[1] - 10, Math.min(r[1] + r[3] + 10, ay));
        if (!region) sc += across(lx, ly, ax, ay) * 6;
        cands.push({ sc, r, cx: r[0] + r[2] / 2, cy: r[1] + r[3] / 2, lead: [lx, ly, ax, ay] });
      };
      const fits = (r: number[]) => r[0] >= margin && r[1] >= margin && r[0] + r[2] <= W - margin && r[1] + r[3] <= H - margin;
      const fr = frozen[g.key];
      if (fr) { const r = [g.doodle && fr.cx != null ? fr.cx - w / 2 : fr.right ? fr.edge - w : fr.x, fr.y, w, hgt]; // a drawing keeps its centre
        const lx = Math.max(r[0] - 12, Math.min(r[0] + w + 12, ax)), ly = Math.max(r[1] - 10, Math.min(r[1] + hgt + 10, ay));
        cands.push({ sc: 0, r, cx: r[0] + w / 2, cy: r[1] + hgt / 2, lead: [lx, ly, ax, ay], right: fr.right }); }
      else if (g.mark) { // the drawing is the place's sign: its anchor (a fraction of the drawing, as laid) on the place's point
        const [fx, fy] = g.doodle.anchor, r = [ax - (w - g.doodle.iw) / 2 - g.doodle.iw * fx, ay - g.doodle.ih * fy, w, hgt];
        cands.push({ sc: 0, r, cx: r[0] + w / 2, cy: r[1] + hgt / 2, lead: [ax, ay, ax, ay] }); }
      else if (g.sheetAt) { const r = [g.sheetAt[0] > 0.5 ? g.px[0] - w : g.px[0], g.px[1], w, hgt]; // a fixed spot on the sheet
        cands.push({ sc: 0, r, cx: r[0] + w / 2, cy: r[1] + hgt / 2, lead: [g.px[0], g.px[1], g.px[0], g.px[1]] }); }
      else if (g.offset && g.exact) { const r = [ax + g.offset[0], ay + g.offset[1], w, hgt]; // set by hand, not nudged
        const lx = Math.max(r[0] - 12, Math.min(r[0] + w + 12, ax)), ly = Math.max(r[1] - 10, Math.min(r[1] + hgt + 10, ay));
        cands.push({ sc: 0, r, cx: r[0] + w / 2, cy: r[1] + hgt / 2, lead: [lx, ly, ax, ay] }); }
      else if (g.offset) { // placed by hand where the sheet is too crowded, then nudged off any line it would sit on
        for (let dx = -72; dx <= 72; dx += 12) for (let dy = -72; dy <= 72; dy += 12) {
          const r = [ax + g.offset[0] + dx, ay + g.offset[1] + dy, w, hgt]; if (fits(r)) spot(r, Math.hypot(dx, dy) * 1.5); } }
      else for (let i = 0; i < 32; i++) for (const dd of [30, 60, 100, 150, 210, 280, 360]) {
        const a = (i / 32) * Math.PI * 2, dx = Math.cos(a), dy = Math.sin(a);
        const cx = ax + dx * (dd + w / 2), cy = ay + dy * (dd + hgt / 2), r = [cx - w / 2, cy - hgt / 2, w, hgt];
        // a doodle has no leader, so it sits close to its place
        const dist = g.doodle ? dd * 1.4 + Math.max(0, dd - 100) * 4 : dd * 0.45 + Math.max(0, dd - 150) * 1.2;
        if (fits(r)) spot(r, dist - (dx * away[0] + dy * away[1]) / al * 70); }
      cands.sort((p: any, q: any) => p.sc - q.sc);
      return { g, rows, w, hgt, cands: cands.slice(0, 80) };
    });
    // 2. blocks that crowd one corner (the Highsteads) must share it: try many orders, keep the cheapest whole sheet.
    //    A block may not sit on another block, nor across another block's leader.
    const crosses = (seg: number[], r: number[]) => { for (let t = 0.15; t < 0.9; t += 0.07) { const x = seg[0] + (seg[2] - seg[0]) * t, y = seg[1] + (seg[3] - seg[1]) * t;
      if (x > r[0] - 10 && x < r[0] + r[2] + 10 && y > r[1] - 10 && y < r[1] + r[3] + 10) return true; } return false; };
    const run = (order: number[]) => { const chosen: any[] = new Array(prep.length); let total = 0;
      for (const k of order) { let best: any = null;
        for (const c of prep[k].cands) { let sc = c.sc;
          for (const q of chosen) if (q) { sc += ov(c.r, [q.r[0] - 40, q.r[1] - 40, q.r[2] + 80, q.r[3] + 80]) * 0.6;
            if (crosses(q.lead, c.r) || crosses(c.lead, q.r)) sc += 350; }
          if (!best || sc < best.sc) best = { ...c, sc }; }
        chosen[k] = best; total += best.sc; }
      return { total, chosen }; };
    let seed = 17; const rnd = () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);
    const ids = prep.map((_: any, i: number) => i);
    let bestRun = run(ids);
    for (let t = 0; t < 200; t++) { const o = [...ids]; for (let i = o.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [o[i], o[j]] = [o[j], o[i]]; }
      const r = run(o); if (r.total < bestRun.total) bestRun = r; }
    // 3. draw: pencil for the stranger, ink for the company; every item but the last in a block is struck through by
    //    whoever wrote the next one
    let svg = ""; const pos: Record<string, any> = {}, parts: any[] = [];
    for (const n of placed) { if (!n.at) pos[n.key] = { x: +n.r[0].toFixed(1), y: +n.r[1].toFixed(1) };
      const rot = n.rot ? ` transform="rotate(${n.rot} ${(n.r[0] + n.r[2] / 2).toFixed(1)} ${(n.r[1] + n.r[3] / 2).toFixed(1)})"` : "";
      const el = `<text x="${n.r[0].toFixed(1)}" y="${(n.r[1] + n.sz * 0.8).toFixed(1)}" class="survey${n.water ? " water" : ""}" style="font:${n.font}${n.ls ? `;letter-spacing:${n.ls.toFixed(1)}px` : ""}"${rot}>${n.text}</text>`;
      svg += el; parts.push({ id: "name." + n.key.slice(5).toLowerCase().replace(/[^a-z0-9]+/g, "_").replace(/^_|_$/g, ""), kind: "name", key: n.key, text: n.text, svg: el }); }
    prep.forEach(({ g, rows, w }: any, k: number) => {
      const best = bestRun.chosen[k], [rx, ry] = best.r, [ax, ay] = g.px, last = (g.items?.length ?? 1) - 1;
      const rot = ((hash(g.key) % 60) / 10 - 3.5).toFixed(2), right = best.right ?? best.cx < ax - w * 0.25; // a note left of its place is written flush right
      pos[g.key] = { x: +rx.toFixed(1), y: +ry.toFixed(1), right, edge: +(rx + w).toFixed(1), ...(g.doodle ? { cx: +(rx + w / 2).toFixed(1) } : {}) };
      let pencil = "", pen = "";
      if (g.doodle) { const dd = g.doodle, ix = rx + (w - dd.iw) / 2, turn = `transform="rotate(${rot} ${best.cx} ${best.cy})"`;
        const im = `<image href="${dd.src}" x="${ix.toFixed(1)}" y="${ry.toFixed(1)}" width="${dd.iw.toFixed(1)}" height="${dd.ih.toFixed(1)}"${dd.flip ? ` transform="translate(${(2 * ix + dd.iw).toFixed(1)} 0) scale(-1 1)"` : ""}/>`;
        const hand = dd.hand === "party" ? 'filter="url(#ink)"' : 'filter="url(#pencil)" opacity=".92"';
        const caps = rows.map((q: any) => `<text x="${(rx + w / 2).toFixed(1)}" y="${(ry + q.y + q.sz * q.base).toFixed(1)}" text-anchor="middle" class="${dd.hand}" style="font-size:${q.sz.toFixed(1)}px">${q.t}</text>`);
        svg += `<g ${turn}>${im}<g ${hand}>${caps.join("")}</g></g>`;
        parts.push({ id: "drawing." + g.id, kind: "drawing", hand: dd.hand, note: g.id, svg: `<g ${turn}>${im}</g>` });
        caps.forEach((c: string, i: number) => parts.push({ id: `caption.${g.id}.${i}`, kind: "caption", hand: dd.hand, note: g.id, text: rows[i].t, svg: `<g ${turn}><g ${hand}>${c}</g></g>` }));
        return; }
      const turn = `transform="rotate(${rot} ${best.cx} ${best.cy})"`, row = new Map<string, number>();
      for (const q of rows) {
        const x = right ? rx + w - q.x : rx + q.x, anchor = right ? "end" : "start", y = ry + q.y + q.sz * q.base;
        const it = g.items[q.j], ri = row.get(it.id) ?? 0; row.set(it.id, ri + 1);
        const t = `<text x="${x.toFixed(1)}" y="${y.toFixed(1)}" text-anchor="${anchor}" class="${it.hand}" style="font-size:${q.sz.toFixed(1)}px">${q.t}</text>`;
        const line = it.hand === "party" ? `<g transform="rotate(${(2.4 - (hash(it.id) % 20) / 10).toFixed(2)} ${x.toFixed(1)} ${y.toFixed(1)})">${t}</g>` : t;
        if (it.hand === "party") pen += line; else pencil += line;
        parts.push({ id: `line.${it.id}.${ri}`, kind: "line", hand: it.hand, note: it.id, text: q.t,
          svg: `<g ${turn}>${it.hand === "party" ? `<g filter="url(#ink)">${line}</g>` : `<g filter="url(#pencil)" opacity=".92">${line}</g>`}</g>` });
        if (q.j < last || (q.j === last && g.struckBy)) { // the last is struck only by a drawing over it
          const by = q.j < last ? g.items[q.j + 1].hand : g.struckBy, sx = right ? x - q.w : x, sy = ry + q.y + q.sz * q.mid;
          const s = `M${(sx - 8).toFixed(1)} ${(sy + 2).toFixed(1)} L${(sx + q.w + 6).toFixed(1)} ${(sy - 3).toFixed(1)}`;
          const st = by === "party" ? `<path d="${s}" class="strike ink"/>` : `<path d="${s}" class="strike"/>`;
          if (by === "party") pen += st; else pencil += st;
          parts.push({ id: `strike.${it.id}.${ri}`, kind: "strike", hand: by, note: it.id,
            svg: `<g ${turn}>${by === "party" ? `<g filter="url(#ink)">${st}</g>` : `<g filter="url(#pencil)" opacity=".92">${st}</g>`}</g>` }); }
      }
      svg += `<g transform="rotate(${rot} ${best.cx} ${best.cy})"><g filter="url(#pencil)" opacity=".92">${pencil}</g><g filter="url(#ink)">${pen}</g></g>`;
      if (g.leader !== false) { // from the near edge of the note toward the place, stopping short of its symbol
        const [px, py] = best.lead, L = Math.hypot(ax - px, ay - py);
        if (L > 40) { const stop = region ? 16 : 26, ex = ax - (ax - px) / L * stop, ey = ay - (ay - py) / L * stop;
          const mx = (px + ex) / 2 + (ey - py) * 0.22, my = (py + ey) / 2 - (ex - px) * 0.22;
          const ld = `<g filter="url(#pencil)" opacity=".92"><path class="lead" d="M${px.toFixed(1)} ${py.toFixed(1)} Q${mx.toFixed(1)} ${my.toFixed(1)} ${ex.toFixed(1)} ${ey.toFixed(1)}"/></g>`;
          svg += ld; parts.push({ id: "leader." + g.id, kind: "leader", hand: "stranger", note: g.id, svg: ld }); }
      }
    });
    const head = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}">
      <defs><filter id="pencil" x="-2%" y="-2%" width="104%" height="104%">
        <feTurbulence type="fractalNoise" baseFrequency="1.4" numOctaves="1" seed="5" result="n"/>
        <feColorMatrix in="n" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  -1.5 0 0 0 1.45" result="m"/>
        <feComposite in="SourceGraphic" in2="m" operator="in" result="t"/>
        <feTurbulence type="fractalNoise" baseFrequency=".035" numOctaves="2" seed="9" result="w"/>
        <feDisplacementMap in="t" in2="w" scale="2.2" xChannelSelector="R" yChannelSelector="G"/></filter>
        <filter id="ink" x="-2%" y="-2%" width="104%" height="104%">
        <feTurbulence type="fractalNoise" baseFrequency=".04" numOctaves="2" seed="3" result="w"/>
        <feDisplacementMap in="SourceGraphic" in2="w" scale="1.6" xChannelSelector="R" yChannelSelector="G"/></filter></defs>
      <style>@font-face{font-family:stranger;src:url(${fonts[0]})}@font-face{font-family:party;src:url(${fonts[1]})}
        ${survey}text.survey{fill:#3b2c1e;opacity:.9}text.survey.water{fill:#3e5a66}
        text.stranger{font-family:stranger;fill:#36322d;stroke:#36322d;stroke-width:.5}text.party{font-family:party;fill:#1f2f4d}
        .lead{fill:none;stroke:#36322d;stroke-width:2.4;stroke-linecap:round;opacity:.8;stroke-dasharray:7 8}
        .strike{fill:none;stroke:#36322d;stroke-width:2.8;stroke-linecap:round;opacity:.9}.strike.ink{stroke:#1f2f4d;stroke-width:2;opacity:.85}</style>`;
    const doc = `${head}${svg}</svg>`;
    if (cut) { // each part alone, cut to its box: measured live (transforms included), drawn on a clear canvas
      const live = document.createElement("div"); live.innerHTML = `${head}${parts.map((q, i) => `<g data-p="${i}">${q.svg}</g>`).join("")}</svg>`;
      live.style.cssText = "position:absolute;left:0;top:0"; document.body.appendChild(live); await document.fonts.ready;
      const out: any[] = [];
      for (let i = 0; i < parts.length; i++) { const q = parts[i], r = (live.querySelector(`g[data-p="${i}"]`) as SVGGElement).getBoundingClientRect();
        if (!r.width || !r.height) continue;
        const pad = 8, x = Math.max(0, Math.floor(r.x - pad)), y = Math.max(0, Math.floor(r.y - pad)),
          w2 = Math.min(W, Math.ceil(r.x + r.width + pad)) - x, h2 = Math.min(H, Math.ceil(r.y + r.height + pad)) - y;
        const im = new Image(); im.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(`${head}${q.svg}</svg>`); await im.decode();
        const c = document.createElement("canvas"); c.width = w2; c.height = h2; const cx2 = c.getContext("2d")!; cx2.drawImage(im, -x, -y);
        if (q.kind === "drawing") { // the sheet multiplies a drawing in; a cut-out takes its white paper away instead
          const id = cx2.getImageData(0, 0, w2, h2), d2 = id.data;
          for (let j = 0; j < d2.length; j += 4) { const a0 = d2[j + 3] / 255; if (!a0) continue;
            const a = Math.max(255 - d2[j], 255 - d2[j + 1], 255 - d2[j + 2]) / 255;
            for (let ch = 0; ch < 3; ch++) d2[j + ch] = a ? Math.round((d2[j + ch] - 255 * (1 - a)) / a) : 0;
            d2[j + 3] = Math.round(a * a0 * 255); }
          cx2.putImageData(id, 0, 0); }
        const { svg: _, ...meta } = q; out.push({ ...meta, box: [x, y, w2, h2], png: c.toDataURL("image/png") }); }
      live.remove();
      return { png: "", pos, parts: out };
    }
    const over = new Image(); over.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(doc); await over.decode();
    const c = document.createElement("canvas"); c.width = W; c.height = H; const cx = c.getContext("2d")!;
    cx.drawImage(img, 0, 0); cx.globalCompositeOperation = "multiply"; cx.drawImage(over, 0, 0);
    return { png: c.toDataURL("image/png"), pos, parts: [] };
  }, { sheetSrc: "data:image/png;base64," + readFileSync(base).toString("base64"), groups, boxes: info.boxes, region: sheet === "region", fonts, frozen, names, survey, cut });
  if (freeze) writeFileSync(layoutFile, JSON.stringify(pos, null, 1));
  await b.close();
  if (cut) return { parts: parts as NotePiece[] };
  const sheetFile = join(OUT, `${view}-working-notes${signs ? "-signs" : ""}${all ? "-all" : ""}${deeds.length ? "-deeds" : ""}-${lang}-k${k}.png`);
  writeFileSync(sheetFile, Buffer.from(out.split(",")[1], "base64"));
  return { file: sheetFile, base, blocks: groups.map((g: any) => g.items ? g.items.map((i: any) => i.id).join(" > ") : "drawn: " + g.id) };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const args = process.argv.slice(2), all = args.includes("--all");
  const opt = (name: string) => args.find(a => a.startsWith(`--${name}=`))?.slice(name.length + 3);
  const lang = (opt("lang") ?? "en") as "en" | "ru", deeds = opt("deeds")?.split(",").filter(Boolean) ?? [], freeze = args.includes("--freeze"), signs = args.includes("--signs");
  const [view = "wendford-area-turned", k] = args.filter(a => !a.startsWith("--"));
  console.log(await marginNotes(view, k ? Number(k) : undefined, all, lang, deeds, freeze, signs));
}
