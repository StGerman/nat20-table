// `npm run prompts:pull` and `npm run prompts:push` (AGT-152): the prompt files in `game/prompts/`
// and their Langfuse text prompts of the same name. Push saves each file that differs from what the
// label holds as a new version with that label (default `staging`; `--label staging,production`
// gives a new version both), for a bench to try with
// `PROMPTS=langfuse:<label>`. Pull writes the label's versions (default `production`) back to the
// files, with the version in the front matter (push writes its new version there too), so the tuned text lands in the repo by a PR and a run
// reads only files. Stas's Mac only: it needs the LANGFUSE_* keys.
import { writeFileSync } from "node:fs";
import path from "node:path";
import { parseArgs } from "node:util";
import { fetchPrompt, PromptFetchError, PROMPT_NAMES, PROMPTS_DIR, promptFile, pushPrompt, readPromptFile } from "../agents/prompts.ts";
import { langfuseEnv } from "../tracing.ts";

const { positionals, values } = parseArgs({ allowPositionals: true, options: { label: { type: "string" } } });
const command = positionals[0];
if (command !== "pull" && command !== "push") {
  console.error("usage: npm run prompts:pull [-- --label production] | npm run prompts:push [-- --label staging]");
  process.exit(2);
}
const keys = langfuseEnv();
if (!keys) {
  console.error("prompts: the LANGFUSE_* keys are not set (shell or .env)");
  process.exit(2);
}
const labels = (values.label ?? (command === "pull" ? "production" : "staging")).split(",");
const label = labels[0]!;

for (const name of PROMPT_NAMES) {
  const file = readPromptFile(name);
  if (command === "pull") {
    const pulled = await fetchPrompt(name, label, keys);
    writeFileSync(path.join(PROMPTS_DIR, `${name}.md`), promptFile(pulled));
    console.log(`${name}: v${pulled.version} @${label}${pulled.text === file.text ? ", text unchanged" : ""}`);
    continue;
  }
  // Push when any label holds other text; a label no version has yet (404) counts as other text.
  const held = await Promise.all(
    labels.map((l) => fetchPrompt(name, l, keys).catch((error: unknown) => {
      if (error instanceof PromptFetchError && error.status === 404) return undefined;
      throw error;
    })),
  );
  if (held.every((h) => h?.text === file.text)) {
    console.log(`${name}: unchanged, v${held[0]!.version} @${labels.join(", @")}`);
    continue;
  }
  const version = await pushPrompt(name, file.text, labels, keys);
  // The file records the version it now is, so a run from the files links it.
  writeFileSync(path.join(PROMPTS_DIR, `${name}.md`), promptFile({ name, text: file.text, version, label }));
  console.log(`${name}: v${version} @${labels.join(", @")}`);
}
