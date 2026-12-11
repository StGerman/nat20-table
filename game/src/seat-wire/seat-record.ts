// DEPRECATED(CON-56): do not port. The table no longer writes the seat's sentences (N22 dropped by Stas, 2026-12-11).
// What the seat drew, as a reader of the screen would read it (AGT-103, AGT-13): the run writes it
// to `seat.jsonl`, and Vera reads /options and /sheet from it. It keeps the order the terminal seat
// drew in (decision 0111 removed that seat): other characters' engine lines wait for the DM's
// narration of them and are left out, the human's own show at once, and the held ones show when an
// options list, a reaction, a question or the end comes first. The same options list again, over
// one still standing, is drawn once (AGT-114). No screen: the page draws from the seat wire.
import type { Handle } from "@nat20-table/engine-client";
import type { Language } from "../agents/language.ts";
import { textOnly } from "../table/seat-data.ts";
import { SeatNames } from "../table/seat-lines.ts";
import type { HumanPrompt, TableEvent } from "../table/types.ts";
import { UI_WORDS, type UiWords } from "../table/words.ts";
import { eventLines, type Line } from "../ui/lines.ts";

/** The kinds that show the held engine lines above them; a narration tells them instead (AGT-37). */
const RELEASES = new Set<TableEvent["kind"]>(["options", "reaction", "question", "end"]);

interface SeatRecordOptions {
  language?: Language;
  /** How the seat names characters, in the run's language. */
  names?: SeatNames;
  /** Each thing the seat draws, in order; `kind` is the event's, or `command` for a command's answer. */
  record?: (drawn: { kind: string; text: string }) => void;
}

export class SeatRecord {
  private readonly handle: Handle;
  private readonly ui: UiWords;
  private readonly names: SeatNames;
  private readonly record: ((drawn: { kind: string; text: string }) => void) | undefined;
  /** Other characters' engine lines waiting for the DM's narration of them. */
  private held: Line[] = [];
  /** The options list standing, until the human's turn ends or another kind of ask comes. */
  private options: Extract<TableEvent, { kind: "options" }> | undefined;
  /** The loop is answering a typed command: its info, options and status lines are drawn as `command`. */
  private answeringCommand = false;

  constructor(handle: Handle, options: SeatRecordOptions = {}) {
    this.handle = handle;
    this.ui = UI_WORDS[options.language ?? "en"];
    this.names = options.names ?? new SeatNames(options.language ?? "en");
    this.record = options.record;
  }

  /** A character as the seat labels it: "Torva", «Торва». */
  readonly named = (handle: string): string => (this.ui === UI_WORDS.en ? handle.charAt(0).toUpperCase() + handle.slice(1) : this.names.person(handle));

  show(event: TableEvent): void {
    // The human's own words: the window drew them as they were typed.
    if (event.kind === "said") return;
    if (RELEASES.has(event.kind)) this.release();
    const answers = this.answeringCommand && (event.kind === "info" || event.kind === "options" || event.kind === "status");
    // Its text only: the data beside it (AGT-140) changes as others vote.
    const repeated = event.kind === "options" && this.options !== undefined && JSON.stringify(textOnly(this.options)) === JSON.stringify(textOnly(event));
    const lines = eventLines(event, this.handle, false, this.ui, this.named);
    if (!repeated && (event.kind !== "engine" || event.own)) this.drawn(answers ? "command" : event.kind, lines);
    switch (event.kind) {
      case "situation":
        if (this.options?.budget && event.situation && endsTurn(event.situation, this.handle)) this.options = undefined;
        return;
      case "options":
        this.options = event;
        return;
      case "engine":
        if (!event.own) this.held.push(...lines);
        return;
      case "narration":
        // The lines it narrates are told by it.
        this.held = [];
        return;
    }
  }

  answering(on: boolean): void {
    this.answeringCommand = on;
  }

  /** A step ended with no narration: what waited for one shows as it is. */
  unnarrated(): void {
    this.release();
  }

  ask(prompt: HumanPrompt): void {
    // Nothing waits for a narration while the human decides; a fight's options belong to the human's own turn.
    this.release();
    if (this.options?.budget && prompt.kind !== "combat_turn" && prompt.kind !== "pick") this.options = undefined;
  }

  private release(): void {
    const lines = this.held;
    this.held = [];
    this.drawn("engine", lines);
  }

  /** Hands what the seat draws to the run's record, blank lines left out. */
  private drawn(kind: string, lines: Line[]): void {
    const text = lines.map((l) => l.text).filter((t) => t.trim() !== "").join("\n");
    if (text !== "" && this.record) this.record({ kind, text });
  }
}

/** Whether a fresh situation ends the human's turn, so a standing turn block goes. */
function endsTurn(situation: { mode: string; turn?: string | null }, human: Handle): boolean {
  return situation.mode !== "combat" || situation.turn !== human;
}
