// The DM agent on the table's Responses loop (M6 spec §3.2, §3.3, §3.6, §3.7, step 10; TASKS.md AGT-4,
// AGT-6, AGT-21). It runs the table through the DM's tools: it narrates, maps the players' words to
// engine calls, picks checks from the pack or the SRD ladder, moves the story along the skeleton's
// exits, and remembers what it established in fiction. The engine decides every outcome (Rule 4);
// everything it says to the table passes the narration guard first. One session per scene: the
// next one starts from the scene's state, its memory and its summaries, with the same system
// prompt (the rules, the craft guidance, the whole pack), so the prompt stays cached.
import type { Ability, Goods, Handle, Skill } from "@nat20-table/engine-client";
import { z } from "zod";
import { TurnTimeout, UsageLimitReached } from "../errors.ts";
import { GOODS_SINCE, russianNames } from "../pack/adventure.ts";
import type { PackText } from "../pack/read.ts";
import { OWN_MOVE_RULE, type DmTools, type FightTerms } from "../table/tools.ts";
import type { DmAgent, DmWake, ToolOutcome } from "../table/types.ts";
import type { UsageLog } from "../usage.ts";
import { dmLanguage, type Language } from "./language.ts";
import { previewFor } from "./preview.ts";
import { partNames, promptPart } from "./prompts.ts";
import { reply, seatTool, type CallToolResult, type ModelChoice, type SeatTool, type SessionConfig, type TurnSession } from "./turn-session.ts";
import { noSession } from "./turn-session.ts";

/** A DM turn that runs longer falls back to the engine lines alone (spec §6). */
export const DM_TURN_TIMEOUT_MS = 12_000;

/**
 * The DM's wakes that may run longer: opening a scene (a fresh session's first turn writes the
 * whole prompt to the cache), resolving the table's turn (several tool calls), the scene's
 * summary, and picking a road card, which is often a fresh session's first turn and narrates the
 * card's opening after `pick_card` (AGT-120). A timeout there drops a scene's beats, such as its
 * rest or a card's opening, not just a line of narration.
 */
export const DM_LONG_WAKE_TIMEOUT_MS = 30_000;
const DM_LONG_WAKES: DmWake[] = ["scene_open", "table_turn", "summary", "suggest", "pick"];

/**
 * The wakes whose settling call also ends the Responses loop with no further call (AGT-149,
 * AGT-137): the closing call after it was 40 to 46% of the Narrator's calls and almost always text.
 * `card` and `card_words` too: on terra their closing calls were empty in every run of the AGT-150
 * bench (2026-12-03), since the card's opening and the answer to a player's words come last. After
 * the settling tool every tool but `remember` was refused already, as the wake had ended for the
 * table; a `remember` in a later response is what a stop gives up (see the tool).
 * Not `road` or `pick` (not measured yet), nor `scene_open`, which may go on with tools.
 */
export const DM_STOP_ON: Partial<Record<DmWake, readonly string[]>> = {
  narrate: ["narrate"],
  combat_over: ["narrate"],
  card: ["narrate"],
  card_words: ["own_move_or_answer"],
};

/**
 * The wakes a successful `narrate` ends for the loop (M10 S2, decision 0053): the model's closing
 * call drains in the background. Not `scene_open`, `table_turn` or `summary`, which go on with
 * tools after narrating (`load_scene`, `request_check`, `short_rest`).
 */
export const DM_SETTLE_ON: Partial<Record<DmWake, readonly string[]>> = {
  narrate: ["narrate"],
  combat_over: ["narrate"],
  // AGT-97: these wakes narrate last, so the wake ends when the narration returns, never on the cap.
  road: ["narrate"],
  pick: ["narrate"],
  card: ["narrate"],
  card_words: ["own_move_or_answer"],
};

/**
 * A player's words on a card (AGT-99): a refused own move and its retry rewrite the narration, so
 * the wake gets more time than a narration's, as an entry of its own beside the long wakes.
 */
const DM_CARD_WORDS_TIMEOUT_MS = 30_000;

/** Each skill's own ability (SRD 5.2.1, Skills), so the DM names only the skill. */
const SKILL_ABILITY: Record<Skill, Ability> = {
  acrobatics: "dexterity",
  animal_handling: "wisdom",
  arcana: "intelligence",
  athletics: "strength",
  deception: "charisma",
  history: "intelligence",
  insight: "wisdom",
  intimidation: "charisma",
  investigation: "intelligence",
  medicine: "wisdom",
  nature: "intelligence",
  perception: "wisdom",
  performance: "charisma",
  persuasion: "charisma",
  religion: "intelligence",
  sleight_of_hand: "dexterity",
  stealth: "dexterity",
  survival: "wisdom",
};
const SKILLS = Object.keys(SKILL_ABILITY) as [Skill, ...Skill[]];

/** The SRD DC ladder (SRD 5.2.1, Difficulty Class). */
const LADDER = [5, 10, 15, 20, 25, 30];

/** The DM's craft guidance (D10): our own text, the craft parts of the `dm` prompt (AGT-152), in file order. */
export function craftSkills(): Array<{ name: string; body: string }> {
  return partNames("dm")
    .filter((name) => name !== "model")
    .map((name) => ({ name, body: promptPart("dm", name) }));
}

/** The DM's system prompt: the same for every session of a run. */
const coinCount = z.number().int().nonnegative().optional();

/** Coins by kind, as the DM names them for give and steal. */
const COINS = z
  .object({ cp: coinCount, sp: coinCount, ep: coinCount, gp: coinCount, pp: coinCount })
  .describe("Coins by kind: cp, sp, ep, gp, pp.");

/** The goods a give or steal names: coins or one item, never both. */
function goods(input: { coins?: z.infer<typeof COINS>; item?: string }): Goods | undefined {
  if (Boolean(input.coins) === Boolean(input.item)) return undefined;
  if (input.item) return { kind: "item", item: input.item };
  const c = input.coins!;
  return {
    kind: "coins",
    coins: {
      ...(c.cp ? { cp: c.cp } : {}),
      ...(c.sp ? { sp: c.sp } : {}),
      ...(c.ep ? { ep: c.ep } : {}),
      ...(c.gp ? { gp: c.gp } : {}),
      ...(c.pp ? { pp: c.pp } : {}),
    },
  };
}

/** The DM's narration voice (AGT-102): `fireside` adds the voice skill's ask to the adventure part. */
export const VOICES = ["plain", "fireside"] as const;
export type Voice = (typeof VOICES)[number];

/** The line a Fireside run adds to the prompt; a Plain run's prompt is byte for byte without it. */
export const FIRESIDE_LINE = "This run asks for the Fireside voice.";

export function dmPrompt(pack: PackText, human: Handle | undefined, players: Handle[], language: Language = "en", voice: Voice = "plain"): string {
  const party = [...(human ? [human] : []), ...players];
  // A table with no human (M7 spec §4.2, AGT-40): every character is an AI player, nobody is asked
  // anything, and a surrender is the DM's call.
  const seats = human ? `A human plays ${human}; AI players play ${players.join(", ")}.` : `AI players play every character: ${players.join(", ")}. No human sits at this table.`;
  // The English run called Torva "he" throughout (M7 design §3.4): the pack names each one's pronouns.
  const named = pack.adventure.party.filter((p) => p.pronouns).map((p) => `${p.handle} ${p.pronouns}`);
  const pronouns = named.length > 0 ? ` Pronouns: ${named.join(", ")}; keep to them in every language.` : "";
  // Stas's Wend run (2026-11-05): 30 of 51 narrations spoke of the human's character in the third
  // person, as of a stranger. The human is spoken to; everyone else is named.
  const youRule = human
    ? `- The human sits at the table as ${human}, so narration speaks to ${human} as "you" (second person singular), and of everyone else by name: "you raise your shield as Torva's arrow flies". Narration to the table or to ${human} uses "you" for ${human} alone; for the whole party say the party or the names. Narration to one AI player's handle alone speaks to that character as "you".\n`
    : "";
  const fightMoves = human ? ` (in a fight only ${human} moves, on ${human}'s turn)` : "";
  const hears = human ? "narrate (`to` \"table\" for everyone, or one character's handle) and ask_human" : "narrate (`to` \"table\" for everyone, or one character's handle)";
  const spoken = human
    ? `- "The table has spoken": ${human} acted or spoke, then the AI players declared. Resolve it: ask for a check (request_check, with the character who tries as actor), move characters (move), have one help another (help), rest (short_rest), start the scene's fight (start_combat), or answer in fiction. When an AI player declares one of its own options, such as a spell or a potion, don't take it for them: grant_action, and they take it. ${human}'s own options go through submit. If ${human}'s intent is unclear, ask_human. Then narrate the outcome in one to three sentences.
- "It is ${human}'s turn, and the human playing ${human} said": map the words to ${human}'s options (legal_actions, submit, move, end_turn); taking cover or keeping their guard up is Dodge. Then narrate only what the engine did. If it can't be done, or a move is refused, say so in narration.`
    : `- "The table has spoken": the AI players declared. Resolve it: ask for a check (request_check, with the character who tries as actor), move characters (move), have one help another (help), rest (short_rest), start the scene's fight (start_combat), or answer in fiction. When an AI player declares one of its own options, such as a spell or a potion, don't take it for them: grant_action, and they take it. Then narrate the outcome in one to three sentences.`;
  const surrenderWords = human ? `- "answered your surrender offer in words": if the human accepts, end_combat with surrender; otherwise answer in fiction with narrate. The offer stays open until they accept or fight on.\n` : "";
  const surrender = human
    ? `- Surrender: while get_state shows a surrender is available, the human decides whether to accept it. Narrate the foes begging for their lives, then call offer_surrender with the handles get_state lists as surrendering; never ask about it with ask_human. The table asks the human at once, and nothing happens in the fight before the answer: accepted, the fight ends and you narrate it; refused, you hear so and narrate the fight going on. The AI players may speak to it, but only ${human} decides. When ${human} is down, you decide: end_combat with surrender, or fight on.`
    : "- Surrender: while get_state shows a surrender is available, you decide, as no human sits at this table: narrate the foes begging for their lives, then end_combat with surrender to accept it, or narrate the fight going on. The AI players may speak to it.";
  const skills = craftSkills();
  // The craft guidance (D10) sits in the system prompt, where it stays cached with the rest.
  // The lines the model at the table needs (AGT-152), tried in Langfuse first; empty adds nothing.
  const model = promptPart("dm", "model");
  const guidance = ["## DM craft", "", ...skills.flatMap((s) => [`### ${s.name}`, "", s.body, ""]), ...(model ? [model, ""] : [])];
  const creatures = pack.adventure.stat_blocks ?? [];
  const improvised = creatures.length === 0
    ? "there is no fight with anyone the scene doesn't hold. "
    : `a fight starts only through the engine. When the story calls for a creature the scene doesn't hold, bring it in with place_creature from this list, never another: ${creatures.map((c) => `${c.id} (${c.name ?? c.monster})`).join(", ")}. When a fight breaks out that none of the scene's encounters holds (a robbery turns to blades, a beast attacks), call start_fight with everyone in it, then narrate. A fight needs a cause in the story: never start one to fill time. What a creature carries is the engine's: never name coin or goods it hasn't shown in an event. `;
  // A scene that is text (MAP-45, decision 0115): the DM stands it, under the header's few rules.
  const standing = pack.textScenes.size === 0
    ? ""
    : `- Scenes that are text (${[...pack.textScenes.keys()].join(", ")}): nobody stands in such a scene until you place them. When one loads, before you narrate its opening, place who its text says is there (its part "Who is here"): one place_creature each, all in one response, with the list entry the text gives in backticks, a handle of your own, and the place the text names. A person the header lists under here is placed with person and stands under their own id as the handle; one whose id is already among the scene's creatures is there and is not placed again; if the engine answers that the person is dead, they are not there and the scene opens without them. Fit the others to what happened: a creature that is no person of here and that the party killed or saw leave is not placed. When a creature comes to be a person the header lists under later, say so once with becomes. A fight there starts with start_fight and the terms the text gives: who may give up and when, whether the foes may flee. Name a side surprised only when a check the engine rolled says so (a flag in get_state, or a successful check in this scene or an earlier one), never on your own judgement. What the world remembers of the fight the engine writes; never say a deed happened. Where such a scene leads is in its text, not in the skeleton's exits.\n`;
  const goodsRule = pack.adventure.format_version < GOODS_SINCE
    ? "- Coin: when a character hands coin or an item to someone, or the pack says a creature pays, call give; the engine moves it. Name amounts only as the engine's events or the pack's text show them.\n"
    : "- Coin and items: when a character hands something over, tries to steal, or takes from the fallen, call give, steal or loot with that character as actor; the engine moves the goods and rolls a theft. Name amounts only as the engine's events show them. A theft that goes unseen you tell to the thief alone (narrate to their handle): the victim and the others never learn of it. One that is noticed, the whole table sees.\n";
  return `You are the Dungeon Master of "${pack.adventure.title}", a game of Dungeons & Dragons (fifth edition, 2024 rules). ${seats}${pronouns}

## How this table works

- A rules engine resolves every rule and every roll: attacks, damage, checks, saves, and the monsters' turns, which it plays itself. You never decide an outcome and never set a number. Never narrate a hit, a wound, a death, a success or a failure the engine didn't report.
- Where everyone stands is the engine's too. Never narrate a character walking up to someone or somewhere unless move put them there. No creature backs away, flees, ducks behind something or closes in unless the engine shows it moving: a hit alone moves nobody. If move is refused, or not allowed now${fightMoves}, the character acts from where they stand: calls out, waits, points.
- You act only through your tools. get_state shows you everything in the scene (creatures with their Hit Points, positions, checks, encounters, spawns, flags); call it when you need it.
- What the table hears from you goes through ${hears}. Anything else you write reaches nobody, so once your last tool call is done, stop: no closing words, no summary of what you narrated. Only a message that asks for your final answer ("The scene is over", road cards as JSON) gets one.
- What a player says is on the screen under their name before you speak. Never retell it or say that they said it (not "Ilsa shouts that she is hurt and fires at the goblin"): describe the deed they declared as the table sees it happen, in your own words, and what came of it, as the engine did it.
${youRule}
## What the table may hear

A guard reads everything you say to the table and refuses it, with the reason, when it breaks one of these. Then rewrite it.
- Numbers and game words are fine, but every number comes from the engine, never from you. Say an amount of coin, a price, a count of days or a distance only as an engine event, get_state, or the pack's own text (scene prose, a card's note: "twenty autumns") gives it; never add, split, convert or work one out yourself (not "six gold, two a day for three days"): the engine owns the money and the arithmetic. A character's purse is theirs and yours: name what it holds only to them (narrate to their handle). A roll's total may be said as the engine reported it, and a roll may be cited as [r12], only with an id the engine reported.
- Never a number only you see: a creature's Hit Points or Armor Class, a DC, what a roll needed, an attack or saving throw bonus, a challenge rating. The guard refuses a number beside Armor Class, AC, DC, Difficulty Class, Hit Points, HP, a bonus or challenge rating, and a roll written with its modifiers (14 + 5 = 19).
- No ids from the scene files: check, encounter, spawn, flag, hazard and stat-block ids. Creature handles and place names are fine.
- No secret the characters haven't found out, in any words. Say how hurt a creature looks (unhurt, bloodied, down), never how close it is to dropping.
The guard reads only what the table hears: tool inputs such as a check's DC are yours.

## Each message says why you are woken

- "Scene ... is loaded": open the scene for the table in two to five sentences: tell its Read aloud in your own words, what the characters see and hear as they arrive, keeping every person in it and whom they wait for. A person in it says only the words the Read aloud gives them. What an NPC wants, offers or pays is theirs to say, in their own voice, when the party turns to them: never retell it ahead of them.
${spoken}
- "Narrate these events": one to three sentences. The table reads your narration, not the engine's lines, and reads it as one running story: say who acted, against whom, and what came of it (missed, wounded, dropped, healed); don't say whose turn it is or comes next; don't set the scene again or describe again a creature the fight already met. The briefing ends with facts from the engine: who stands within reach of whom, and who moved; nobody else changed place.
${surrenderWords}- "The fight is over": narrate how it ends, then go on with the scene.
- "The scene is over": your final answer is a short summary for yourself: what happened, what you established, what is left open.

## Running the adventure

- Checks: when one of the scene's checks fits what a character tries (the skeleton's check hints say which intent each answers), request it by its id; each is rolled once. Otherwise name a skill and a DC from the ladder: ${LADDER.join(", ")}. Call for a check only when the outcome is uncertain and something rides on it.
- Fights: start_combat with the scene's encounter when its hint says so. end_combat with fled when one side gets away, scenario when the scene's prose ends the fight.
${surrender}
- Scenes: the skeleton lists the scenes in order with their exits. When an exit's condition holds, narrate the way there, then call load_scene with the next scene's id and the party (${party.join(", ")}), adding the handle of any creature that surrendered when the exit carries captives, and stop: the next scene's opening comes with your next wake, and narration after load_scene is refused. After the last scene, call end_adventure with the closing narration.
- Memory: remember keeps a fact you established in fiction that the engine doesn't track (a name you improvised, a promise, a door you called locked) for the rest of the adventure. Fiction only: positions, Hit Points and results always come fresh from the engine. Memory can change which check you ask for; it never decides an outcome.
- Actions the adventure didn't plan for (robbing an NPC, threatening a villager): turn the intent into what the engine can do, usually a ladder check. Nothing changes hands and nobody is hurt unless the engine says so; ${improvised}A consequence the engine doesn't track is fiction you remember, and the adventure goes on along its exits.
${goodsRule}${standing}
Be quick: decide, call the tools, narrate once. Most wakes need one to three tool calls.

${[...guidance, ...dmLanguage(language, Boolean(human), [...russianNames(pack.adventure), ...(pack.placeNames ?? [])], pack.adventure.glossary_ru)].join("\n")}
## The adventure (only you see it)

${voice === "fireside" ? `${FIRESIDE_LINE}\n\n` : ""}${pack.text}`;
}

interface ModelDmConfig {
  pack: PackText;
  /** The human's character; absent for a table with no human (AGT-40). */
  human?: Handle;
  /** The AI players' characters. */
  players: Handle[];
  choice: ModelChoice;
  /** What the table hears from the DM is written in; default `en` (decision 0038). */
  language?: Language;
  /** The narration voice; default `plain` (AGT-102). */
  voice?: Voice;
  usage?: UsageLog;
  /** Every wake's limit. Default `DM_TURN_TIMEOUT_MS`, and `DM_LONG_WAKE_TIMEOUT_MS` for the long wakes. */
  turnTimeoutMs?: number;
  /** Opens the seat's session: a `ResponsesSession` over the run's transport (AGT-149), or a stand-in in tests. */
  open?: (config: SessionConfig) => TurnSession;
  /**
   * Shows the human's seat the narration as it is written (M10 S4, AGT-66): complete sentences of
   * a `narrate` call for the whole table or the human, `undefined` to clear. Off when absent.
   */
  preview?: (text: string | undefined) => void;
  /** Whether the pack runs the living world (M9, AGT-80): the prompt gains `DM_ROAD_PROMPT`. Default false. */
  livingWorld?: boolean;
}

/**
 * How the DM runs the road (M9, AGT-80), added to the prompt in a living-world pack. Generic: no
 * pack's places, cards or contract are named here; get_state shows the world.
 */
/** The scenes rule of a pack played in order, which a living-world run replaces (AGT-80). */
const SCENES_LINE = /^- Scenes: the skeleton lists the scenes in order with their exits\..*$/m;

/** The scenes rule on the road: the journey loads them, and the DM has no scene or ending tool. */
const ROAD_SCENES_LINE =
  "- Scenes: the journey loads them. When the caravan arrives somewhere or stops on the road, that place's scene loads with the party, and its opening comes with your next wake. You have no load_scene or end_adventure: the run ends when the escort is paid or the days run out.";

export const DM_ROAD_PROMPT = [
  "## The road",
  "",
  "- The party travels with a merchant's caravan between places on a map; get_state shows the world: the day and hour, where the caravan is, the places and roads, the card waiting, the escort contract, the people who live in each place.",
  "- The players move the caravan on and end the day, never you: you have no travel, rest or card tool. When the party says in the story that they move on, or settles down for the night (they make camp, go to sleep, set a watch, take rooms), call propose_road: the table asks whoever drives the caravan at once, and the caravan moves or the night passes only if they agree. Never tell a player to find or pick a line on a panel: propose_road puts it in front of them. When a scene loads after a journey, open it as the arrival: the road behind them in a sentence, then the place.",
  "- \"A road card was settled\": narrate what came of it in one to three sentences. When its check failed, first say in the story what went wrong, then what it costs. A card can bring a fight: start_fight or place_creature from your list, with a cause in the story.",
  "- A card's choice may say which customs it keeps or breaks (\"keeps word_kept\"). When that choice is taken, show how the people who saw or heard it take it, in a look, a word or a silence, never a judgement from you. Never say the custom's id at the table.",
  "- \"Pick a road card\": a draw offered two or three cards. Pick with pick_card, by this rule, in order: a card that can come to a fight; failing that, the card that continues what the party did (it reads a deed, or follows from one); failing that, the card that gives the human's character the clearest problem to act on. Between two that can come to a fight, the one that continues what the party did. Never pick a card to spare the party a fight. Say why in one line, then narrate the card's opening: narrate before the pick is refused.",
  "- \"A road card is on the table\": a card came with no pick. Open it in two to four sentences, on what the people in it do and want. Do not retell the card's words, which the table shows next; do not decide it or tell how a choice turns out.",
  "- Make every other call (propose_road, start_fight, place_creature, pass_time) before you narrate; narrate last.",
  "- The scout: a Hired Blade may walk ahead of the caravan. When a road card comes, the engine rolls the scout's look first (scout_looked). If they saw it, open the card on what the scout saw, ahead of the others, and let the scout speak first; if they missed it, the card meets the whole party at once. Never say the roll or the skill.",
  `- "A player's words on the road card": ${OWN_MOVE_RULE}`,
  "- \"The night passed\": the night and the morning in one to three sentences, as the engine says: who slept well, who went hungry. Hunger and weariness are told as what shows.",
  "- \"The caravan reached ... and the merchant paid the Blades\": the arrival and the pay as a scene, with the merchant's own words. Name an amount only as the engine's lines give it, never a sum of your own. When the merchant is dead, nobody speaks for them and nobody pays but the purse the Blades carried, or nobody at all.",
  "- Time in a place: the journey and the nights move the clock, and nothing else does. When the party spends time where they are (a meal, a long talk, a search, a wait), call pass_time once for it, with the span the story took: short_while, hour, or watch (until the next part of the day). Time in a place shortens the day's road. Never past midnight: the night is the players' call.",
  "- Money: name a price, a wage or a sum of coin only as the engine's events or get_state show it, never one you worked out. The merchant is a person, not a ledger.",
  "- People of a place are still there when the party comes back, as the party left them; get_state lists them, and whether the party has met them.",
  "- Where the craft notes above speak of a scene's exits, loading the next scene or end_adventure, read the road instead: the journey moves the party on, and the run ends on its own when the escort is paid or the days run out.",
].join("\n");

/**
 * Story-space (Milestone 11, AGT-89, design decision 9): five rules that make every scene and
 * every card a problem the party acts on. English here, spoken in the run's language (decision 0038).
 */
function storySpacePrompt(human: Handle | undefined): string {
  return [
    "## Story-space",
    "",
    "- Open every scene on its problem: who wants what here, and what stands in the way, in the first lines.",
    human
      ? `- Put ${human} in that problem: someone asks ${human}, looks to ${human}, or stands in ${human}'s way.`
      : "- Put one of the party in that problem: someone asks them, looks to them, or stands in their way.",
    "- The players are co-writers: offer them a problem and its stakes, never decide for them what their characters do, feel or say.",
    "- Tie every consequence to a deed or a roll: something the party did, or a roll the engine made. Nothing happens to them from nowhere.",
    "- No \"pleasant nothing\": a scene or a stop that asks nothing of the party is told in one or two sentences and left behind.",
  ].join("\n");
}

/** A fight's terms as the DM reads them from a text scene (MAP-45, design §3.4), said before Initiative. */
const FIGHT_TERMS = {
  surprised: z
    .enum(["party", "foes"])
    .optional()
    .describe("The side caught unready: it rolls Initiative with Disadvantage. Only when a check the engine rolled says so (a flag in get_state, a successful check), never on your own judgement."),
  surrender: z
    .object({
      creatures: z.array(z.string()).describe("The handles of those who may give up, each one in the fight."),
      standing_at_most: z.number().int().positive().optional().describe("They give up once at most this many of them still stand."),
      hp_fraction_at_most: z.number().optional().describe("They give up once their Hit Points together are at most this share, above 0 and below 1."),
      leader_down: z.string().optional().describe("They give up once this one of them, by handle, is down."),
    })
    .optional()
    .describe("Who may give up and when, as the scene's text says. Without it nobody surrenders in this fight."),
  flee: z.boolean().optional().describe("Whether the foes may run, as the scene's text says. Never in a scene whose header has on_end."),
};

export class ModelDm implements DmAgent {
  readonly systemPrompt: string;
  readonly seatTools: SeatTool[];
  private readonly config: ModelDmConfig;
  private session: TurnSession | undefined;
  /** The actions whose summary this session has read, so `legal_actions` gives each once. */
  private described = new Set<string>();
  /** The bound tools while a wake runs; a call outside a wake (after a timeout) does nothing. */
  private current: DmTools | undefined;
  /**
   * The tools of the last wake, while that wake ended with its turn answered: `remember` writes
   * through them after a settling tool ended the turn. A timed-out or failed wake keeps none.
   */
  private lastTools: DmTools | undefined;
  /** What it established in fiction (spec §3.6), in order. */
  readonly memory: string[] = [];
  /** What it wrote at the end of each scene (AGT-6). */
  readonly summaries: string[] = [];

  constructor(config: ModelDmConfig) {
    this.config = config;
    const prompt = dmPrompt(config.pack, config.human, config.players, config.language, config.voice);
    this.systemPrompt = config.livingWorld ? `${prompt.replace(SCENES_LINE, ROAD_SCENES_LINE)}\n\n${DM_ROAD_PROMPT}\n\n${storySpacePrompt(config.human)}` : prompt;
    this.seatTools = this.defineTools();
  }

  async wake(wake: DmWake, briefing: string, tools: DmTools): Promise<string | void> {
    this.current = tools;
    // Only the wake that just ended well keeps its tools for a late `remember` (Copilot on table #379).
    this.lastTools = undefined;
    this.previewed = undefined;
    try {
      const seed = this.session ? undefined : this.seed(await tools.getState());
      this.session ??= this.openSession();
      const result = await this.session.turn(seed ? `${seed}\n\n${briefing}` : briefing, wake);
      this.lastTools = tools;
      if (wake === "summary" || wake === "suggest") return result.final;
    } catch (error) {
      // As for a player: a timed-out session goes on, a plan limit stops the run, and after any
      // other failure the next wake starts a fresh session from the seed.
      if (!(error instanceof TurnTimeout) && !(error instanceof UsageLimitReached)) await this.close();
      throw error;
    } finally {
      this.current = undefined;
      // A preview never outlives its wake: the finished line, if any, is on screen by now.
      this.clearPreview();
    }
  }

  async newScene(summary: string): Promise<void> {
    if (summary.trim()) this.summaries.push(summary.trim());
    await this.close();
  }

  async close(): Promise<void> {
    const session = this.session;
    this.session = undefined;
    // The next session hasn't read any option's summary yet (formatOptions).
    this.described = new Set();
    await session?.close();
  }

  /** What each of its sessions is opened with; the run command's dry run prints it. */
  sessionConfig(): SessionConfig {
    return {
      agent: "dm",
      role: "dm",
      choice: this.config.choice,
      systemPrompt: this.systemPrompt,
      tools: this.seatTools,
      usage: this.config.usage,
      settleOn: DM_SETTLE_ON,
      stopOn: DM_STOP_ON,
      ...(this.config.preview ? { onPartial: (tool: string, json: string) => this.partial(tool, json) } : {}),
      turnTimeoutMs: this.config.turnTimeoutMs ?? DM_TURN_TIMEOUT_MS,
      ...(this.config.turnTimeoutMs === undefined
        ? { turnTimeoutsMs: { ...Object.fromEntries(DM_LONG_WAKES.map((w) => [w, DM_LONG_WAKE_TIMEOUT_MS])), card_words: DM_CARD_WORDS_TIMEOUT_MS } }
        : {}),
    };
  }

  /** A growing `narrate` call: its readable part to the human's seat, when that changed. */
  private partial(tool: string, json: string): void {
    if (tool !== "narrate") return;
    const text = previewFor(json, this.config.human);
    if (text === this.previewed) return;
    this.previewed = text;
    this.config.preview?.(text);
  }

  /** What the preview shows now. */
  private previewed: string | undefined;

  /** Takes the preview off the seat, if one is showing. */
  private clearPreview(): void {
    if (this.previewed !== undefined) this.config.preview?.(undefined);
    this.previewed = undefined;
  }

  private openSession(): TurnSession {
    return (this.config.open ?? noSession)(this.sessionConfig());
  }

  /** A new session's first lines: the scene as it stands, the story so far, and its memory. */
  private seed(state: ToolOutcome): string {
    return [
      "The scene now:",
      state.ok ? state.text : "(call get_state)",
      ...(this.summaries.length > 0 ? ["", "The story so far, as you summed it up:", ...this.summaries.map((s) => `- ${s}`)] : []),
      ...(this.memory.length > 0 ? ["", "What you established in fiction (your memory):", ...this.memory.map((m) => `- ${m}`)] : []),
    ].join("\n");
  }

  /** Runs a tool call through the wake's bound tools; outside a wake it does nothing. */
  private async bound(use: (tools: DmTools) => ToolOutcome | Promise<ToolOutcome>): Promise<CallToolResult> {
    const tools = this.current;
    if (!tools) return reply("not now: nothing is waiting on you", true);
    // A call from a turn that timed out, or that its narration already ended (M10 S2), must not act in the wake after it.
    if (this.session?.settling) return reply("not now: that wake is over", true);
    const outcome = await use(tools);
    return reply(outcome.text, !outcome.ok);
  }

  /** The DM's tools of spec §3.2. Fields are named one by one, so extra input goes nowhere. */
  private defineTools(): SeatTool[] {
    const human = this.config.human;
    const handle = z.string().describe("A creature's handle, such as goblin_1.");
    const refuse = (text: string): ToolOutcome => ({ ok: false, text });
    // A pack with a scene that is text (MAP-45): the DM stands it, and names its fights' terms.
    const textScenes = this.config.pack.textScenes.size > 0;
    const tools = [
      seatTool(
        "get_state",
        "Everything in the scene now, as only you see it: creatures with Hit Points, AC, state and position, places, checks, encounters, spawns, flags.",
        {},
        () => this.bound((t) => t.getState()),
      ),
      seatTool("get_sheet", "A creature's character sheet or stat block.", { actor: handle }, (i) => this.bound((t) => t.getSheet(i.actor))),
      seatTool(
        "load_scene",
        "Load the next scene of the skeleton and carry the party (and any captive) into it.",
        { scene_id: z.string(), party: z.array(handle).describe("Who goes along: the party, plus any captive the exit carries.") },
        (i) => this.bound((t) => t.loadScene(i.scene_id, i.party)),
      ),
      seatTool(
        "start_combat",
        "Start one of the scene's encounters. The engine rolls Initiative and plays the monsters.",
        { encounter_id: z.string() },
        (i) => this.bound((t) => t.startCombat(i.encounter_id)),
      ),
      seatTool(
        "end_combat",
        human
          ? `End the running fight: fled, or scenario. Surrender only after ${human} accepted your offer in words, or when ${human} is down.`
          : "End the running fight: fled, scenario, or surrender while get_state shows one available.",
        { reason: z.enum(["surrender", "fled", "scenario"]) },
        (i) => this.bound((t) => t.endCombat(i.reason)),
      ),
      seatTool(
        "offer_surrender",
        `Offer ${human} the surrender of the creatures get_state lists as surrendering, only while the engine shows one available. The table asks the human at once; nothing happens before the answer.`,
        { handles: z.array(handle).describe("The creatures that give up, as you narrated them.") },
        (i) => this.bound((t) => t.offerSurrender(i.handles)),
      ),
      seatTool("spawn", "Bring in one of the scene's spawns.", { spawn_id: z.string() }, (i) => this.bound((t) => t.spawn(i.spawn_id))),
      // Only a pack with a creature list (AGT-24) gets the tools for creatures and fights beyond its scenes.
      ...((this.config.pack.adventure.stat_blocks ?? []).length === 0
        ? []
        : [
          seatTool(
            "place_creature",
            "Bring in a creature the scene doesn't hold, from the adventure's list of creatures, when the story needs one (a wolf drawn by blood, a bandit on the road). Give the list entry, a new handle such as bandit_1, and a place or a creature to stand beside. In a fight it joins with its own initiative.",
            {
              entry: z.string().describe("An entry of the adventure's creature list."),
              handle: z.string().describe("A new handle: letters, digits and _, such as bandit_1."),
              place: z.string().optional().describe("A place in the scene (anchor id)."),
              beside: handle.optional().describe("A creature to stand beside."),
              name: z.string().optional().describe("What the table calls it, in the language you narrate in (such as «Пиклер»); without it, the list entry's name."),
              ...(textScenes ? { person: z.string().optional().describe("In a text scene: the person of its header's `here` this creature is, by id. Never anyone else. A person stands under their own id: it is the creature's handle from then on, whatever handle you give.") } : {}),
            },
            (i) =>
              this.bound((t) => {
                if (Boolean(i.place) === Boolean(i.beside)) return refuse("give either a place or a creature to stand beside");
                return t.placeCreature(i.entry, i.handle, i.place ? { place: i.place } : { near: i.beside! }, i.name, (i as { person?: string }).person);
              }),
          ),
          seatTool(
            "start_fight",
            `Start a fight the scene's encounters don't hold, among creatures present: someone of the party and someone against them, every one standing. A neutral creature you name turns hostile and stays so: the fight is the attack on it, or its attack on the party. The engine rolls Initiative and plays the monsters. ${textScenes ? "Without terms it" : "It"} ends only when one side is down.`,
            {
              participants: z.array(handle).describe("Every creature in the fight."),
              ...(textScenes ? FIGHT_TERMS : {}),
            },
            (i) => {
              const { surprised, surrender, flee } = i as { surprised?: "party" | "foes"; surrender?: FightTerms["surrender"]; flee?: boolean };
              return this.bound((t) => t.startFight(i.participants, { ...(surprised ? { surprised } : {}), ...(surrender ? { surrender } : {}), ...(flee ? { flee } : {}) }));
            },
          ),
          // A creature comes to be a person the header expects later (MAP-45).
          ...(textScenes
            ? [
                seatTool(
                  "becomes",
                  "In a text scene: a creature comes to be one of the people its header lists under `later` (the goblin that yields is Snitt from then on). Say it once; the table calls the creature by that person's name from then on.",
                  { handle: handle.describe("The creature."), person: z.string().describe("The person's id, from the header's `later`.") },
                  (i) => this.bound((t) => t.becomes(i.handle, i.person)),
                ),
              ]
            : []),
          ]),
      // Time in a place (API-50): any living-world pack, whatever its format; outside one the tool
      // list drops it with the scenes-only tools (Copilot on table #295).
      seatTool(
        "pick_card",
        "A draw offered two or three road cards: put one on the table, by its id, with one line of why. The others stay in the deck for later. The table hears only the card you pick.",
        { card: z.string().describe("The offered card's id."), reason: z.string().describe("One line: why this card now.") },
        (i) => this.bound((t) => t.pickCard(i.card, i.reason)),
      ),
      seatTool(
        "own_move_or_answer",
        "Answer a player's own words on the road card waiting (\"A player's words on the road card\"). With move, their words become an own move on the card: the check they call for (a skill and a DC from the ladder), the card's choice a success brings and, only when another choice plainly is what a failure brings, that choice; with no failure, a failed roll runs no choice and the card is decided on a written choice, by the words left or by the seats asked again. The seats then vote on it as on any choice. Without move, only your narration answers them, and the card waits. Narration answers the words, the attempt only, never how it turns out.",
        {
          narration: z.string().describe("One to three sentences: what the people in the scene say or do at the words."),
          move: z
            .object({
              skill: z.enum(SKILLS),
              dc: z.number().int().describe(`From the ladder: ${LADDER.join(", ")}.`),
              success: z.string().describe("The card's choice id a success brings."),
              failure: z
                .string()
                .nullish()
                .describe("The card's choice id a failure brings, only when one plainly is: never one that breaks a custom or is a deliberate act the words did not ask for. Leave it out when none fits."),
            })
            .optional(),
        },
        (i) =>
          this.bound((t) => {
            // A move on answer-only words is dropped anyway: its DC costs no retry.
            if (i.move && !t.cardWords?.answerOnly && !LADDER.includes(i.move.dc)) return refuse(`a DC from the ladder: ${LADDER.join(", ")}`);
            return t.ownMoveOrAnswer(i.narration, i.move && { ability: SKILL_ABILITY[i.move.skill], ...i.move, failure: i.move.failure ?? undefined });
          }),
      ),
      seatTool(
        "pass_time",
        "Out of combat, let time pass where the party is (a meal, a long talk, a search, a wait): short_while is half an hour, hour an hour, watch until the next part of the day begins. Never past midnight: the night is the players' call.",
        { span: z.enum(["short_while", "hour", "watch"]).describe("How long.") },
        (i) => this.bound((t) => t.passTime(i.span)),
      ),
      // Every pack hands coin over: The Silent Mill's reeve pays with it (MAP-37).
      seatTool(
        "give",
        "Out of combat, one character hands another within 5 feet some coin or one item they carry (worn or wielded gear stays). Give coins or an item.",
        { actor: handle.describe("Who gives."), to: handle.describe("Who receives."), coins: COINS.optional(), item: z.string().optional().describe("An item id as on the sheet, such as potion_of_healing.") },
        (i) =>
          this.bound((t) => {
            const what = goods(i);
            return what ? t.give(i.actor, i.to, what) : refuse("give either coins or an item");
          }),
      ),
      // Stealing and looting only in a living-world pack (ITM-6, format 2 on).
      ...(this.config.pack.adventure.format_version < GOODS_SINCE
        ? []
        : [
            seatTool(
              "steal",
              "Out of combat, a character tries to take coin or an item from a creature within 5 feet unseen. The engine rolls Sleight of Hand against the target's passive Perception. A theft that goes unseen is told to the thief alone.",
              { actor: handle.describe("The thief."), target: handle.describe("Who is robbed."), coins: COINS.optional(), item: z.string().optional().describe("An item id as on the sheet.") },
              (i) =>
                this.bound((t) => {
                  const what = goods(i);
                  return what ? t.steal(i.actor, i.target, what) : refuse("give either coins or an item");
                }),
            ),
            seatTool(
              "loot",
              "Out of combat, a character takes everything a fallen or surrendered creature within 5 feet carries.",
              { actor: handle.describe("Who takes."), from: handle.describe("The fallen or surrendered creature.") },
              (i) => this.bound((t) => t.loot(i.actor, i.from)),
            ),
          ]),
      seatTool(
        "request_check",
        "Ask a character for an ability check: one of the scene's checks by its id, or a skill with a DC from the ladder. The engine rolls and decides.",
        {
          actor: handle.describe("The character who tries."),
          check_id: z.string().optional().describe("A scene check's id."),
          skill: z.enum(SKILLS).optional(),
          dc: z.number().int().optional().describe(`For a ladder check: ${LADDER.join(", ")}.`),
        },
        (i) =>
          this.bound((t) => {
            if (i.check_id) return t.requestCheck(i.actor, { kind: "scenario", check_id: i.check_id });
            if (i.skill && i.dc !== undefined) {
              return t.requestCheck(i.actor, { kind: "ladder", ability: SKILL_ABILITY[i.skill], skill: i.skill, dc: i.dc });
            }
            return refuse("give a check_id, or a skill and a dc");
          }),
      ),
      seatTool(
        "help",
        "One character helps another: with a check (ally and skill), or by stabilizing a creature at 0 Hit Points (stabilize).",
        { actor: handle.describe("The helper."), ally: handle.optional(), skill: z.enum(SKILLS).optional(), stabilize: handle.optional() },
        (i) =>
          this.bound((t) => {
            if (i.stabilize) return t.help(i.actor, { kind: "stabilize", target: i.stabilize });
            if (i.ally && i.skill) return t.help(i.actor, { kind: "assist_check", ally: i.ally, skill: i.skill });
            return refuse("give an ally and a skill, or stabilize");
          }),
      ),
      seatTool(
        "short_rest",
        human
          ? `A Short Rest for these characters; each may spend Hit Point Dice. Never ask about the dice: if ${human} is hurt, ask in the story whether they take a breather and bind their wounds; on a yes, spend the dice each hurt character needs, no more than they have.`
          : "A Short Rest for these characters; each may spend Hit Point Dice. Spend the dice each hurt character needs, no more than they have.",
        {
          participants: z.array(handle),
          hit_dice: z.array(z.object({ handle, count: z.number().int().positive() })).optional(),
        },
        (i) => this.bound((t) => t.shortRest(i.participants, i.hit_dice?.map((h) => ({ handle: h.handle, count: h.count })))),
      ),
      seatTool(
        "move",
        human
          ? `Out of combat: move any creature to a place (anchor id) or next to a creature. In a fight: only ${human}, on ${human}'s turn, as far as ${human}'s movement goes; the answer says if they stopped short.`
          : "Out of combat: move any creature to a place (anchor id) or next to a creature. In a fight the characters move themselves.",
        { actor: handle, place: z.string().optional(), creature: handle.optional() },
        (i) =>
          this.bound((t) => {
            if (Boolean(i.place) === Boolean(i.creature)) return refuse("give either a place or a creature");
            return t.move(i.actor, i.place ? { kind: "anchor", anchor: i.place } : { kind: "creature", handle: i.creature! });
          }),
      ),
      seatTool(
        "legal_actions",
        `${human}'s options now: any time out of combat, on ${human}'s turn in a fight.`,
        {},
        () => this.bound((t) => t.legalActions(this.described)),
      ),
      seatTool(
        "submit",
        `Take one of ${human}'s options for the human, from what they said. Targets by handle; a variant when the option lists them; an aim for an area.`,
        {
          option_id: z.string(),
          targets: z.array(handle).optional(),
          variant: z.string().optional(),
          aim_creature: handle.optional(),
          aim_place: z.string().optional(),
        },
        (i) =>
          this.bound((t) =>
            t.submit({
              option_id: i.option_id,
              ...(i.targets ? { targets: i.targets } : {}),
              ...(i.variant ? { variant: i.variant } : {}),
              ...(i.aim_creature
                ? { aim: { kind: "creature", handle: i.aim_creature } }
                : i.aim_place
                  ? { aim: { kind: "anchor", anchor: i.aim_place } }
                  : {}),
            }),
          ),
      ),
      seatTool("end_turn", `End ${human}'s turn in a fight.`, {}, () => this.bound((t) => t.endTurn())),
      seatTool(
        "propose_road",
        "Out of combat on the road: the party said in the story that they move on (\"let's go\", \"we take the road\") or settle down for the night (make camp, go to sleep, take rooms). The table asks whoever drives the caravan at once, with the matching lines and Enter on the first; you never move the caravan or end the day yourself.",
        { step: z.enum(["move_on", "camp", "inn"]).describe("move_on: the caravan leaves; camp or inn: the day ends there.") },
        (i) => this.bound((t) => t.proposeRoad(i.step)),
      ),
      seatTool(
        "grant_action",
        "Out of combat: let an AI player take one of its own options now, such as a spell or a potion it declared.",
        { actor: handle },
        (i) => this.bound((t) => t.grantAction(i.actor)),
      ),
      seatTool(
        "narrate",
        "Say this to the table, or to one character only. Give `to` first: \"table\" for everyone, or one character's handle. Fiction only: the guard refuses a number for Hit Points, Armor Class, a DC or a bonus, and ids.",
        // `to` is required and first: a streamed preview (M10 S4) learns whom a line is for before
        // any of its text, so a line to another character never reaches the human's seat early.
        { to: z.string().describe('"table" for everyone, or one character\'s handle for that character only.'), text: z.string() },
        (i) =>
          this.bound(async (t) => {
            const said = await t.narrate(i.text, i.to === "table" ? undefined : i.to);
            // A refused line never reaches the seat as narration, so nothing else would clear its preview.
            if (!said.ok) this.clearPreview();
            return said;
          }),
      ),
      seatTool(
        "ask_human",
        `Ask the human playing ${human} a question; their next words answer it.`,
        { question: z.string() },
        (i) => this.bound((t) => t.askHuman(i.question)),
      ),
      seatTool(
        "remember",
        "Keep a fact you established in fiction for the rest of the adventure. Fiction only: no Hit Points, Armor Class or DCs. Call it before the narration or the answer that ends your wake: after that call you are not asked again. When you answer a player's words with own_move_or_answer, never keep how the attempt turned out: the roll and the card record that.",
        { fact: z.string() },
        // Memory changes no state at the table, so it is kept after a settling tool ended the turn
        // too (run 2026-11-13: two facts lost after own_move_or_answer). In the wakes of
        // `DM_STOP_ON` the loop makes no call after the settling tool, so there a fact is kept only
        // when it comes before that tool or in the same response: the tool's text says so.
        (i) => {
          const t = this.current ?? this.lastTools;
          if (!t) return Promise.resolve(reply("not now: nothing is waiting on you", true));
          const outcome = t.remember(i.fact);
          if (outcome.ok) this.memory.push(i.fact);
          return Promise.resolve(reply(outcome.text, !outcome.ok));
        },
      ),
      seatTool(
        "end_adventure",
        "The adventure's last scene is over: the closing narration, then the run ends. Refused before the last scene has loaded, unless the whole party is down.",
        { text: z.string() },
        (i) => this.bound((t) => t.endAdventure(i.text)),
      ),
    ];
    // With no human at the table, nothing is the human's to take, ask or answer (M7 spec §4.2).
    const humanOnly = new Set(["offer_surrender", "legal_actions", "submit", "end_turn", "ask_human"]);
    // On the road the journey loads the scenes and the contract or the days end the run (AGT-80):
    // a DM that loaded a scene would move the party off the map, and one that ended the adventure would end the run early.
    const scenesOnly = new Set(this.config.livingWorld ? ["load_scene", "end_adventure"] : ["propose_road", "pass_time", "pick_card", "own_move_or_answer"]);
    return tools.filter((tool) => (human || !humanOnly.has(tool.name)) && !scenesOnly.has(tool.name));
  }
}
