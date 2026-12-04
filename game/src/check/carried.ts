// The carried card (AGT-104, design `docs/design/m13-system-design.md` §8): the first arrival card
// that read what an earlier contract wrote, its narration lines, and the question Dina is asked on
// them. Pure functions of the run folder.
import type { Event, Handle } from "@nat20-table/engine-client";
import type { TranscriptRecord } from "../table/types.ts";
import { deedKinds, worldSources } from "../play/deeds.ts";
import type { DigestRecord } from "./digest.ts";
import { CARRIED_QUESTION, type JudgeAnswer } from "./judge.ts";

/** The judge's answer to the carried question, beside `narration-check.jsonl` (AGT-104). */
export const JUDGE_QUESTION = "judge-question.json";

/** What `judge-question.json` holds: the question, the card it was asked about, and the answer. */
export interface CarriedAnswer extends JudgeAnswer {
  question: string;
  card: string;
  /** The narration lines it was asked about, by number. */
  lines: number[];
}

/** A deed a card read, with its record. */
interface DeedRead {
  deed: string;
  by: Handle[];
  day: number;
  contract: number;
}

/** The arrival card that read an outcome an earlier contract wrote, and what became of it. */
interface CarriedCard {
  card: string;
  /** The `card_shown` seq. */
  seq: number;
  /** The outcomes of an earlier contract it read (§4.2 rule 9). */
  reads: DeedRead[];
  /** The card's own text, as `card_drawn` gave it. */
  text: string;
  /** Its decision; absent while it waited at the run's end. */
  decided?: { seq: number; choice: string; how: string };
  /** The deeds its choice wrote. */
  wrote: string[];
}

/** The outcomes a scene writes (a check or a fight), not a card: what a pack played at a site leaves for a campaign. */
export function sceneOutcomesOf(pack: string): Set<string> {
  const sources = worldSources(pack);
  const outcomes = deedKinds(sources).outcomes;
  return new Set(sources.filter((s) => /^(check|fight) /.test(s.source)).flatMap((s) => s.outcomes.flatMap((o) => [...o])).filter((d) => outcomes.has(d)));
}

/**
 * The first arrival card that read one of `outcomes` (a scene's outcomes, as `sceneOutcomesOf`
 * gives them) that this run did not write, so an earlier contract wrote it, with its decision and
 * the deeds its choice wrote.
 */
export function carriedCard(log: Event[], outcomes: Set<string>): CarriedCard | undefined {
  const written = new Set(log.flatMap((e) => (e.kind === "deed_remembered" ? [e.deed] : [])));
  let found: CarriedCard | undefined;
  for (const e of log) {
    if (!found) {
      if (e.kind !== "card_shown" || e.when !== "arrival") continue;
      const reads = (e.reads ?? []).filter((d) => outcomes.has(d.deed) && !written.has(d.deed));
      if (reads.length > 0) found = { card: e.card, seq: e.seq, reads, text: "", wrote: [] };
      continue;
    }
    if (e.kind === "card_drawn" && !found.text) found.text = e.card_text;
    else if (e.kind === "card_resolved" && !found.decided) found.decided = { seq: e.seq, choice: e.choice, how: e.decided };
    else if (e.kind === "deed_remembered" && found.decided) found.wrote.push(e.deed);
    // The choice's deeds come with its decision: the next card, leg or night is past them.
    else if (found.decided && (e.kind === "card_shown" || e.kind === "traveled" || e.kind === "night")) break;
  }
  return found;
}

/** The wakes whose narration frames a card. */
const FRAMING_WAKES = new Set(["pick", "card"]);

/**
 * The narration lines about a card: from the DM's framing of it (its pick or card wake) to the first
 * line said after its decision. A card drawn in the request that settled the card before it is
 * shown before the DM narrates that settling, so the first line after it may be about the other
 * card: the framing narration, found in the transcript, marks where this card's lines start.
 */
export function cardLines(digests: DigestRecord[], card: CarriedCard, transcript: TranscriptRecord[] = []): DigestRecord[] {
  const framing = transcript.find((r) => r.speaker === "dm" && r.kind === "narration" && r.wake !== undefined && FRAMING_WAKES.has(r.wake) && r.log_head >= card.seq);
  const framed = framing ? digests.findIndex((d) => d.log_head >= card.seq && d.text === framing.text) : -1;
  const from = framed >= 0 ? framed : digests.findIndex((d) => d.log_head >= card.seq);
  if (from < 0) return [];
  const end = card.decided ? digests.findIndex((d, i) => i >= from && d.log_head >= card.decided!.seq) : -1;
  return digests.slice(from, end < 0 ? digests.length : end + 1);
}

/** The question the judge is asked about the carried card's lines. */
export function questionText(card: CarriedCard, lines: DigestRecord[]): string {
  return [
    `Question: ${CARRIED_QUESTION}`,
    "",
    "What the party did earlier, by the engine's record:",
    ...card.reads.map((d) => `- ${d.deed}: by ${d.by.length > 0 ? d.by.join(", ") : "nobody named"}, day ${d.day}, contract ${d.contract}`),
    "",
    `The card (${card.card}), its own text: ${card.text || "(not logged)"}`,
    "",
    "The DM's lines:",
    ...lines.map((d) => `${d.line}. ${d.text}`),
  ].join("\n");
}
