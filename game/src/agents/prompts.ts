// The tunable prompt text (AGT-152, sign-in design §5.6): the Narrator's craft and voice, the AI
// players' rules primer and table manners, and a `model` part for the lines the model at the table
// needs. One file per role in `game/prompts/` (`dm.md`, `player.md`), each one Langfuse text prompt
// of the same name. A file is split into parts by `# <part>` headings; the code picks the parts and
// fills `{{variables}}`, since a Langfuse prompt has no conditions. A run reads the files. A bench run
// on Stas's Mac with `PROMPTS=langfuse:<label>` reads the labelled versions from Langfuse instead, so
// a prompt is tried with no code change; `npm run prompts:pull` writes a label back to the files.
// Every traced generation links the role's prompt and version (`promptLink`). The parts and
// variables each prompt must have are `PROMPT_SHAPE`, checked on every load from Langfuse and by
// the tests for the files.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import path from "node:path";
import { REPO } from "../paths.ts";

/** Where the prompt files live. */
export const PROMPTS_DIR = path.join(REPO, "game/prompts");

/** The prompts, one per role that has tunable text. */
export const PROMPT_NAMES = ["dm", "player"] as const;
export type PromptName = (typeof PROMPT_NAMES)[number];

/** The class blocks of the `player` prompt, one per class a pregen can have. */
export const CLASS_PARTS = ["barbarian", "cleric", "fighter", "wizard"] as const;

/**
 * What each prompt must hold, checked when a label loads, so a Langfuse edit that drops a part or
 * adds a variable stops the bench before play. The `dm` prompt's other parts are craft, in file
 * order, so a craft part can be added in Langfuse; the `player` prompt takes no other part.
 */
export const PROMPT_SHAPE: Record<PromptName, { parts: readonly string[]; vars: readonly string[]; open: boolean }> = {
  dm: { parts: ["model"], vars: [], open: true },
  player: { parts: ["rules", ...CLASS_PARTS, "character", "team", "model"], vars: ["name"], open: false },
};

/** A prompt as a run uses it: its text, and the Langfuse version and label it came from, if any. */
export interface Prompt {
  name: PromptName;
  /** The text Langfuse holds: the file without its front matter. */
  text: string;
  /** The Langfuse version: from the file's front matter after a pull, or from Langfuse live. */
  version?: number;
  label?: string;
}

/** Where a run reads its prompts: the files, or a Langfuse label (bench runs only). */
export type PromptSource = { kind: "files" } | { kind: "langfuse"; label: string };

const FRONT = /^---\n([\s\S]*?)\n---\n/;

function digest(text: string): string {
  return createHash("sha256").update(text).digest("hex").slice(0, 16);
}

/**
 * A prompt file's text and the Langfuse version its front matter records. The version holds only
 * while the text is the one pulled or pushed (its `sha256`): a hand edit since then is a text no
 * version has, so it links none.
 */
export function parsePromptFile(name: PromptName, raw: string): Prompt {
  const front = FRONT.exec(raw);
  const text = front ? raw.slice(front[0].length) : raw;
  const field = (key: string) => (front ? new RegExp(`^${key}:\\s*(.+)$`, "m").exec(front[1])?.[1].trim() : undefined);
  const version = Number(field("version"));
  const label = field("label");
  const same = field("sha256") === digest(text);
  return { name, text, ...(same && Number.isInteger(version) && version > 0 ? { version, ...(label ? { label } : {}) } : {}) };
}

/** The file `prompts:pull` and `prompts:push` write: the front matter records where the text came from. */
export function promptFile(prompt: Required<Prompt>): string {
  return `---\nversion: ${prompt.version}\nlabel: ${prompt.label}\nsha256: ${digest(prompt.text)}\n---\n${prompt.text}`;
}

export function readPromptFile(name: PromptName, dir = PROMPTS_DIR): Prompt {
  return parsePromptFile(name, readFileSync(path.join(dir, `${name}.md`), "utf8"));
}

/** What `usePrompts` loaded; a prompt not loaded is read from its file on first use. */
const active = new Map<PromptName, Prompt>();

export function prompt(name: PromptName): Prompt {
  let found = active.get(name);
  if (!found) active.set(name, (found = readPromptFile(name)));
  return found;
}

/** Uses these prompts from now on, in place of the files; `undefined` goes back to the files. */
export function setPrompts(prompts: Prompt[] | undefined): void {
  active.clear();
  for (const p of prompts ?? []) active.set(p.name, p);
}

const PART = /^# (\S+)[ \t]*$/gm;

/** A prompt's parts by name, in file order. A part named twice throws: the second would drop the first. */
export function promptParts(text: string): Map<string, string> {
  const heads = [...text.matchAll(PART)];
  const parts = new Map<string, string>();
  heads.forEach((h, i) => {
    if (parts.has(h[1])) throw new Error(`a prompt has two parts "# ${h[1]}"`);
    parts.set(h[1], text.slice(h.index + h[0].length, heads[i + 1]?.index ?? text.length).trim());
  });
  return parts;
}

/** Throws when `prompt` misses a part, has one it may not, or uses a variable the code doesn't fill. */
export function checkPrompt(prompt: Prompt): void {
  const shape = PROMPT_SHAPE[prompt.name];
  const parts = promptParts(prompt.text);
  for (const part of shape.parts) if (!parts.has(part)) throw new Error(`prompt ${prompt.name} has no part "# ${part}"`);
  for (const [part, body] of parts) {
    if (!shape.open && !shape.parts.includes(part)) throw new Error(`prompt ${prompt.name} has a part "# ${part}" the table doesn't use`);
    for (const [, key] of body.matchAll(/\{\{(\w+)\}\}/g)) {
      if (!shape.vars.includes(key)) throw new Error(`prompt ${prompt.name}, part ${part}: {{${key}}} is not a variable the table fills`);
    }
  }
}

/**
 * One part of a prompt with its `{{variables}}` filled. A missing part or variable throws, so a
 * renamed part or a typo in Langfuse stops the run before play rather than dropping text.
 */
export function promptPart(name: PromptName, part: string, vars: Record<string, string> = {}): string {
  const body = promptParts(prompt(name).text).get(part);
  if (body === undefined) throw new Error(`prompt ${name} has no part "# ${part}"`);
  return body.replace(/\{\{(\w+)\}\}/g, (_, key: string) => {
    if (!(key in vars)) throw new Error(`prompt ${name}, part ${part}: no value for {{${key}}}`);
    return vars[key];
  });
}

/** The parts' names in file order. */
export function partNames(name: PromptName): string[] {
  return [...promptParts(prompt(name).text).keys()];
}

/** What a traced generation of this role links to in Langfuse; nothing for a file never pulled. */
export function promptLink(role: string | undefined): { name: string; version: number; isFallback: boolean } | undefined {
  const name = PROMPT_NAMES.find((n) => n === role);
  const version = name ? prompt(name).version : undefined;
  return name && version !== undefined ? { name, version, isFallback: false } : undefined;
}

/** `PROMPTS=langfuse:<label>`; anything else, or nothing, is the files. */
export function promptSource(env: NodeJS.ProcessEnv = process.env): PromptSource {
  const value = env.PROMPTS?.trim();
  if (!value || value === "files") return { kind: "files" };
  const label = /^langfuse:([\w.-]+)$/.exec(value)?.[1];
  if (!label) throw new Error(`PROMPTS=${value}: expected "files" or "langfuse:<label>"`);
  return { kind: "langfuse", label };
}

/** The Langfuse keys a prompt call needs. */
export interface LangfuseKeys {
  LANGFUSE_PUBLIC_KEY: string;
  LANGFUSE_SECRET_KEY: string;
  LANGFUSE_BASE_URL: string;
}

function auth(keys: LangfuseKeys): Record<string, string> {
  return { authorization: `Basic ${Buffer.from(`${keys.LANGFUSE_PUBLIC_KEY}:${keys.LANGFUSE_SECRET_KEY}`).toString("base64")}` };
}

/** Langfuse refused a prompt; `status` 404 means no version carries the label. */
export class PromptFetchError extends Error {
  readonly status: number;
  constructor(message: string, status: number) {
    super(message);
    this.status = status;
  }
}

/** The version of `name` that carries `label` in Langfuse. */
export async function fetchPrompt(name: PromptName, label: string, keys: LangfuseKeys, fetcher: typeof fetch = fetch): Promise<Required<Prompt>> {
  const url = `${keys.LANGFUSE_BASE_URL.replace(/\/$/, "")}/api/public/v2/prompts/${encodeURIComponent(name)}?label=${encodeURIComponent(label)}`;
  const response = await fetcher(url, { headers: auth(keys) });
  if (!response.ok) throw new PromptFetchError(`Langfuse prompt ${name}@${label}: HTTP ${response.status} ${(await response.text()).slice(0, 200)}`, response.status);
  const body = (await response.json()) as { type?: string; prompt?: unknown; version?: number };
  if (body.type !== "text" || typeof body.prompt !== "string" || typeof body.version !== "number") throw new Error(`Langfuse prompt ${name}@${label} is not a text prompt`);
  return { name, text: body.prompt, version: body.version, label };
}

/** Saves `text` as a new version of `name` in Langfuse with `labels`; returns its version. */
export async function pushPrompt(name: PromptName, text: string, labels: string[], keys: LangfuseKeys, fetcher: typeof fetch = fetch): Promise<number> {
  const response = await fetcher(`${keys.LANGFUSE_BASE_URL.replace(/\/$/, "")}/api/public/v2/prompts`, {
    method: "POST",
    headers: { ...auth(keys), "content-type": "application/json" },
    body: JSON.stringify({ name, type: "text", prompt: text, labels, commitMessage: "npm run prompts:push" }),
  });
  if (!response.ok) throw new Error(`Langfuse prompt ${name}: push answered HTTP ${response.status} ${(await response.text()).slice(0, 200)}`);
  return ((await response.json()) as { version: number }).version;
}

/**
 * Loads the run's prompts from `source` before any agent is made. A Langfuse label that can't be
 * read stops the run: a bench must never quietly fall back to the files.
 */
export async function usePrompts(source: PromptSource, keys: LangfuseKeys | undefined, fetcher: typeof fetch = fetch): Promise<Prompt[]> {
  if (source.kind === "files") {
    setPrompts(undefined);
    return PROMPT_NAMES.map(prompt);
  }
  if (!keys) throw new Error(`PROMPTS=langfuse:${source.label} needs the LANGFUSE_* keys`);
  const prompts = await Promise.all(PROMPT_NAMES.map((name) => fetchPrompt(name, source.label, keys, fetcher)));
  prompts.forEach(checkPrompt);
  setPrompts(prompts);
  return prompts;
}

/** One line for the run's console: which prompt versions it plays. */
export function promptsLine(prompts: Prompt[]): string {
  return `prompts: ${prompts.map((p) => `${p.name}${p.version !== undefined ? ` v${p.version}` : " (files, never pulled)"}${p.label ? ` @${p.label}` : ""}`).join(", ")}`;
}
