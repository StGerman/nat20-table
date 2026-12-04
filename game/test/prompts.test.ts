// The prompt files and their Langfuse labels (AGT-152).
import assert from "node:assert/strict";
import { after, test } from "node:test";
import { dmPrompt } from "../src/agents/dm.ts";
import { playerPrompt } from "../src/agents/player.ts";
import {
  checkPrompt,
  parsePromptFile,
  promptFile,
  promptLink,
  promptPart,
  promptParts,
  promptSource,
  promptsLine,
  readPromptFile,
  setPrompts,
  usePrompts,
  type LangfuseKeys,
} from "../src/agents/prompts.ts";
import { readPack } from "../src/pack/read.ts";
import { REPO } from "../src/paths.ts";

const KEYS: LangfuseKeys = { LANGFUSE_PUBLIC_KEY: "pk", LANGFUSE_SECRET_KEY: "sk", LANGFUSE_BASE_URL: "https://lf.test/" };
const PACK = readPack(`${REPO}/scenarios/the_silent_mill`);

after(() => setPrompts(undefined));

/** A stand-in for Langfuse's prompt endpoint: `dm` and `player` at one label, with these texts. */
function langfuse(texts: Record<string, string>, version = 7): { fetcher: typeof fetch; urls: string[] } {
  const urls: string[] = [];
  const fetcher = (async (url: string | URL) => {
    urls.push(String(url));
    const name = decodeURIComponent(/prompts\/([^?]+)/.exec(String(url))![1]);
    return new Response(JSON.stringify({ name, type: "text", prompt: texts[name], version }), { status: 200 });
  }) as typeof fetch;
  return { fetcher, urls };
}

test("PROMPTS picks the files or a Langfuse label, and nothing else", () => {
  assert.deepEqual(promptSource({}), { kind: "files" });
  assert.deepEqual(promptSource({ PROMPTS: "files" }), { kind: "files" });
  assert.deepEqual(promptSource({ PROMPTS: "langfuse:staging" }), { kind: "langfuse", label: "staging" });
  assert.throws(() => promptSource({ PROMPTS: "staging" }), /expected "files" or "langfuse:<label>"/);
});

test("a pulled file records its version and label, and round-trips to the same text", () => {
  const text = "# model\n\nTell it plainly.\n";
  const file = promptFile({ name: "dm", text, version: 4, label: "production" });
  assert.deepEqual(parsePromptFile("dm", file), { name: "dm", text, version: 4, label: "production" });
  assert.deepEqual(parsePromptFile("dm", `${file}Edited by hand.\n`), { name: "dm", text: `${text}Edited by hand.\n` }, "a text edited since has no version");
  assert.deepEqual(parsePromptFile("dm", file.replace("version: 4", "version: v4")), { name: "dm", text }, "nor has a version that is no number");
  assert.deepEqual(parsePromptFile("dm", text), { name: "dm", text }, "a file never pulled has no version");
  setPrompts([{ name: "dm", text }]);
  assert.equal(promptLink("dm"), undefined, "and links none");
  setPrompts(undefined);
});

test("the repo's files hold every part the code picks, and the model parts start empty", () => {
  for (const name of ["dm", "player"] as const) checkPrompt(readPromptFile(name));
  const dm = promptParts(readPromptFile("dm").text);
  assert.deepEqual([...dm.keys()], ["checks", "narration", "fights", "pacing", "social-scenes", "voice", "model"]);
  const player = promptParts(readPromptFile("player").text);
  assert.deepEqual([...player.keys()], ["rules", "barbarian", "cleric", "fighter", "wizard", "character", "team", "model"]);
  assert.equal(dm.get("model"), "");
  assert.equal(player.get("model"), "");
});

test("a label that drops a part, repeats one, adds one the table doesn't use or a variable it doesn't fill is refused", () => {
  const player = readPromptFile("player").text;
  assert.throws(() => checkPrompt({ name: "player", text: player.replace("# team", "# teams") }), /has no part "# team"/);
  assert.throws(() => checkPrompt({ name: "player", text: `${player}\n# hedge\n\nNo hedging.\n` }), /a part "# hedge" the table doesn't use/);
  assert.throws(() => checkPrompt({ name: "player", text: `${player}\n# team\n\nTwice.\n` }), /two parts "# team"/);
  assert.throws(() => checkPrompt({ name: "dm", text: `${readPromptFile("dm").text}\n{{name}}\n` }), /\{\{name\}\} is not a variable the table fills/);
  checkPrompt({ name: "dm", text: `# hedging\n\nNo hedging.\n\n${readPromptFile("dm").text}` });
});

test("a part fills its variables, and a missing part or variable stops the run", () => {
  setPrompts([{ name: "player", text: "# team\n\n{{name}} stays with the party.\n" }]);
  assert.equal(promptPart("player", "team", { name: "Ilsa" }), "Ilsa stays with the party.");
  assert.throws(() => promptPart("player", "team"), /no value for \{\{name\}\}/);
  assert.throws(() => promptPart("player", "rules"), /no part "# rules"/);
  setPrompts(undefined);
});

test("a Langfuse label's text reaches the prompts, and its model line is added only when it has one", async () => {
  const files = { dm: readPromptFile("dm").text, player: readPromptFile("player").text };
  const plain = dmPrompt(PACK, "bren", ["ilsa", "torva"]);
  const player = playerPrompt("ilsa", "# Ilsa\n\nA card.", "fighter");

  const line = "Tell what the engine settled as a plain fact.";
  const { fetcher, urls } = langfuse({ dm: files.dm.replace(/# model\n*$/, `# model\n\n${line}\n`), player: files.player.replace(/# model\n*$/, `# model\n\n{{name}}: ${line}\n`) });
  const loaded = await usePrompts({ kind: "langfuse", label: "staging" }, KEYS, fetcher);
  assert.deepEqual(urls.sort(), ["https://lf.test/api/public/v2/prompts/dm?label=staging", "https://lf.test/api/public/v2/prompts/player?label=staging"]);
  assert.equal(promptsLine(loaded), "prompts: dm v7 @staging, player v7 @staging");
  const tuned = dmPrompt(PACK, "bren", ["ilsa", "torva"]);
  assert.ok(tuned.includes(`\n${line}\n`) && !plain.includes(line), "the dm's model line is in the prompt");
  assert.equal(tuned.replace(`${line}\n\n`, ""), plain, "and nothing else changed");
  assert.ok(playerPrompt("ilsa", "# Ilsa\n\nA card.", "fighter").includes(`Ilsa: ${line}`) && !player.includes(line), "the player's, with its name filled");
  assert.deepEqual(promptLink("dm"), { name: "dm", version: 7, isFallback: false }, "generations link the label's version");
  assert.equal(promptLink("suggest"), undefined, "a role with no prompt links nothing");

  await usePrompts({ kind: "files" }, undefined);
  assert.equal(dmPrompt(PACK, "bren", ["ilsa", "torva"]), plain, "back on the files, the prompt is the files' again");
  assert.equal(promptLink("dm")?.version, readPromptFile("dm").version, "a file links the version its front matter records");
});

test("a bench never falls back to the files when Langfuse can't give the label", async () => {
  const refused = (async () => new Response("not found", { status: 404 })) as typeof fetch;
  await assert.rejects(usePrompts({ kind: "langfuse", label: "nope" }, KEYS, refused), /Langfuse prompt dm@nope: HTTP 404/);
  await assert.rejects(usePrompts({ kind: "langfuse", label: "staging" }, undefined), /needs the LANGFUSE_\* keys/);
});
