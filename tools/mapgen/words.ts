// The words a bake of the party map laid out (MAP-40): the notes' and names' lines in both languages, hashed.
// layout.json keeps the hash it was baked with; the layout test refuses a layout whose words changed since.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";

export function wordsHash(world: string): string {
  const read = (p: string) => JSON.parse(readFileSync(p, "utf8"));
  const notes = read(join(world, "margin-notes.json")).notes.map((n: any) => [n.id, n.sheet, n.en, n.ru]);
  const names = read(join(world, "sheets", "names.json")).names.map((n: any) => [n.sign ?? n.id, n.sheet, n.en, n.ru]);
  return createHash("sha256").update(JSON.stringify({ notes, names })).digest("hex");
}
