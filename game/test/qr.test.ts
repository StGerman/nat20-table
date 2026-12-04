// The QR code a `--seat-lan` run prints (CON-41): read back from the printed lines, it is the
// printed link, tokens included. No engine, no model.
import assert from "node:assert/strict";
import { test } from "node:test";
import { createRequire } from "node:module";
import { qrLines } from "../src/play/qr.ts";
import { tableLink } from "../src/play/listener.ts";

/** jsQR is CommonJS: its export is the function itself. */
const jsQR = createRequire(import.meta.url)("jsqr") as typeof import("jsqr").default;

/** The printed lines as an image, each module a 4-pixel square: the upper half block's colour, then the cell's background. */
function pixels(lines: readonly string[]): { data: Uint8ClampedArray; width: number; height: number } {
  const rows: boolean[][] = [];
  for (const line of lines) {
    const cells = [...line.matchAll(/\x1b\[(\d+)m\x1b\[(\d+)m▀/g)];
    rows.push(cells.map((c) => c[1] === "30"), cells.map((c) => c[2] === "40"));
  }
  const scale = 4;
  const width = rows[0]!.length * scale;
  const height = rows.length * scale;
  const data = new Uint8ClampedArray(width * height * 4);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const v = rows[Math.floor(y / scale)]![Math.floor(x / scale)] ? 0 : 255;
      data.set([v, v, v, 255], (y * width + x) * 4);
    }
  return { data, width, height };
}

test("the printed QR code reads back as the printed link, tokens included", () => {
  const link = tableLink("192.168.1.23", 51734, "0123456789abcdef0123456789abcdef", "fedcba9876543210fedcba9876543210");
  const { data, width, height } = pixels(qrLines(link));
  assert.equal(jsQR(data, width, height)?.data, link);
});
