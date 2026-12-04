// The seat wire's hash (AGT-141, decision 0090): the messages are in messages.ts, which the page
// bundles; the hash is made here with node:crypto, and the page's build writes it in.
//
// The messages carry the table's own events and prompts as loose `{kind}` objects, so their
// schema alone would not change when an event's body does. The hash also covers those bodies
// (CON-42): the type declarations of `TableEvent`, `PlayerIntent`, `HumanPrompt` and every exported
// type of `game/src` they name, followed through the types those name, with
// comments and spacing taken out, and the engine contract's own schema hash for the engine types
// inside them. A changed field changes the hash; a changed comment or function does not.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { z } from "zod";
import { HostMessageSchema, PageMessageSchema, WIRE_VERSION } from "./messages.ts";

export * from "./messages.ts";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");

/** The types an event's, a prompt's or an intent's body starts from; every exported type of `game/src` they name, and the types those name, join them. */
const BODY_ROOTS = ["TableEvent", "PlayerIntent", "HumanPrompt"];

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

/** Every `.ts` file under `dir`. */
function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? sources(path.join(dir, e.name)) : e.name.endsWith(".ts") ? [path.join(dir, e.name)] : []));
}

/** Each body type's declarations by name, from the roots through every exported type they name (a name declared in two files keeps both). */
export function bodyTypes(declared: ReadonlyMap<string, readonly string[]>, roots: readonly string[]): Record<string, string> {
  const out: Record<string, string> = {};
  const todo = [...roots];
  for (let name = todo.pop(); name !== undefined; name = todo.pop()) {
    if (name in out) continue;
    const ds = declared.get(name);
    if (!ds) throw new Error(`seat wire hash: game/src declares no ${name}`);
    out[name] = ds.join(" ");
    for (const d of ds) for (const [ref] of d.matchAll(/\b[A-Z]\w*\b/g)) if (declared.has(ref) && !(ref in out)) todo.push(ref);
  }
  return Object.fromEntries(Object.entries(out).sort(([a], [b]) => a.localeCompare(b)));
}

function bodies(): Record<string, string> {
  const declared = new Map<string, string[]>();
  for (const file of sources(path.join(ROOT, "game/src")).sort()) {
    for (const d of typeSurface(readFileSync(file, "utf8"))) {
      const name = /^export (?:type|interface) (\w+)/.exec(d)![1]!;
      declared.set(name, [...(declared.get(name) ?? []), d]);
    }
  }
  return { ...bodyTypes(declared, BODY_ROOTS), engine: readFileSync(path.join(ROOT, "generated/nat20-api.schema.sha256"), "utf8").trim() };
}

/** The sha256 of the wire's JSON Schema and of its events' and prompts' bodies, sent in `hello`. */
export const WIRE_HASH = createHash("sha256")
  .update(JSON.stringify({ ...wireSchema(), bodies: bodies() }))
  .digest("hex");
