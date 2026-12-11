// `/art` logs one line per request (path, status, why), so a live bug with a missing picture shows in
// the table's stderr; the token never does. No engine, no model.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import type { IncomingMessage, ServerResponse } from "node:http";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { ArtGate, serveArt } from "../src/seat-wire/art.ts";
import type { TableEvent } from "../src/table/types.ts";

const token = "0123456789abcdef0123456789abcdef";

function ask(url: string, auth = `Bearer ${token}`): { lines: string[]; status: () => number } {
  const lines: string[] = [];
  let status = 0;
  const req = { url, method: "GET", headers: { authorization: auth } } as unknown as IncomingMessage;
  const res = { writeHead: (s: number) => ((status = s), { end: () => undefined }) } as unknown as ServerResponse;
  const roots = (() => {
    const dir = mkdtempSync(path.join(tmpdir(), "nat20-artlog-"));
    mkdirSync(path.join(dir, "wend/places/pictures"), { recursive: true });
    writeFileSync(path.join(dir, "wend/places/pictures/mill-yard.jpg"), "yard");
    return { worlds: dir, portraits: dir };
  })();
  const gate = new ArtGate();
  gate.see({ kind: "situation", place: { name: "Yard", picture: { art: "places/wend/mill-yard.jpg", focus: { x: 0.5, y: 0.5 }, shows: "" } } } as unknown as TableEvent);
  serveArt(req, res, token, gate, roots, (line) => lines.push(line));
  return { lines, status: () => status };
}

test("/art logs path, status and why for every request, never the token", () => {
  const served = ask("/art/places/wend/mill-yard.jpg");
  assert.deepEqual(served.lines, ["art 200 places/wend/mill-yard.jpg ok"]);
  assert.deepEqual(ask("/art/places/wend/cellar.jpg").lines, ["art 404 places/wend/cellar.jpg gate"]);
  assert.deepEqual(ask("/art/map/wend/area-light.webp").lines, ["art 404 map/wend/area-light.webp gate"]);
  const wrong = ask("/art/places/wend/mill-yard.jpg", "Bearer ffffffffffffffffffffffffffffffff");
  assert.deepEqual(wrong.lines, ["art 401 /art/places/wend/mill-yard.jpg token"]);
  const leaked = ask(`/art/places/wend/mill-yard.jpg?token=${token}`);
  assert.equal(leaked.status(), 400);
  assert.ok(!leaked.lines.join("\n").includes(token));
  // In the path, with no header: refused, and the path is not logged.
  const inPath = ask(`/art/portraits/${token}.jpg`, "");
  assert.equal(inPath.status(), 400);
  assert.deepEqual(inPath.lines, ["art 400 (path withheld) token-in-url"]);
  // A decoded newline in the path stays on its own line, escaped.
  const forged = ask("/art/places/wend/x%0Aart%20200%20forged.jpg");
  assert.equal(forged.lines.length, 1);
  assert.ok(!forged.lines[0]!.includes("\n"), forged.lines[0]);
});
