// The tunable prompt text (AGT-152, sign-in design §5.6): the Narrator's craft and voice, the AI
// players' rules primer and table manners, and a `model` part for the lines the model at the table
// needs. One file per role in `game/prompts/` (`dm.md`, `player.md`), each one Langfuse text prompt
// of the same name. A file is split into parts by `# <part>` headings; the code picks the parts and
// fills `{{variables}}`, since a Langfuse prompt has no conditions. A run reads the files. A bench run
// on Stas's Mac with `PROMPTS=langfuse:<label>` reads the labelled versions from Langfuse instead, so
// a prompt is tried with no code change; `npm run prompts:pull` writes a label back to the files.
// Every traced generation links the role's prompt and version (`promptLink`).
import { readFileSync } from "node:fs";
import path from "node:path";
import { REPO } from "../paths.ts";

/** Where the prompt files live. */
export const PROMPTS_DIR = path.join(REPO, "game/prompts");

/** The prompts, one per role that has tunable text. */
export const PROMPT_NAMES = ["dm", "player"] as const;
export type PromptName = (typeof PROMPT_NAMES)[number];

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

/** A prompt file's text and the version its front matter records. */
export function parsePromptFile(name: PromptName, raw: string): Prompt {
  const front = FRONT.exec(raw);
  const text = front ? raw.slice(front[0].length) : raw;
  const field = (key: string) => (front ? new RegExp(`^${key}:\\s*(.+)$`, "m").exec(front[1])?.[1].trim() : undefined);
  const version = field("version");
  const label = field("label");
  return { name, text, ...(version ? { version: Number(version) } : {}), ...(label ? { label } : {}) };
}

/** The file `prompts:pull` writes: the front matter records where the text came from. */
export function promptFile(prompt: Required<Prompt>): string {
  return `---\nversion: ${prompt.version}\nlabel: ${prompt.label}\n---\n${prompt.text}`;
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

/** A prompt's parts by name, in file order. */
export function promptParts(text: string): Map<string, string> {
  const heads = [...text.matchAll(PART)];
  return new Map(heads.map((h, i) => [h[1], text.slice(h.index + h[0].length, heads[i + 1]?.index ?? text.length).trim()]));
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

/** The version of `name` that carries `label` in Langfuse. */
export async function fetchPrompt(name: PromptName, label: string, keys: LangfuseKeys, fetcher: typeof fetch = fetch): Promise<Required<Prompt>> {
  const url = `${keys.LANGFUSE_BASE_URL.replace(/\/$/, "")}/api/public/v2/prompts/${encodeURIComponent(name)}?label=${encodeURIComponent(label)}`;
  const response = await fetcher(url, { headers: auth(keys) });
  if (!response.ok) throw new Error(`Langfuse prompt ${name}@${label}: HTTP ${response.status} ${(await response.text()).slice(0, 200)}`);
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
  setPrompts(prompts);
  return prompts;
}

/** One line for the run's console: which prompt versions it plays. */
export function promptsLine(prompts: Prompt[]): string {
  return `prompts: ${prompts.map((p) => `${p.name}${p.version !== undefined ? ` v${p.version}` : " (files, never pulled)"}${p.label ? ` @${p.label}` : ""}`).join(", ")}`;
}
