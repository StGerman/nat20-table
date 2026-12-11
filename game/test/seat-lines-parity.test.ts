// The Rust table writes an engine event for the seat as the TS table does (CON-53): `cargo run -p
// xtask -- seat-lines` writes each event's line with `nat20_table::seat_lines`, and this test holds
// every one against `seatLine` in `seat-lines.ts`. The events are the engine's own, from every
// conformance fixture (all 56 kinds, up to 40 of each), each in both languages, on the seat and
// in `/log`, with and without the human's character, a party and a card; ledger lines also under
// every reason with the human paying and paid. The names' own methods are held on every id the
// Russian dictionary knows. `$NAT20_XTASK` names a built xtask; otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import type { Event } from "@nat20-table/engine-client";
import { REPO } from "../src/paths.ts";
import { coinsRu, purseRu, ruDictionary, SeatNames, seatLine, type CardOnSeat, type PeopleBook } from "../src/table/seat-lines.ts";
import { coinPhrase, yourLine } from "../src/view.ts";

const FIXTURES = path.join(REPO, "contract/fixtures");
const PER_KIND = 40;

/** Every engine event in the conformance fixtures, up to `PER_KIND` of each kind. */
function fixtureEvents(): Event[] {
  const byKind = new Map<string, Event[]>();
  const seen = new Set<string>();
  const walk = (o: unknown): void => {
    if (Array.isArray(o)) return o.forEach(walk);
    if (!o || typeof o !== "object") return;
    const r = o as Record<string, unknown>;
    if ("seq" in r && "visibility" in r && "text" in r && "kind" in r) {
      const key = JSON.stringify({ ...r, seq: 0 });
      const list = byKind.get(r.kind as string) ?? [];
      if (!seen.has(key) && list.length < PER_KIND) {
        seen.add(key);
        list.push(r as unknown as Event);
        byKind.set(r.kind as string, list);
      }
      return;
    }
    Object.values(r).forEach(walk);
  };
  for (const file of readdirSync(FIXTURES).sort()) {
    for (const line of readFileSync(path.join(FIXTURES, file), "utf8").split("\n")) {
      if (!line.trim()) continue;
      try {
        walk(JSON.parse(line));
      } catch {
        // A fixture's comment line.
      }
    }
  }
  return [...byKind.values()].flat();
}

/** Each ledger line under every reason, the human paying and paid, coins and an item. */
function ledgerVariants(events: Event[], human: string): Event[] {
  const ledger = events.find((e): e is Extract<Event, { kind: "ledger" }> => e.kind === "ledger")!;
  const reasons = ["trade", "wage", "loot", "toll", "inn", "theft", "reward"] as const;
  const whats = [{ kind: "coins", copper: 1234 }, { kind: "coins", copper: 100 }, { kind: "item", item: "potion_of_healing", quantity: 2 }, { kind: "item", item: "rope", quantity: 1 }] as const;
  const pairs = [[human, "ilsa"], ["ilsa", human], [human, "wagon:1"], ["market:wendmouth", human], ["world", "goblin_1"], ["maren", "torva"], ["", human], [human, ""]] as const;
  return reasons.flatMap((reason) => whats.flatMap((what) => pairs.map(([from, to]) => ({ ...ledger, reason, what, from, to, text: `${from} gives ${to} it in toll.` }) as Event)));
}

function handlesOf(events: Event[]): string[] {
  const found = new Set<string>();
  for (const e of events) for (const [k, v] of Object.entries(e)) if (["actor", "target", "thief"].includes(k) && typeof v === "string") found.add(v);
  return [...found];
}

interface Setup {
  lang: "en" | "ru";
  ru: Record<string, string>;
  party: PeopleBook["party"];
  npcs: NonNullable<PeopleBook["npcs"]>;
  standing: string[];
  learn: Array<[string, string]>;
  lines: Array<{ event: Event; human: string | null; site: "seat" | "log"; party: string[] | null; card: (Omit<CardOnSeat, "choices"> & { choices: Record<string, string> }) | null }>;
  names: Array<{ name: string; args: unknown[] }>;
}

test("the Rust table writes every engine event for the seat as the TS table does", () => {
  const events = fixtureEvents();
  assert.equal(new Set(events.map((e) => e.kind)).size, 56, "every event kind the engine sends");
  const handles = handlesOf(events);
  const human = handles.includes("bren") ? "bren" : handles[0]!;
  const party = ["bren", "ilsa", "maren"].filter((h) => handles.includes(h) || h === human);
  const choiceIds = [...new Set(events.flatMap((e) => (e.kind === "card_advice" || e.kind === "card_resolved" ? [e.choice] : [])))];
  const card = (target: "caravan" | "blades", ownMove?: string) => ({
    id: "toll_bridge",
    target,
    text: "A toll-man in a тулуп bars the bridge.",
    choices: Object.fromEntries(choiceIds.map((id, i) => [id, i % 2 ? `Pay him and cross${i % 3 ? "." : "!"}` : `«Свернуть» ${id}`])),
    ...(ownMove ? { ownMove } : {}),
  });
  const cards = [null, card("caravan"), card("blades", "Перейти вброд")];
  const all = [...events, ...ledgerVariants(events, human)];
  const lines: Setup["lines"] = [];
  all.forEach((event, i) => {
    for (const site of ["seat", "log"] as const) {
      lines.push({ event, human, site, party, card: cards[i % 3]! });
      lines.push({ event, human: null, site, party: null, card: cards[(i + 1) % 3]! });
      if (i % 7 === 0) lines.push({ event, human: "", site, party: [], card: cards[(i + 2) % 3]! });
    }
  });
  const dictionary = ruDictionary();
  const ids = [...new Set([...handles, "world", "wagon:1", "market:wendmouth", "npc:old_tam", "draft_horse_1_2", "draft_horse_2_2", "goblin_1", "goblin_7", "a__1", "_5", ...Object.keys(dictionary.creatures).flatMap((c) => [c, `${c}_1`, `${c}_3_1`])])];
  const names: Setup["names"] = [
    ...ids.flatMap((id) => [{ name: "who", args: [id] }, { name: "person", args: [id] }]),
    ...events.slice(0, 400).map((e) => ({ name: "named", args: [e.text] })),
    { name: "named", args: ["goblin_1 hits bren; wolf_2 (wolf) misses Goblin_1 and гоблинgoblin_1, x_1y"] },
    ...["wendmouth", "mill_lane", "unknown_place"].flatMap((id) => [{ name: "place", args: [id] }, { name: "place", args: [id, "Wend Mouth"] }]),
    ...["salt", "dried_fish"].map((id) => ({ name: "good", args: [id] })),
    ...["mill_door", "yard"].map((id) => ({ name: "anchor", args: [id, "the mill door"] })),
    ...[...Object.keys(dictionary.things), "no_such"].map((id) => ({ name: "thing", args: [id, "Thing"] })),
    ...[...Object.keys(dictionary.options), "no_such"].map((id) => ({ name: "option", args: [id, "Option"] })),
    ...[...Object.keys(dictionary.variants), "help/athletics", "help/sleight_of_hand", "x/no_skill"].map((id) => ({ name: "variant", args: [id, "Variant"] })),
    ...[...Object.keys(dictionary.level_up), "no_such"].flatMap((id) => [{ name: "levelUpLine", args: [id, "A summary."] }, { name: "levelUpLine", args: [id, null] }]),
    ...[...Object.keys(dictionary.summaries), "no_such"].flatMap((id) => [{ name: "summary", args: [id, "A rule."] }, { name: "summary", args: [id, null] }]),
    ...[0, 1, 7, 10, 100, 120, 1234, 10_001].flatMap((c) => [{ name: "coinPhrase", args: [c] }, { name: "coinsRu", args: [c] }]),
    { name: "purseRu", args: [1, 3, 0, 22, 5] },
    { name: "purseRu", args: [0, 0, 0, 0, 0] },
    { name: "all", args: [] },
    ...all.filter((e) => e.kind === "ledger" || e.kind === "xp_awarded").flatMap((e) => [{ name: "yourLine", args: [e, human] }, { name: "yourLine", args: [e, "ilsa"] }]),
  ];
  const ru = { bren: "Брен", ilsa: "Ильза", wendmouth: "Солтмут", "good:salt": "соль", "anchor:mill_door": "дверь мельницы", "npc:old_tam": "Старый Там" };
  const people = { party: [{ handle: "bren", names: ["Bren", "Брен"] }, { handle: "ilsa", names: [] }, { handle: "maren", names: [""] }], npcs: [{ id: "old_tam", names: ["Tam"] }, { id: "maren", names: ["Maren"] }, { id: "torva", names: [""] }] };
  const standing = ["goblin_1", "goblin_2", "wolf_1", "draft_horse_1_2", "draft_horse_2_2", "giant_rat_3", ...handles.filter((h) => /_\d+$/.test(h)).slice(0, 6)];
  const setups: Setup[] = (["en", "ru"] as const).map((lang) => ({ lang, ru, ...people, standing, learn: [["goblin_boss_1", "Вожак"]], lines, names }));

  const ts = setups.map((s) => {
    const n = new SeatNames(s.lang, new Map(Object.entries(s.ru)), { lines: new Map(), party: s.party, npcs: s.npcs });
    n.seeing(s.standing);
    for (const [h, name] of s.learn) n.learn(h, name);
    return {
      lines: s.lines.map((l) =>
        seatLine(l.event, {
          names: n,
          ...(l.human !== null ? { human: l.human } : {}),
          site: l.site,
          ...(l.party ? { party: l.party } : {}),
          ...(l.card ? { card: { ...l.card, choices: new Map(Object.entries(l.card.choices)) } } : {}),
        }),
      ),
      names: s.names.map(({ name, args }) => {
        const a = args as never[];
        switch (name) {
          case "coinPhrase":
            return coinPhrase(a[0]!);
          case "coinsRu":
            return coinsRu(a[0]!);
          case "purseRu":
            return purseRu({ pp: a[0], gp: a[1], ep: a[2], sp: a[3], cp: a[4] });
          case "all":
            return n.all;
          case "yourLine":
            return yourLine(a[0]!, a[1]!) ?? null;
          case "place":
            return a[1] === undefined ? n.place(a[0]!) : n.place(a[0]!, a[1]);
          case "levelUpLine":
          case "summary":
            return (n[name] as (id: string, s: string | undefined) => string | undefined)(a[0]!, a[1] ?? undefined) ?? null;
          default:
            return (n[name as "who"] as (...x: unknown[]) => string)(...a);
        }
      }),
    };
  });

  const binary = process.env.NAT20_XTASK;
  const input = JSON.stringify(setups);
  const run = binary
    ? spawnSync(binary, ["seat-lines"], { cwd: REPO, encoding: "utf8", input, maxBuffer: 1 << 28 })
    : spawnSync("cargo", ["run", "--quiet", "-p", "xtask", "--", "seat-lines"], { cwd: REPO, encoding: "utf8", input, maxBuffer: 1 << 28 });
  assert.equal(run.status, 0, `xtask seat-lines failed: ${run.error?.message ?? run.stderr}`);
  const rust = JSON.parse(run.stdout) as Array<{ lines: Array<string | null>; names: unknown[] }>;
  setups.forEach((s, k) => {
    assert.equal(rust[k]!.lines.length, s.lines.length);
    s.lines.forEach((l, i) => assert.equal(rust[k]!.lines[i], ts[k]!.lines[i], `${s.lang} ${l.site} human=${l.human} card=${l.card?.target} ${JSON.stringify(l.event)}`));
    s.names.forEach((c, i) => assert.deepEqual(rust[k]!.names[i], ts[k]!.names[i], `${s.lang} ${c.name}(${JSON.stringify(c.args).slice(0, 300)})`));
  });
});
