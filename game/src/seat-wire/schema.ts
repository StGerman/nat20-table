// The seat wire's hash (AGT-141, decision 0090): the messages are in messages.ts, which the page
// bundles; the hash is made here with node:crypto, and the page's build writes it in.
//
// The messages carry the table's own events and prompts as loose `{kind}` objects, so their
// schema alone would not change when an event's body does. The hash also covers those bodies
// (CON-42): the type declarations of `TableEvent`, `HumanPrompt` and every seat type they hold, with
// comments and spacing taken out, and the engine contract's own schema hash for the engine types
// inside them. A changed field changes the hash; a changed comment or function does not.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { z } from "zod";
import { HostMessageSchema, PageMessageSchema, WIRE_VERSION } from "./messages.ts";

export * from "./messages.ts";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");

/** The exported types that make up an event's, a prompt's or an intent's body, by file. A new type an event holds joins this list. */
const BODY_TYPES: Record<string, readonly string[]> = {
  "game/src/table/types.ts": ["TableEvent", "PlayerIntent", "HumanPrompt"],
  "game/src/table/seat-data.ts": ["SeatUnavailable", "SeatUse", "SeatSheet", "SeatCard", "SeatRoad", "SeatPositions", "SeatPlace"],
  "game/src/table/situation.ts": ["SituationCreature", "Situation"],
  "game/src/table/choices.ts": ["ChoiceAct", "Choice"],
};

/** The wire as JSON Schema: what the page is built against. */
function wireSchema(): Record<string, unknown> {
  return { version: WIRE_VERSION, host: z.toJSONSchema(HostMessageSchema), page: z.toJSONSchema(PageMessageSchema) };
}

/** A file's `export type` and `export interface` declarations, comments and spacing out. */
export function typeSurface(source: string): string[] {
  const code = source.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[^:"'`])\/\/.*$/gm, "$1");
  const out: string[] = [];
  const start = /^export (?:type|interface) /gm;
  for (let m = start.exec(code); m; m = start.exec(code)) {
    let depth = 0;
    let i = m.index;
    for (; i < code.length; i++) {
      const c = code[i]!;
      if ("{([<".includes(c)) depth++;
      else if ("})]>".includes(c) && !(c === ">" && code[i - 1] === "=")) depth--;
      // A type ends at its `;` at the top; an interface at the brace that closes it.
      if (depth === 0 && (c === ";" || (c === "}" && code.slice(m.index, m.index + 17) === "export interface "))) break;
    }
    out.push(code.slice(m.index, i + 1).replace(/\s+/g, " ").trim());
    start.lastIndex = i + 1;
  }
  return out;
}

function bodies(): Record<string, string> {
  const out: Record<string, string> = {};
  for (const [file, names] of Object.entries(BODY_TYPES)) {
    const declared = new Map(typeSurface(readFileSync(path.join(ROOT, file), "utf8")).map((d) => [/^export (?:type|interface) (\w+)/.exec(d)![1]!, d]));
    for (const name of names) {
      const d = declared.get(name);
      if (!d) throw new Error(`seat wire hash: ${file} declares no ${name}`);
      out[name] = d;
    }
  }
  out.engine = readFileSync(path.join(ROOT, "generated/nat20-api.schema.sha256"), "utf8").trim();
  return out;
}

/** The sha256 of the wire's JSON Schema and of its events' and prompts' bodies, sent in `hello`. */
export const WIRE_HASH = createHash("sha256")
  .update(JSON.stringify({ ...wireSchema(), bodies: bodies() }))
  .digest("hex");
