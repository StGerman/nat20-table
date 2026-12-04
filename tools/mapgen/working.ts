// The surveyor's working copy drawn by code, with no image model: every line comes from the relief and the map.
// 1. A plan in map units (north up): pale sepia height wash, pen hachures down every slope (Lehmann style, thicker
//    where steeper and on the shadow side), pencil form lines, the river and streams in ink over a pale wash,
//    tracks in ink over an ochre wash, woods as small ink trees, the moss as tussocks. Symbols are turned so they
//    stand upright once the world is turned.
// 2. The plan is lifted with the same projection the pins use (project.ts), hills hiding what is behind them.
// 3. On the sheet: paper grain and stains, pencil grid, two fold creases; the ink thins out at the back edge and
//    at the right edge and the grid runs on alone (Zoya, map round item 6); place glyphs upright at their feet.
// Usage: node --experimental-strip-types working.ts <view> [k] [--all] [--signs]   (--all: every glyph, as if all discovered;
//   --signs: plain surveyor's signs (glyphs.ts signSvg) instead of the sketch glyphs, written as -working-signs)
import { launch, readJson, readFileSync, writeFileSync, join, HERE, OUT, ensureDir, inMapgen, type View } from "./lib.ts";
import { glyphSvg, signSvg } from "./glyphs.ts";
import { DEFAULTS, MAP, frame, heightAt, projectPoint, readNpy, renderProjection, rowFns, type HeightFn } from "./project.ts";

const UNIT_M = 1609.344 / 14; // metres in one relief unit (1 mile = 14 units)

// Hachures the way a surveyor draws them: short strokes hanging downhill from each 50 m contour, as long as the
// gap to the next contour (capped), thicker where steeper and on the side away from the light. Map units.
function hachures(h: ReturnType<typeof readNpy>, contours: string[], box: [number, number, number, number], angle: number, ppu: number, hk = 1, wk = 1, ringPx = 0) {
  // sizes are set in sheet pixels (tuned on the area sheet) and turned into map units by ppu, pixels per unit
  const [bx, by, bw, bh] = box, groups = new Map<number, string[]>(), step = 5.7 / ppu;
  const put = (wPx: number, d: string) => { const w = Math.round(Math.max(0.35, wPx) * 20) / 20 / ppu; (groups.get(w) ?? groups.set(w, []).get(w)!).push(d); };
  const t = (angle * Math.PI) / 180, c = Math.cos(t), s = Math.sin(t);
  const Lu = -Math.SQRT1_2, Lv = -Math.SQRT1_2;               // towards the light, on the sheet (upper left)
  const LX = Lu * c - Lv * s, LY = Lu * s + Lv * c;           // the same, in map directions
  const inside = (x: number, y: number) => x >= bx - 4 && x <= bx + bw + 4 && y >= by - 4 && y <= by + bh + 4;
  for (const d of contours) for (const sub of d.split("M").slice(1)) {
    const pts = sub.trim().split(/\s*L\s*/).map(q => q.trim().split(/\s+/).map(Number));
    // a small closed ring is a knoll top: hachures all round it read as a sun or a fire ring (Stas 11-28), so a
    // knoll keeps only its contour, and the next ring down carries its slope
    const [fx, fy] = pts[0], [lx, ly] = pts[pts.length - 1];
    if (Math.hypot(fx - lx, fy - ly) < 1.5) {
      const xs = pts.map(q => q[0]), ys = pts.map(q => q[1]);
      const ext = Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)) * ppu;
      if (ext < ringPx) continue;
    }
    let carry = 0;
    for (let i = 1; i < pts.length; i++) {
      const [x0, y0] = pts[i - 1], [x1, y1] = pts[i], seg = Math.hypot(x1 - x0, y1 - y0);
      for (let a = carry; a < seg; a += step) {
        const X = x0 + ((x1 - x0) * a) / seg, Y = y0 + ((y1 - y0) * a) / seg;
        if (!inside(X, Y)) continue;
        const e = 0.9, gx = (heightAt(h, X + e, Y) - heightAt(h, X - e, Y)) / (2 * e), gy = (heightAt(h, X, Y + e) - heightAt(h, X, Y - e)) / (2 * e);
        const g = Math.hypot(gx, gy); if (g < 1e-6) continue;
        const slope = g / UNIT_M, dx = -gx / g, dy = -gy / g, lit = dx * LX + dy * LY;
        const gap = 50 / g;                                     // units to the next contour down
        const len = Math.min(gap * 0.88, ((24 + slope * 80) / ppu) * hk);
        const wPx = (0.57 + Math.min(slope, 0.3) * 6.3) * (1.2 - 0.55 * lit) * wk;
        put(wPx, `M${X.toFixed(2)} ${Y.toFixed(2)}l${(dx * len).toFixed(2)} ${(dy * len).toFixed(2)}`);
        if (gap > len * 2.4) {                                   // wide gap: a second, fainter row halfway down, offset half a step
          const l2 = len * 0.6, ox = -dy * step * 0.5, oy = dx * step * 0.5;
          put(wPx * 0.7, `M${(X + dx * gap * 0.5 + ox).toFixed(2)} ${(Y + dy * gap * 0.5 + oy).toFixed(2)}l${(dx * l2).toFixed(2)} ${(dy * l2).toFixed(2)}`);
        }
      }
      carry = (carry - seg) % step; if (carry < 0) carry += step;
    }
  }
  return [...groups].map(([w, ds]) => ({ w, d: ds.join("") }));
}

/** What a bake of the app's pieces asks of a sheet (MAP-40, design §5.1): `bare`, a base with no sign; `roads`, hidden
 *  tracks drawn anyway, by layer; `signPieces`, each sign cut out on its own, transparent. */
export interface PieceOpts { bare?: boolean; roads?: number[]; signPieces?: boolean }
export interface SignPiece { i: number; place?: string; kind: string; name: string; box: [number, number, number, number]; png: Buffer }

export async function workingCopy(name: string, k = 0.043, all = false, signs = false, opts: PieceOpts = {}) {
  const v = readJson<Record<string, View & any>>(join(HERE, "views.json"))[name];
  const region = !v.sheetBox && !!v.pad;                      // the whole turned map with its pads, skyline at the back
  const f = frame(v.angle ?? 0, v.pad ?? [0, 0, 0, 0]), npy = join(HERE, "input", "heights-seed23.npy"), h = readNpy(npy);
  const p = region ? { ...DEFAULTS.skyline, k, cut: 70 } : { ...DEFAULTS.oblique, k };
  // off the map: past the north edge the moor keeps rising a little (as region.ts)
  const hf: HeightFn | undefined = region ? (X, Y) => (Y < 0 ? heightAt(h, Math.min(MAP[0], Math.max(0, X)), 0) + Math.min(220, -Y * 2.5) : heightAt(h, X, Y)) : undefined;
  let x0: number, y0: number, w: number, hh: number, scale: number, inBox: [number, number, number, number] | undefined, mapBox: [number, number, number, number], W: number, H: number;
  if (region) {
    const r = rowFns(p, f.H); scale = v.codeScale ?? 1.4;
    [x0, y0, w, hh] = [0, 0, f.W, r.height]; inBox = undefined; mapBox = [0, 0, MAP[0], MAP[1]];
    W = Math.round(f.W * scale); H = Math.ceil(r.height * scale);
  } else {
    [x0, y0, w, hh] = v.sheetBox ?? v.viewBox; scale = v.px[0] / w; [W, H] = v.px;
    inBox = [x0, y0 - 40, w, hh + 65];
    const ib = inBox, cs = [[ib[0], ib[1]], [ib[0] + ib[2], ib[1]], [ib[0], ib[1] + ib[3]], [ib[0] + ib[2], ib[1] + ib[3]]].map(([a, b]) => f.toMap(a, b));
    const mx = cs.map(q => q[0]), my = cs.map(q => q[1]);
    mapBox = [Math.min(...mx), Math.min(...my), Math.max(...mx) - Math.min(...mx), Math.max(...my) - Math.min(...my)];
  }
  // the slope track and the barrow path lead to undiscovered places: views.json ties each hidden track to its place
  const hidden = all ? [] : Object.keys(v.hiddenRoads ?? {}).map(Number).filter(i => !(opts.roads ?? []).includes(i));
  // 1. the plan, in map units
  const svg = readFileSync(inMapgen(v.relief), "utf8");
  const b = await launch();
  const planPx: [number, number] = [Math.round(mapBox[2] * scale), Math.round(mapBox[3] * scale)];
  let page = await b.newPage({ viewport: { width: planPx[0], height: planPx[1] } });
  await page.setContent(`<html><body style="margin:0;background:#ece6d8">${svg}</body></html>`);
  const contours: string[] = await page.evaluate(() => [...document.querySelector("svg")!.children].slice(12, 23).map(e => e.getAttribute("d") ?? ""));
  const hach = hachures(h, contours, mapBox, v.angle ?? 0, scale, region ? 0.7 : 1, region ? 0.8 : 1, 100);
  await page.evaluate(({ mapBox, planPx, hach, angle, hidden, region, ppu }: any) => {
    const NS = "http://www.w3.org/2000/svg", root = document.querySelector("svg")!, kids = [...root.children];
    const el = (tag: string, attrs: Record<string, any>) => { const e = document.createElementNS(NS, tag); for (const [a, v] of Object.entries(attrs)) e.setAttribute(a, String(v)); return e; };
    const ramp = ["#f3ebd9", "#f0e6d0", "#ece0c6", "#e7d8bb", "#e1cfae", "#d9c3a0", "#d0b792", "#c6aa84", "#bb9d77"];
    const out = el("g", {});
    // the sea is paper: a pale wash hugging the coast, two thin water lines on the shallows, the coast in ink
    const sw = kids[25].cloneNode(true) as Element; sw.setAttribute("stroke", "#bccfd4"); sw.setAttribute("stroke-width", "12"); sw.setAttribute("opacity", ".75"); sw.setAttribute("filter", "url(#seawash)"); out.appendChild(sw);
    for (const i of [1, 2]) { const c = kids[i].cloneNode(true) as Element; c.setAttribute("fill", "none"); c.setAttribute("stroke", "#7d97a0"); c.setAttribute("stroke-width", ".35"); c.setAttribute("opacity", ".55"); out.appendChild(c); }
    // height wash: bands 3..11 in one pale sepia ramp, softened
    const wash = el("g", { filter: "url(#soft)" });
    for (let i = 3; i <= 11; i++) { const e = kids[i].cloneNode(true) as Element; e.setAttribute("fill", ramp[i - 3]); wash.appendChild(e); }
    out.appendChild(wash);
    const coast = kids[25].cloneNode(true) as Element; coast.setAttribute("stroke", "#3f5864"); coast.setAttribute("stroke-width", ".6"); out.appendChild(coast);
    // the Dyke: a low earth bank, a line with short ticks (Zoya 24); no border line
    const dk = kids[43] as Element;
    const d1 = dk.cloneNode(true) as Element; d1.setAttribute("stroke", "#5c4329"); d1.setAttribute("stroke-width", ".7"); out.appendChild(d1);
    const d2 = dk.cloneNode(true) as Element; d2.setAttribute("stroke", "#5c4329"); d2.setAttribute("stroke-width", "2.6"); d2.setAttribute("stroke-dasharray", ".3 1.3"); d2.setAttribute("stroke-linecap", "butt"); d2.setAttribute("opacity", ".8"); out.appendChild(d2);
        // contours in brown ink, the 100 m ones a little heavier
    // a knoll's own small closed ring is drawn faint: bare, it read as a pond or a pen (it has no hachures, see above)
    const small = (sub: string) => { const q = sub.trim().split(/\s*L\s*/).map(t => t.trim().split(/\s+/).map(Number)), [a, b] = q[0], [c, d] = q[q.length - 1];
      if (Math.hypot(a - c, b - d) >= 1.5) return false; const xs = q.map(t => t[0]), ys = q.map(t => t[1]);
      return Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)) * ppu < 100; };
    for (let i = 12; i <= 22; i++) { const e = kids[i] as Element, major = e.getAttribute("stroke-width") === "0.9";
      const subs = (e.getAttribute("d") ?? "").split("M").slice(1);
      for (const [part, faint] of [[subs.filter(q => !small(q)), false], [subs.filter(small), true]] as [string[], boolean][]) { if (!part.length) continue;
        const c = e.cloneNode(true) as Element; c.setAttribute("d", part.map(q => "M" + q).join(""));
        c.setAttribute("stroke", "#6b5235"); c.setAttribute("stroke-width", major ? ".42" : ".26"); c.setAttribute("opacity", faint ? ".22" : major ? ".85" : ".6"); out.appendChild(c); } }
    // hachures
    for (const g of hach) out.appendChild(el("path", { d: g.d, stroke: "#4f3b28", "stroke-width": g.w, "stroke-linecap": "round", fill: "none", opacity: .9 }));
    // streams and rivers: wash, then ink
    const water: Element[] = region ? [kids[30], kids[31], kids[32]] : [kids[23], kids[30], kids[31], kids[32]];
    if (region) { const c = kids[23].cloneNode(true) as Element; c.setAttribute("stroke", "#8aa1a8"); c.setAttribute("stroke-width", ".3"); c.setAttribute("opacity", ".35"); out.appendChild(c); } // small streams: faint at region scale
    for (const e of water) { const c = e.cloneNode(true) as Element; c.setAttribute("stroke", "#bfd0d2"); c.setAttribute("stroke-width", String(+(e.getAttribute("stroke-width") ?? 1) * 1.7)); c.setAttribute("opacity", ".6"); out.appendChild(c); }
    for (const e of water) { const c = e.cloneNode(true) as Element; c.setAttribute("stroke", "#4c6772"); c.setAttribute("stroke-width", String(+(e.getAttribute("stroke-width") ?? 1) * 0.42)); c.setAttribute("opacity", "1"); out.appendChild(c); }
    // tracks: ochre wash, then ink
    for (let i = 52; i <= 61; i++) { if (hidden.includes(i)) continue; const e = kids[i] as Element;
      const wsh = e.cloneNode(true) as Element; wsh.setAttribute("stroke", "#d7b77a"); wsh.setAttribute("stroke-width", "2.6"); wsh.removeAttribute("stroke-dasharray"); wsh.setAttribute("opacity", ".35"); out.appendChild(wsh);
      const ink = e.cloneNode(true) as Element; ink.setAttribute("stroke", "#5c4329"); ink.setAttribute("stroke-width", ".55");
      if ((e.getAttribute("stroke-dasharray") ?? "").startsWith("6")) ink.removeAttribute("stroke-dasharray"); else ink.setAttribute("stroke-dasharray", "1.6 1.2");
      ink.setAttribute("opacity", ".95"); out.appendChild(ink); }
    // symbols at the centres of the relief's own trees, reeds and heath, upright on the turned sheet
    const at = (e: Element) => { const bb = (e as SVGGraphicsElement).getBBox(); return [bb.x + bb.width / 2, bb.y + bb.height / 2]; };
    const sym = (cx: number, cy: number, body: string) => { const g = el("g", { transform: `rotate(${angle} ${cx} ${cy})` }); g.innerHTML = body; out.appendChild(g); };
    for (const t of [...kids[26].children]) { const [cx, cy] = at(t);
      sym(cx, cy, `<ellipse cx="${cx + 1.3}" cy="${cy + 2.3}" rx="2.2" ry=".6" fill="#7d6b4e" opacity=".25"/>` +
        `<path d="M${cx} ${cy + 2.4}V${cy + 1}" stroke="#3a3024" stroke-width=".35"/>` +
        `<path d="M${cx} ${cy - 3.2}l1.5 2.3h-.7l1.3 2.1h-.9l1.1 1.6h-4.6l1.1 -1.6h-.9l1.3 -2.1h-.7z" fill="#8e9a6a" stroke="#2f281e" stroke-width=".3" stroke-linejoin="round"/>`); }
    for (const t of [...kids[27].children]) { const [cx, cy] = at(t);
      sym(cx, cy, `<path d="M${cx - 1.8} ${cy + .8}h3.6M${cx - .8} ${cy + .8}l-.4 -1.2M${cx} ${cy + .8}v-1.4M${cx + .8} ${cy + .8}l.4 -1.2" stroke="#5e6142" stroke-width=".22" fill="none" opacity=".9"/>`); }
    for (const t of [...kids[28].children]) { const [cx, cy] = at(t);
      sym(cx, cy, `<path d="M${cx - .5} ${cy + .4}l-.2 -.8M${cx} ${cy + .4}v-.9M${cx + .5} ${cy + .4}l.2 -.8" stroke="#7a7650" stroke-width=".16" fill="none" opacity=".6"/>`); }
    root.innerHTML = `<defs><filter id="soft" x="-5%" y="-5%" width="110%" height="110%"><feGaussianBlur stdDeviation="1.6"/></filter><filter id="seawash" x="-5%" y="-5%" width="110%" height="110%"><feGaussianBlur stdDeviation="5"/></filter></defs>`;
    root.appendChild(out);
    root.setAttribute("viewBox", mapBox.join(" ")); root.setAttribute("width", String(planPx[0])); root.setAttribute("height", String(planPx[1]));
    root.setAttribute("preserveAspectRatio", "none");
  }, { mapBox, planPx, hach, angle: v.angle ?? 0, hidden, region, ppu: scale });
  const plan = join(ensureDir(OUT), `${name}-working-plan.png`);
  await page.screenshot({ path: plan }); await page.close();

  // 2. lift it
  const outY = region ? 0 : p.top + y0 - 12;
  const lifted = await renderProjection(p, f, { png: plan, box: mapBox }, npy, scale, inBox, outY, region ? undefined : hh, { height: hf, feathers: region ? [{ x0: f.pad[0], x1: f.pad[0] + 40, color: "#ece6d8" }] : [] });
  const liftedPng = join(OUT, `${name}-working-lifted.png`); writeFileSync(liftedPng, lifted);

  // 3. the sheet
  const gk = (v.glyphScale ?? 1) * 0.85, feet: Record<string, [number, number]> = {};
  const shown = v.glyphs.filter((g: any) => all || !g.tie || ["wendford", "pells_mill"].includes(g.tie));
  const glyphs = opts.bare && !opts.signPieces ? "" : shown.map((g: any, i: number) => {
    const [u, sy] = projectPoint(p, f, h, g.at[0], g.at[1], hf); feet[g.note ?? g.kind] = [u, sy];
    return `<g data-i="${i}" data-place="${g.place ?? g.tie ?? ""}" data-name="${(g.note ?? g.kind).replace(/"/g, "")}" data-kind="${g.kind}" transform="translate(${u} ${sy}) scale(${gk}) translate(${-g.at[0]} ${-g.at[1]})">${(signs ? signSvg : glyphSvg)(g)}</g>`;
  }).join("");
  page = await b.newPage({ viewport: { width: W, height: H } });
  const bg = "data:image/png;base64," + readFileSync(liftedPng).toString("base64");
  const grid = 64;
  await page.setContent(`<html><body style="margin:0;background:#efe5cf"><div style="position:relative;width:${W}px;height:${H}px;overflow:hidden">
    <svg width="${W}" height="${H}" style="position:absolute;inset:0">
      <defs>
        <linearGradient id="fadeTop" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="${region ? .2 : .14}" stop-color="#fff" stop-opacity="1"/></linearGradient>
        <linearGradient id="fadeRight" x1="0" y1="0" x2="1" y2="0"><stop offset=".9" stop-color="#fff" stop-opacity="1"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
        <mask id="ink"><rect width="${W}" height="${H}" fill="url(#fadeTop)"/></mask>
        <mask id="ink2"><rect width="${W}" height="${H}" fill="url(#fadeRight)"/></mask>
        <filter id="grain" x="0" y="0" width="100%" height="100%">
          <feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" seed="4" result="n"/>
          <feColorMatrix in="n" type="matrix" values="0 0 0 0 .35  0 0 0 0 .27  0 0 0 0 .18  0 0 0 -.9 .62"/></filter>
        <filter id="stain" x="0" y="0" width="100%" height="100%">
          <feTurbulence type="fractalNoise" baseFrequency=".0035" numOctaves="3" seed="11" result="n"/>
          <feColorMatrix in="n" type="matrix" values="0 0 0 0 .55  0 0 0 0 .42  0 0 0 0 .25  0 0 0 -1.6 .95"/></filter>
        <filter id="crease"><feGaussianBlur stdDeviation="2.2"/></filter>
      </defs>
      <g mask="url(#ink2)"><g mask="url(#ink)"><image href="${bg}" width="${W}" height="${H}" preserveAspectRatio="none"/></g></g>
      <g stroke="#6f6a5e" stroke-width="1" opacity=".16">${Array.from({ length: Math.ceil(W / grid) }, (_, i) => `<path d="M${i * grid + 12} 0V${H}"/>`).join("")}${Array.from({ length: Math.ceil(H / grid) }, (_, i) => `<path d="M0 ${i * grid + 20}H${W}"/>`).join("")}</g>
      <svg viewBox="${x0} ${outY} ${w} ${hh}" width="${W}" height="${H}">${glyphs}</svg>
      <rect width="${W}" height="${H}" filter="url(#stain)" opacity=".22" style="mix-blend-mode:multiply"/>
      <rect width="${W}" height="${H}" filter="url(#grain)" opacity=".2" style="mix-blend-mode:multiply"/>
      <g filter="url(#crease)"><path d="M${W / 2 - 2} 0V${H}" stroke="#6b5a40" stroke-width="3" opacity=".22"/><path d="M${W / 2 + 3} 0V${H}" stroke="#fffaf0" stroke-width="3" opacity=".5"/>
        <path d="M0 ${H / 2 - 2}H${W}" stroke="#6b5a40" stroke-width="3" opacity=".18"/><path d="M0 ${H / 2 + 3}H${W}" stroke="#fffaf0" stroke-width="3" opacity=".45"/></g>
      <rect width="${W}" height="${H}" fill="none" stroke="#7d6a4e" stroke-width="40" opacity=".08" filter="url(#crease)"/>
    </svg></div></body></html>`);
  const png = join(OUT, `${name}-working-${opts.bare ? "bare" + (opts.roads?.length ? "-road" + opts.roads.join("-") : "") : signs ? "signs" : "code"}${all ? "-all" : ""}-k${k}.png`);
  // each glyph's box in sheet pixels, for the miniature cut-outs (miniature.ts)
  const boxes = await page.evaluate(() => [...document.querySelectorAll("g[data-name]")].map(g => {
    const r = (g as SVGGraphicsElement).getBoundingClientRect(); return { i: Number(g.getAttribute("data-i")), name: g.getAttribute("data-name"), kind: g.getAttribute("data-kind"), box: [r.x, r.y, r.width, r.height] };
  }).filter(b => b.box[2] > 0 && b.box[3] > 0)); // a place with no sign (the Dead Man's drawing stands there) has no box
  let pieces: SignPiece[] = [];
  if (opts.signPieces) { // every layer but the signs hidden, the paper clear: one cut-out per sign
    await page.evaluate(() => { document.body.style.background = "transparent";
      const top = document.querySelector("div > svg")!; for (const c of [...top.children]) if (!(c.tagName === "svg")) (c as SVGElement).style.display = "none"; });
    for (const bx of boxes as any[]) {
      const i: number = bx.i;
      await page.evaluate((i: number) => { for (const g of document.querySelectorAll("g[data-name]") as NodeListOf<SVGGElement>)
        g.style.visibility = Number(g.getAttribute("data-i")) === i ? "visible" : "hidden"; }, i);
      const g = shown[i], pad = 4, [x, y, bw, bh] = bx.box;
      const clip = { x: Math.max(0, Math.floor(x - pad)), y: Math.max(0, Math.floor(y - pad)), width: Math.ceil(bw + 2 * pad), height: Math.ceil(bh + 2 * pad) };
      pieces.push({ i, place: g.place ?? g.tie, kind: g.kind, name: bx.name, box: [clip.x, clip.y, clip.width, clip.height], png: await page.screenshot({ clip, omitBackground: true }) });
    }
  } else await page.screenshot({ path: png });
  await b.close();
  const feetPx = Object.fromEntries(Object.entries(feet).map(([n, [u, sy]]) => [n, [(u - x0) * scale, (sy - outY) * scale]]));
  if (!opts.signPieces) writeFileSync(png.replace(/\.png$/, "-feet.json"), JSON.stringify({ view: name, projection: p, window: [x0, outY, w, hh], scale, feet, feetPx, boxes }, null, 1));
  return { png, pieces };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const args = process.argv.slice(2), all = args.includes("--all"), signs = args.includes("--signs");
  const [name = "wendford-area-turned", k] = args.filter(a => !a.startsWith("--"));
  console.log((await workingCopy(name, k ? Number(k) : undefined, all, signs)).png);
}
