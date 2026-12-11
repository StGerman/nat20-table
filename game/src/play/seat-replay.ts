// DEPRECATED(CON-56): do not port. The table no longer writes the seat's sentences (N22 dropped by Stas, 2026-12-11).
// The seat replay (AGT-103): what a seat would have drawn in an all-AI run, for the Vera read of
// a run with no human. A pure function of the run folder, like the verdict.
import path from "node:path";
import type { Event, Handle } from "@nat20-table/engine-client";
import { SESSION_LOG } from "../engine.ts";
import type { TranscriptRecord } from "../table/types.ts";
import { SeatNames, seatLine, type CardOnSeat } from "../table/seat-lines.ts";
import { SEAT_WORDS, UI_WORDS } from "../table/words.ts";
import { readPack } from "../pack/read.ts";
import { peopleBook, seatCards, type CardRu } from "../pack/campaign.ts";
import { packOfRun, readLines, readRunRecord, type RunRecord } from "./record.ts";
import { seatRuNames } from "./run.ts";

/** What the seat drew, one line a thing, in order (AGT-103, AGT-13): `{at, kind, text}`. */
export const SEAT_JSONL = "seat.jsonl";

const partyOf = (run: RunRecord): Handle[] => [...(run.seats.human ? [run.seats.human] : []), ...run.seats.ai];

/**
 * What a seat would have drawn in an all-AI run, for run 1's Vera read (design §8): the DM's
 * narration, the AI players' table talk and the public events through the seat's own `seatLine`,
 * in the run's language, from the first scene's opening to the first card decided by an own move
 * (or the first card at all) and the narration of its outcome. As on a seat that is not verbose,
 * engine lines a narration covers go nowhere, and each card shows as the loop shows it ("On the
 * road", then "Choices") after the narration that frames it. Nothing new goes into the run record.
 */
export function seatReplay(dir: string): string[] {
  const log = readLines<Event>(path.join(dir, SESSION_LOG));
  const transcript = readLines<TranscriptRecord>(path.join(dir, "transcript.jsonl"));
  const run = readRunRecord(dir);
  const language = run.settings.lang?.value === "ru" ? "ru" : "en";
  const pack = packOfRun(dir);
  const adventure = readPack(pack).adventure;
  const people = peopleBook(pack, adventure.party, adventure.npcs);
  const names = new SeatNames(language, language === "ru" ? seatRuNames(pack, adventure) : new Map(), people);
  const ru = language === "ru" ? seatCards(pack) : new Map<string, CardRu>();
  const words = SEAT_WORDS[language];
  const ui = UI_WORDS[language];
  const party = partyOf(run);
  const own = log.find((e) => e.kind === "card_resolved" && e.choice === "own_move");
  const last = own ?? log.find((e) => e.kind === "card_resolved");
  const end = last?.seq ?? Number.POSITIVE_INFINITY;
  const out: string[] = [];
  const said = (r: TranscriptRecord) => (r.speaker === "dm" ? `${ui.dm}: ${r.text}` : `${names.person(r.speaker)}: ${r.text}`);
  // What the DM narrates and the AI players say aloud, in order.
  const talk = transcript.filter((r) => !r.to && ((r.speaker === "dm" && r.kind === "narration") || (party.includes(r.speaker) && r.kind === "speech")));
  let held: string[] = [];
  let panel: string[] = [];
  let card: CardOnSeat | undefined;
  let shown: string | undefined;
  let next = 0;
  const say = (until: (r: TranscriptRecord) => boolean) => {
    while (next < talk.length && until(talk[next]!)) {
      const r = talk[next++]!;
      // A narration tells the lines held under it; they go nowhere.
      if (r.speaker === "dm") held = [];
      out.push("", said(r), "");
    }
  };
  const show = () => {
    out.push(...held, ...panel);
    held = [];
    panel = [];
  };
  for (const e of log) {
    if (e.seq > end) break;
    say((r) => r.log_head < e.seq);
    if (e.kind === "card_shown") shown = e.card;
    if (e.visibility.scope !== "public") continue;
    if (e.kind === "card_drawn") {
      const its = shown !== undefined ? ru.get(shown) : undefined;
      card = { target: e.target, text: its?.text_ru ?? e.card_text, choices: new Map(e.choices.map((c) => [c.id, its?.choices[c.id] ?? c.text])) };
      const decides = e.target === "caravan" ? words.merchantDecides : words.bladesDecide;
      panel = ["", `${words.onTheRoad}:`, `  ${card.text}`, `  ${decides}`, `${words.choicesTitle}:`, ...[...card.choices.values()].map((text, i) => `  ${i + 1}. ${text}`), `  ${words.ownMoveLine}`, ""];
      continue;
    }
    // The first word on a card comes once its panel is up.
    if (panel.length > 0 && (e.kind === "card_advice" || e.kind === "card_own_move" || e.kind === "card_resolved")) show();
    if (e.kind === "card_own_move" && card) card = { ...card, ownMove: e.words };
    const text = seatLine(e, { names, site: "seat", party, ...(card ? { card } : {}) });
    if (text !== null) held.push(`  ${text}`);
    // The seats' words and the decision show when the card is decided, as the seat releases them when it asks.
    if (e.kind === "card_resolved") show();
  }
  say((r) => r.log_head < end);
  show();
  // The narration that tells how the card turned out, written after its decision.
  say((r) => r.speaker !== "dm");
  if (next < talk.length && last) out.push("", said(talk[next]!));
  return out;
}
