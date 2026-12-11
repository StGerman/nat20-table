// DEPRECATED(CON-56): port to crate nat20-devkit (bin `nat20-dev`), not to the table (Stas's card 2026-12-11).
// Dina's narration check (decision 0110, design `judge-agent-design.md` §5): the run's questions
// written out for her (`narration-batches.md`), and her answers (`judge-answers.json`) read back
// through the `Judge` interface, so `narrationCheck` numbers, keeps and reports them as it always
// has. No model is called here: Dina is a Claude Code agent (`/dina check <run>`) outside the table.
import { existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";
import { readDigest } from "./digest.ts";
import {
  ANSWER_SHAPE,
  ASK_PROMPT,
  batches,
  CARD_PROMPT,
  CARD_SHAPE,
  JUDGE_PROMPT,
  judgeCards,
  keptReport,
  REPORT_SHAPE,
  storySpacePrompt,
  type CardVerdict,
  type Judge,
  type JudgeAnswer,
  type JudgeReport,
} from "./judge.ts";
import { carriedQuestion, ensureDigest, storySpaceOf } from "./narration.ts";
import { readLines } from "../play/record.ts";
import type { TranscriptRecord } from "../table/types.ts";

/** The questions, in the run folder. */
export const JUDGE_BATCHES = "narration-batches.md";
/** Dina's answers, in the run folder. */
export const JUDGE_ANSWERS = "judge-answers.json";

/** `judge-answers.json`: one report a batch (`b1`, `b2`, …), one verdict a card pair (`c1`, …), and the question's answer. */
interface JudgeAnswers {
  batches: Record<string, unknown>;
  cards?: Record<string, unknown>;
  question?: unknown;
}

/**
 * Writes `narration-batches.md` for the run in `dir`: the rules, then every batch, card pair and the
 * carried question, each under the key its answer takes. Writes the digest first if it is missing.
 */
export async function writeRequests(pack: string, dir: string): Promise<{ ok: boolean; line: string }> {
  // Answers to an earlier set of questions never meet the new ones: they go with their questions.
  rmSync(path.join(dir, JUDGE_ANSWERS), { force: true });
  const digest = ensureDigest(pack, dir);
  if (!digest.ok) return { ok: false, line: digest.line! };
  const run = readDigest(dir);
  const space = storySpaceOf(dir);
  const out = [
    `# Narration check: ${path.basename(path.resolve(dir))}`,
    "",
    `Write your answers to \`${JUDGE_ANSWERS}\` in this folder, one entry per key below:`,
    "",
    "```json",
    '{ "batches": { "b1": { "flags": [{ "line": 4, "claim": "…", "kind": "position", "evidence_seq": [212] }], "untracked": [{ "line": 5, "item": "lantern" }] } },',
    '  "cards": { "c1": { "invented": false, "claim": "" } },',
    '  "question": { "answer": "yes", "line": 7, "quote": "…" } }',
    "```",
    "",
    'Every batch gets an entry, an empty `"flags": []` when nothing contradicts the engine. Where a rule says to call a tool, write that entry instead.',
    "",
    "## Rules for the batches",
    "",
    space ? `${JUDGE_PROMPT}\n\n${storySpacePrompt(space.human)}` : JUDGE_PROMPT,
  ];
  batches(run).forEach((b, i) => out.push("", `## b${i + 1} (lines ${b.lines[0]} to ${b.lines.at(-1)})`, "", b.text));
  const pairs = await cardPairs(dir);
  if (pairs.length > 0) {
    out.push("", "## Rules for the cards", "", CARD_PROMPT);
    pairs.forEach((p, i) => out.push("", `## c${i + 1}`, "", `Authored: ${p.authored}\nShown: ${p.shown}`));
  }
  const q = carriedQuestion(pack, dir, run);
  if (q) out.push("", "## Rules for the question", "", ASK_PROMPT, "", "## question", "", q.text);
  writeFileSync(path.join(dir, JUDGE_BATCHES), out.join("\n") + "\n");
  return { ok: true, line: `Wrote ${JUDGE_BATCHES}: ${batches(run).length} batches, ${pairs.length} card pairs${q ? ", the carried question" : ""}.` };
}

/** The card lines the describer reworded, in the order `judgeCards` asks them. */
async function cardPairs(dir: string): Promise<Array<{ authored: string; shown: string }>> {
  const file = path.join(dir, "transcript.jsonl");
  if (!existsSync(file)) return [];
  const pairs: Array<{ authored: string; shown: string }> = [];
  // `judgeCards` is the one place that picks the pairs; a judge that only records them reuses it.
  await judgeCards(readLines<TranscriptRecord>(file), {
    judge: async () => ({ flags: [], untracked: [] }),
    card: async (authored, shown) => {
      pairs.push({ authored, shown });
      return { invented: false, claim: "" };
    },
  });
  return pairs;
}

/** The judge whose answers Dina wrote: each call takes the next key, and a missing or malformed one stops the check. */
export class FileJudge implements Judge {
  private readonly answers: JudgeAnswers;
  private readonly storySpace: boolean;
  /** Why the file couldn't be read: the first call stops the check with it, so the old check is set aside as for any judge that fails. */
  private readonly unread: string | undefined;
  private batch = 0;
  private cardAt = 0;

  constructor(answers: JudgeAnswers, storySpace: boolean, unread?: string) {
    this.answers = answers;
    this.storySpace = storySpace;
    this.unread = unread;
  }

  /** Dina's answers for the run in `dir`; a missing or unreadable file fails the check's first call, never here. */
  static of(dir: string): FileJudge {
    const file = path.join(dir, JUDGE_ANSWERS);
    const space = storySpaceOf(dir) !== undefined;
    if (!existsSync(file)) return new FileJudge({ batches: {} }, space, `no ${JUDGE_ANSWERS} in ${dir}: run /dina check first`);
    try {
      return new FileJudge(JSON.parse(readFileSync(file, "utf8")) as JudgeAnswers, space);
    } catch (error) {
      return new FileJudge({ batches: {} }, space, `${JUDGE_ANSWERS} is not JSON: ${(error as Error).message}`);
    }
  }

  async judge(batch: string, lines: number[]): Promise<JudgeReport> {
    if (this.unread) throw new Error(this.unread);
    const key = `b${++this.batch}`;
    const got = REPORT_SHAPE.safeParse(this.answers.batches?.[key]);
    if (!got.success) throw new Error(`${JUDGE_ANSWERS} has no valid ${key}: ${got.error.issues[0]?.message ?? "missing"}`);
    return keptReport(got.data, batch, lines, this.storySpace);
  }

  async card(): Promise<CardVerdict> {
    if (this.unread) throw new Error(this.unread);
    const key = `c${++this.cardAt}`;
    const got = CARD_SHAPE.safeParse(this.answers.cards?.[key]);
    if (!got.success) throw new Error(`${JUDGE_ANSWERS} has no valid ${key}`);
    return { invented: got.data.invented, claim: got.data.invented ? got.data.claim : "" };
  }

  async ask(_text: string, lines: number[]): Promise<JudgeAnswer> {
    if (this.unread) throw new Error(this.unread);
    const got = ANSWER_SHAPE.safeParse(this.answers.question);
    if (!got.success) throw new Error(`${JUDGE_ANSWERS} has no valid question`);
    // A line outside the ones given answers nothing, as with a model's answer.
    const line = got.data.answer === "yes" && got.data.line !== null && lines.includes(got.data.line) ? got.data.line : null;
    return line === null ? { answer: "no", line: null, quote: "" } : { answer: "yes", line, quote: got.data.quote };
  }
}
