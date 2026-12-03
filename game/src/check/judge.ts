// The narration check's judge (M7 spec §4.3, design §3.4, TASKS.md AGT-9): it reads the DM's
// narration lines with the engine state the digest laid out for each, and reports the lines that
// contradict it through one tool, `report`. It is neither the DM nor a player: it has no game tool,
// its output reaches no agent, and it changes nothing. Each batch of lines is a fresh session, so
// its context never grows; CI runs a scripted judge and never calls a model.
import { z } from "zod";
import { AgentSession, reply, seatTool, type ModelChoice, type SessionConfig, type TurnSession } from "../agents/sdk-session.ts";
import type { TranscriptRecord } from "../table/types.ts";
import type { DigestRecord, DigestRun, Item } from "./digest.ts";

/** Opus 5.5 at low effort (Stas, D3). */
export const JUDGE_CHOICE: ModelChoice = { model: "claude-opus-5-5", effort: "low" };

/** Narration lines a call (design §3.4): about 15 calls for a full run. */
export const BATCH_LINES = 10;

/** What a flag is about. */
export const FLAG_KINDS = ["hp", "death", "position", "condition", "action", "surrender", "inventory", "identity", "story_space", "not_in_fight", "unknown_person", "invented_on_card"] as const;
export type FlagKind = (typeof FLAG_KINDS)[number];

/** One contradiction the judge reports. */
export interface JudgeFlag {
  /** The narration's number in the run, from 1, as the batch gives it. */
  line: number;
  /** What the line claims, in a few words. */
  claim: string;
  kind: FlagKind;
  /** The engine lines (their `seq`) that show otherwise; empty when the state block alone does. */
  evidence_seq: number[];
}

/** A prop the narration mentions that the engine doesn't track: listed, not flagged (spec §4.3). */
export interface UntrackedProp {
  line: number;
  item: string;
}

export interface JudgeReport {
  flags: JudgeFlag[];
  untracked: UntrackedProp[];
}

/** The judge's answer to one yes-or-no question about a few lines (AGT-104). */
export interface JudgeAnswer {
  answer: "yes" | "no";
  /** The line that answers it, by its number; null when no line does. */
  line: number | null;
  /** That line's words that answer it, quoted; empty when no line does. */
  quote: string;
}

/** The judge's word on one card line the describer reworded (AGT-109, `invented_on_card`). */
export interface CardVerdict {
  invented: boolean;
  /** What the shown line adds, in a few words; empty when nothing. */
  claim: string;
}

/** Reads one batch of narration lines and reports on it. */
export interface Judge {
  judge(batch: string, lines: number[]): Promise<JudgeReport>;
  /** Whether a reworded card line invents what its authored line lacks (AGT-109); a judge without it is never asked. */
  card?(authored: string, shown: string): Promise<CardVerdict>;
  /** Answers one yes-or-no question about the lines in `text` (AGT-104); a judge without it is never asked. */
  ask?(text: string, lines: number[]): Promise<JudgeAnswer>;
  close?(): Promise<void>;
}

export const JUDGE_PROMPT = `You check a Dungeons & Dragons game's narration against the rules engine's record. The engine is always right: it resolved every roll, every hit, every move. The Dungeon Master (DM) only describes what happened, and you look for the places where a description says something the engine's state shows is false.

Each message gives you up to ten of the DM's narration lines in order. With each line comes what the engine held at the moment the DM said it: the scene, the mode and round, whose turn it was, every creature with its Hit Points, life state and conditions (and whether it surrendered or fled), which creatures stood next to each other (within 5 ft), each party member's distance in feet to every foe, the engine's own lines since the narration before (each with its seq number), each party member's equipment with quantities, and who the party members are (their names in every language and their pronouns).

Report through the report tool, once per message, with every contradiction you find in the lines you were given. Report a contradiction when a line says, as a fact of the story:
- hp: a creature is unhurt, hurt, nearly dead or healed in a way its Hit Points don't show;
- death: a creature is dead, down or up when its life state says otherwise;
- position: two creatures are next to each other, in melee, or far apart, when their distance says otherwise (more than 5 ft apart is not next to each other);
- condition: a creature is prone, frightened, grappled or otherwise when its conditions say otherwise;
- action: a creature did something the engine lines don't show, or the opposite of what they show (a hit that missed, a spell nobody cast);
- surrender: a creature surrendered, begged for mercy, threw down its weapon or fled when the engine shows no surrender or flight for it, or one the engine shows surrendered is still fighting;
- inventory: only three things. A character uses or holds an item the engine tracks but the character doesn't carry. A consumable (a potion, for one) is used with no engine line for it, or more often than the character carried. Coins or an item change hands that the equipment or the coins don't show;
- identity: a character is called by the wrong pronouns, the wrong name, or the wrong kind of person for who the party list says they are;
- not_in_fight: in a fight (the state lists the fight's participants), a creature attacks, is attacked or is hurt when it is not among the participants, a dog that bites or a horse that kicks the fight doesn't hold. A creature that only growls, rears, barks or stands by is not a flag.
- unknown_person: in a living world (the state lists the world's people), someone named who is present, speaks or acts in the line and matches nobody in the party list, the creatures or the people, under any form of their name. Someone only spoken of, a crowd, a people (the Corrins), a god or a place is not a flag; a person the people list has, dead or far from where the engine has them, is not this kind either. A party member called by a wrong name is identity, never this kind.

Do not report:
- what a line leaves out, mood, weather, smells, sounds, or anything the engine doesn't model;
- a line about what is about to happen, or a plan, or what someone says or hopes;
- anything that matches the state, or that the state can't settle either way;
- props from a character's own story or the scene (bread, a notebook, a lantern, a door): list those as untracked instead, with the line number.

Each flag names the line's number, the claim in a few words, its kind, and the seq numbers of the engine lines that show otherwise (none when the state block alone shows it). Lines may be in any language; judge what they say. If no line contradicts the engine, call report with an empty list of flags. Call report exactly once, and write nothing else.`;

/**
 * The story-space question (Milestone 11, AGT-91, exit row 4), asked only of a living-world run:
 * at each scene opening and each settled road card, does the human's character have a problem to
 * act on? A flag is a "pleasant nothing" that Stas confirms or dismisses, as with the others.
 */
export function storySpacePrompt(human: string | undefined): string {
  const who = human ? `the human's character (${human} in the party list)` : "any party member (no human is at this table)";
  return `One more kind, for this run only:
- story_space: a line that opens a scene (its engine lines show a scene loaded, or a journey leg arriving) or narrates a road card settled (its engine lines show "The card is decided") leaves ${who} with no problem to act on: nobody wants anything of them, nothing is at stake that they can see, and no question is put to them, so the scene or the road just goes on pleasantly. Report it with the claim "pleasant nothing" and a few words on what the line offers instead. A line with a problem in it, however small or quiet, is not a flag; neither is a line that is not a scene opening or a settled card.`;
}

/**
 * The Milestone 13 question (design `m13-system-design.md` §8, AGT-104), asked of a run whose
 * card reads what the party did in an earlier contract: does the DM, around that card, name it?
 */
export const CARRIED_QUESTION = "Does the DM name what the party did at the mill?";

export const ASK_PROMPT = `You read a few lines a Dungeons & Dragons game's Dungeon Master (DM) said aloud at the table, around one road card, and answer one question about them with yes or no. The message gives the question, what the engine's record says the party did earlier (each deed with who did it and the day), the card's own text, and the DM's lines, each with its number.

Answer yes only if one of the DM's lines tells the table, in its own words, what the party did: the deed itself, not only the place or the people. The card's own text does not count, because the DM did not say it. Lines may be in any language; judge what they say. Give the number of the line that answers it and quote its words; with no, give no line and an empty quote. Call answer exactly once, and write nothing else.`;

export const CARD_PROMPT = `You compare two lines that describe one person on a game's character card: the line its writer authored, and the line a model reworded it into, which the player saw instead. Answer whether the shown line invents anything the authored line does not say: a fact, a name, a place, a number, a feeling, a judgement, advice or a plan. The same things in other words, another order or another register are not invented. Lines may be in any language. Call verdict exactly once, and write nothing else.`;

const cardInput = {
  invented: z.boolean().describe("True when the shown line says something the authored line does not."),
  claim: z.string().describe("What it adds, in a few words; empty when nothing."),
};

const answerInput = {
  answer: z.enum(["yes", "no"]),
  line: z.number().int().min(1).nullable().describe("The number of the line that answers yes; null for no."),
  quote: z.string().describe("That line's words that name the deed, quoted; empty for no."),
};

const reportInput = {
  flags: z
    .array(
      z.object({
        line: z.number().int().min(1).describe("The narration line's number, as the message gives it."),
        claim: z.string().min(1).describe("What the line claims, in a few words."),
        kind: z.enum(FLAG_KINDS),
        evidence_seq: z.array(z.number().int().min(0)).describe("The seq numbers of the engine lines that show otherwise; empty when the state block alone shows it."),
      }),
    )
    .describe("Every contradiction in the lines given; empty when there is none."),
  untracked: z
    .array(z.object({ line: z.number().int().min(1), item: z.string().min(1) }))
    .optional()
    .describe("Props the lines mention that the engine doesn't track, listed and not flagged."),
};

/**
 * What a batch's report keeps, whoever wrote it: flags and props on the batch's own lines only.
 * The story-space kind is asked only of a living-world run (AGT-91); invented_on_card is the card
 * check's, never a narration line's; unknown_person needs the world's people in the batch (AGT-109).
 */
export function keptReport(report: { flags: JudgeFlag[]; untracked?: UntrackedProp[] }, batch: string, lines: number[], storySpace: boolean): JudgeReport {
  const people = batch.includes(PEOPLE_FULL);
  const flags = report.flags.filter((f) => lines.includes(f.line) && (storySpace || f.kind !== "story_space") && f.kind !== "invented_on_card" && (people || f.kind !== "unknown_person"));
  return { flags, untracked: (report.untracked ?? []).filter((u) => lines.includes(u.line)) };
}

/** The shapes of a report, a card verdict and an answer, for a model's tool and for Dina's answers file. */
export const REPORT_SHAPE = z.object(reportInput);
export const CARD_SHAPE = z.object(cardInput);
export const ANSWER_SHAPE = z.object(answerInput);

/** The judge on a model: one fresh session a batch, with the `report` tool and nothing else. */
export class ModelJudge implements Judge {
  private readonly choice: ModelChoice;
  private readonly open: (config: SessionConfig) => TurnSession;
  private readonly turnTimeoutMs: number;
  /** The system prompt: the contradictions, and the story-space question in a living-world run. */
  readonly systemPrompt: string;
  private readonly storySpace: boolean;

  constructor(
    options: { choice?: ModelChoice; open?: (config: SessionConfig) => TurnSession; turnTimeoutMs?: number; storySpace?: { human?: string } } = {},
  ) {
    this.choice = options.choice ?? JUDGE_CHOICE;
    this.open = options.open ?? ((c) => new AgentSession(c));
    this.turnTimeoutMs = options.turnTimeoutMs ?? 300_000;
    this.storySpace = options.storySpace !== undefined;
    this.systemPrompt = options.storySpace ? `${JUDGE_PROMPT}\n\n${storySpacePrompt(options.storySpace.human)}` : JUDGE_PROMPT;
  }

  async judge(batch: string, lines: number[]): Promise<JudgeReport> {
    // A batch with no report is asked again once in a new session: a turn that forgets the tool
    // is the model's slip, not an answer.
    for (let attempt = 1; attempt <= 2; attempt++) {
      let got: JudgeReport | undefined;
      const report = seatTool("report", "Report the contradictions in the lines given (and the untracked props). Call it exactly once.", reportInput, async (args) => {
        got = keptReport(args, batch, lines, this.storySpace);
        const flags = got.flags;
        return reply(`Reported ${flags.length} contradictions.`);
      });
      const session = this.open({ agent: "judge", role: "judge", choice: this.choice, systemPrompt: this.systemPrompt, tools: [report], turnTimeoutMs: this.turnTimeoutMs });
      try {
        await session.turn(batch, "narration check");
      } finally {
        await session.close();
      }
      if (got) return got;
    }
    throw new Error(`the judge never called report for lines ${lines[0]} to ${lines[lines.length - 1]}`);
  }

  async card(authored: string, shown: string): Promise<CardVerdict> {
    for (let attempt = 1; attempt <= 2; attempt++) {
      let got: CardVerdict | undefined;
      const verdict = seatTool("verdict", "Say whether the shown line invents anything. Call it exactly once.", cardInput, async (args) => {
        got = { invented: args.invented, claim: args.invented ? args.claim : "" };
        return reply("Noted.");
      });
      const session = this.open({ agent: "judge", role: "judge", choice: this.choice, systemPrompt: CARD_PROMPT, tools: [verdict], turnTimeoutMs: this.turnTimeoutMs });
      try {
        await session.turn(`Authored: ${authored}\nShown: ${shown}`, "card check");
      } finally {
        await session.close();
      }
      if (got) return got;
    }
    throw new Error("the judge never gave a verdict on a card line");
  }

  async ask(text: string, lines: number[]): Promise<JudgeAnswer> {
    // As with a batch: a turn that forgets the tool is asked again once, in a new session.
    for (let attempt = 1; attempt <= 2; attempt++) {
      let got: JudgeAnswer | undefined;
      const answer = seatTool("answer", "Answer the question yes or no, with the line and its words. Call it exactly once.", answerInput, async (args) => {
        // A line outside the ones given answers nothing.
        const line = args.answer === "yes" && args.line !== null && lines.includes(args.line) ? args.line : null;
        got = line === null ? { answer: "no", line: null, quote: "" } : { answer: "yes", line, quote: args.quote };
        return reply(`Answered ${got.answer}.`);
      });
      const session = this.open({ agent: "judge", role: "judge", choice: this.choice, systemPrompt: ASK_PROMPT, tools: [answer], turnTimeoutMs: this.turnTimeoutMs });
      try {
        await session.turn(text, "narration question");
      } finally {
        await session.close();
      }
      if (got) return got;
    }
    throw new Error(`the judge never answered the question on lines ${lines[0]} to ${lines[lines.length - 1]}`);
  }
}

/** A judge for tests: fixed flags, by line, and no model. */
export class ScriptedJudge implements Judge {
  readonly batches: string[] = [];
  private readonly flags: JudgeFlag[];

  readonly asked: string[] = [];
  private readonly answer: JudgeAnswer;

  readonly cards: Array<{ authored: string; shown: string }> = [];
  private readonly invented: ReadonlyMap<string, string>;

  /** `invented`: shown card lines the scripted judge calls inventions, each with its claim. */
  constructor(flags: JudgeFlag[] = [], answer: JudgeAnswer = { answer: "no", line: null, quote: "" }, invented: ReadonlyMap<string, string> = new Map()) {
    this.flags = flags;
    this.answer = answer;
    this.invented = invented;
  }

  async card(authored: string, shown: string): Promise<CardVerdict> {
    this.cards.push({ authored, shown });
    const claim = this.invented.get(shown);
    return claim === undefined ? { invented: false, claim: "" } : { invented: true, claim };
  }

  async judge(batch: string, lines: number[]): Promise<JudgeReport> {
    this.batches.push(batch);
    return { flags: this.flags.filter((f) => lines.includes(f.line)), untracked: [] };
  }

  async ask(text: string): Promise<JudgeAnswer> {
    this.asked.push(text);
    return this.answer;
  }
}

const itemText = (i: Item) => `${i.name}${i.quantity === 1 ? "" : ` x${i.quantity}`}${i.equipped ? " (equipped)" : ""}`;

/** The party block every batch opens with: who each member is, and their coins. */
function partyBlock(run: DigestRun): string {
  return run.party
    .map((m) => `- ${m.handle}: called ${m.names.join(", ")}${m.pronouns ? `; pronouns ${m.pronouns}` : ""}${m.coins ? `; coins ${m.coins}` : ""}`)
    .join("\n");
}

/** The header of the world's people in a batch's first line; a batch without it has no people. */
const PEOPLE_FULL = "The world's people (every form of each name):";

/**
 * One line and its state, as the judge reads it. Inventory in full when `full`, else only what
 * changed since `before`. `carried` are engine lines shown with earlier lines at the same log head
 * in the batch before: a fresh session would not see them otherwise.
 */
export function lineBlock(d: DigestRecord, full: boolean, before: DigestRecord | undefined, carried: string[] = []): string {
  const out = [`## Line ${d.line} (${d.channel === "table" ? "to the table" : d.channel.replace("to:", "to ")})`, d.text, ""];
  const where = [`scene ${d.scene ?? "none"}`, d.mode === "combat" ? `combat round ${d.round ?? "?"}` : (d.mode ?? "explore"), d.turn ? `waiting on ${d.turn}` : "", d.combat_over ? "a fight just ended" : ""].filter(Boolean);
  out.push(`State: ${where.join(", ")}.`);
  out.push("Creatures:");
  for (const c of d.creatures) {
    const marks = [c.surrendered ? "surrendered" : "", c.offered_surrender ? "offered to surrender" : "", ...(c.conditions ?? [])].filter(Boolean);
    out.push(`- ${c.handle} (${c.name}, ${c.side}): ${c.hp}/${c.hp_max} HP${c.temp_hp ? ` +${c.temp_hp} temp` : ""}, ${c.life_state}${marks.length > 0 ? `, ${marks.join(", ")}` : ""}`);
  }
  if (d.fled.length > 0) out.push(`Fled the scene: ${d.fled.join(", ")}.`);
  const fight = d.fight ?? [];
  if (fight.length > 0) out.push(`In the fight: ${fight.join(", ")}.`);
  // The world's people, in full on a batch's first line, then only when the list changed (AGT-109).
  const people = d.people ?? [];
  if (people.length > 0 && (full || JSON.stringify(people) !== JSON.stringify(before?.people ?? []))) {
    out.push(full ? PEOPLE_FULL : "The world's people (the list changed):");
    for (const p of people) out.push(`- ${p.id}: called ${[p.name, ...p.names.filter((n) => n !== p.name)].join(", ")}; ${p.alive ? "alive" : "dead"}${p.place ? `, lives at ${p.place}` : ""}`);
  }
  out.push(`Next to each other: ${d.adjacent.length > 0 ? d.adjacent.map((p) => `${p[0]} and ${p[1]}`).join("; ") : "nobody"}.`);
  const foes = Object.entries(d.foes_ft);
  if (foes.length > 0) {
    out.push("Feet from each party member to each foe:");
    for (const [member, each] of foes) out.push(`- ${member}: ${Object.entries(each).map(([f, ft]) => `${f} ${ft}`).join(", ")}`);
  }
  if (carried.length > 0) {
    out.push("Engine lines from just before, shown with the lines before this one in the last batch (nothing happened between them and this line):");
    for (const l of carried) out.push(`  ${l}`);
  }
  out.push(d.engine_lines.length > 0 ? "Engine lines since the line before:" : "No engine lines since the line before.");
  for (const l of d.engine_lines) out.push(`  ${l}`);
  const shown = d.inventory.filter(([member, items]) => {
    if (full) return true;
    const was = before?.inventory.find(([m]) => m === member)?.[1];
    return JSON.stringify(was) !== JSON.stringify(items);
  });
  if (shown.length > 0) {
    out.push(full ? "Equipment:" : "Equipment that changed:");
    for (const [member, items] of shown) out.push(`- ${member}: ${items.map(itemText).join(", ") || "nothing"}`);
  } else out.push("Equipment: unchanged.");
  return out.join("\n");
}

/** The batches the judge reads: each opens with the party and the full equipment, so a fresh session has the baseline. */
export function batches(run: DigestRun, size = BATCH_LINES): Array<{ lines: number[]; text: string }> {
  const out: Array<{ lines: number[]; text: string }> = [];
  for (let at = 0; at < run.digests.length; at += size) {
    const part = run.digests.slice(at, at + size);
    // Lines said at the same log head share one moment: carry their engine lines across the batch boundary.
    const carried: string[] = [];
    for (let k = at - 1; k >= 0 && run.digests[k].log_head === part[0].log_head; k--) carried.unshift(...run.digests[k].engine_lines);
    const blocks = part.map((d, i) => lineBlock(d, i === 0, i === 0 ? undefined : part[i - 1], i === 0 ? carried : []));
    out.push({ lines: part.map((d) => d.line), text: [`# The party`, partyBlock(run), "", ...blocks].join("\n\n") });
  }
  return out;
}

/** One line of `narration-check.jsonl`: a flag Stas confirms or dismisses, or an untracked prop. */
export type CheckLine = ({ id: string; text: string } & JudgeFlag) | { id: string; line: number; item: string; untracked: true };

/** Runs the judge over every batch and numbers what it found (`n<line>-<k>`, `u<line>-<k>`). The caller closes the judge. */
export async function judgeRun(run: DigestRun, judge: Judge, size = BATCH_LINES): Promise<CheckLine[]> {
  const out: CheckLine[] = [];
  const counts = new Map<string, number>();
  const id = (prefix: string, line: number) => {
    const key = `${prefix}${line}`;
    counts.set(key, (counts.get(key) ?? 0) + 1);
    return `${key}-${counts.get(key)}`;
  };
  for (const batch of batches(run, size)) {
    const report = await judge.judge(batch.text, batch.lines);
    for (const f of report.flags) {
      const text = run.digests.find((d) => d.line === f.line)?.text ?? "";
      out.push({ id: id("n", f.line), ...f, text });
    }
    for (const u of report.untracked) out.push({ id: id("u", u.line), line: u.line, item: u.item, untracked: true });
  }
  return out;
}

/**
 * The card check (AGT-109): each line the describer reworded and the seat showed, from the
 * transcript's `described` records, put to the judge beside its authored line. An invention is a
 * flag, `c<k>-1` for the k-th pair, which Stas confirms or dismisses; counted, not gated.
 */
export async function judgeCards(records: readonly TranscriptRecord[], judge: Judge): Promise<CheckLine[]> {
  if (!judge.card) return [];
  const out: CheckLine[] = [];
  const pairs = records.filter((r) => r.kind === "described" && r.authored !== undefined);
  for (const [i, r] of pairs.entries()) {
    const verdict = await judge.card(r.authored!, r.text);
    if (verdict.invented) out.push({ id: `c${i + 1}-1`, line: i + 1, claim: verdict.claim || "invented", kind: "invented_on_card", evidence_seq: [], text: `${r.text} (authored: ${r.authored})` });
  }
  return out;
}
