// The chapter page's drawings (nat20-app design §7.2, decisions 23 to 29): each drawing a place opens with,
// repainted in the page's inks rather than the map's. The Dead Man's pencil becomes `ink-2` at 1.7 times its weight,
// the company's ink (blue on the drawing) becomes `ink`, baked for the light and the dark theme, so the phone tints nothing.
// Sources are the map's own drawings (input/drawings/) and the ones made for the page alone (input/drawings/page/),
// which never go onto the map. Writes worlds/wend/chapter/<theme>/<id>.webp for every drawing in
// worlds/wend/chapter/drawings.json. Usage: npm run map:chapter (seconds; PAGE_CHROMIUM names another Chromium).
import { mkdirSync, rmSync } from "node:fs";
import { launch, readJson, readFileSync, writeFileSync, join, HERE, isMain } from "./lib.ts";

const WORLD = join(HERE, "..", "..", "worlds", "wend");
const OUT = join(WORLD, "chapter");
const DRAWINGS = join(HERE, "input", "drawings");
/** The tallest the page draws one (132 pt), at the phone's 3x. */
const HEIGHT = 396;
/** The pencil's weight on the page against the map's (design §7.2). */
const WEIGHT = 1.7;
/** The app's `ink-2` and `ink`, light and dark (nat20-app Theme.xcassets). */
const INKS = {
  light: { pencil: [0x47, 0x50, 0x5f], company: [0x13, 0x18, 0x20] },
  dark: { pencil: [0xb4, 0xba, 0xc6], company: [0xf1, 0xee, 0xe8] },
} as const;

/** One drawing: its cleaned PNG under input/drawings/, turned as on the map. Blue lines on it are the company's ink. */
export interface ChapterArt {
  file: string;
  flip?: boolean;
}

const data = (file: string) => "data:image/png;base64," + readFileSync(join(DRAWINGS, `${file}.png`)).toString("base64");

async function bake() {
  const book = readJson<{ art: Record<string, ChapterArt> }>(join(OUT, "drawings.json"));
  const browser = await launch(), page = await browser.newPage();
  for (const theme of ["light", "dark"] as const) rmSync(join(OUT, theme), { recursive: true, force: true });
  for (const [id, art] of Object.entries(book.art)) {
    for (const theme of ["light", "dark"] as const) {
      const uri = await page.evaluate(async ({ src, flip, inks, weight, height }: any) => {
        const i = new Image(); i.src = src; await i.decode();
        const W = i.width, H = i.height, c = document.createElement("canvas"); c.width = W; c.height = H;
        const x = c.getContext("2d")!; x.fillStyle = "#fff"; x.fillRect(0, 0, W, H); x.drawImage(i, 0, 0);
        const im = x.getImageData(0, 0, W, H), d = im.data;
        let x0 = W, y0 = H, x1 = -1, y1 = -1;
        for (let j = 0; j < W * H; j++) {
          const t = j * 4, r = d[t]!, g = d[t + 1]!, b = d[t + 2]!;
          // the company's ink is blue on the drawing (blue over red by more than 18); the rest is the Dead Man's pencil
          const rgb = b - r > 18 ? inks.company : inks.pencil;
          const a = Math.min(255, (255 - (0.299 * r + 0.587 * g + 0.114 * b)) * weight);
          d[t] = rgb[0]; d[t + 1] = rgb[1]; d[t + 2] = rgb[2]; d[t + 3] = a < 8 ? 0 : a;
          if (a >= 8) { const px = j % W, py = (j - px) / W; x0 = Math.min(x0, px); y0 = Math.min(y0, py); x1 = Math.max(x1, px); y1 = Math.max(y1, py); }
        }
        x.putImageData(im, 0, 0);
        // cropped to what was drawn, with a little air, scaled to the page's height
        const pad = 6, cw = x1 - x0 + 1 + 2 * pad, ch = y1 - y0 + 1 + 2 * pad, k = height / ch;
        const out = document.createElement("canvas"); out.width = Math.round(cw * k); out.height = height;
        const o = out.getContext("2d")!; o.imageSmoothingQuality = "high";
        if (flip) { o.translate(out.width, 0); o.scale(-1, 1); }
        o.drawImage(c, x0 - pad, y0 - pad, cw, ch, 0, 0, out.width, out.height);
        return out.toDataURL("image/webp", 0.9);
      }, { src: data(art.file), flip: art.flip ?? false, inks: INKS[theme], weight: WEIGHT, height: HEIGHT });
      const file = join(OUT, theme, `${id}.webp`);
      mkdirSync(join(file, ".."), { recursive: true });
      writeFileSync(file, Buffer.from(uri.split(",")[1]!, "base64"));
    }
    console.log(`chapter ${id}`);
  }
  await browser.close();
}

if (isMain(import.meta.url)) await bake();
