// The Rust table reads every pack as the TS table does (CON-52, design rust-table-design.md §7.2):
// `cargo run -p xtask -- pack dump` prints what `nat20_table::pack` reads of each pack in
// `scenarios/`, and this test holds it against what `game/src/pack/` reads, every key in the same
// order, so the Narrator's prompt and the files written from a pack come out the same. `$NAT20_XTASK`
// names a built xtask (CI's ts job has no Rust toolchain); otherwise cargo builds and runs it.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import path from "node:path";
import { test } from "node:test";
import { REPO } from "../src/paths.ts";
import { russianNames } from "../src/pack/adventure.ts";
import { goodsWithoutRu, knownPlaceNames, readCampaign, rosterProblems, seatCards, worldSeatNames } from "../src/pack/campaign.ts";
import { repoPacks } from "../src/pack/check.ts";
import { chapterDrawing, chapterPlace, packChapter } from "../src/pack/chapter-drawing.ts";
import { pickPicture, plansFor, readScenePictures, type ScenePictures } from "../src/pack/place-pick.ts";
import { packPlaceProblems } from "../src/pack/place-records.ts";
import { packWorld, readPack, type PackText, worldPeople } from "../src/pack/read.ts";
import { readFileSync } from "node:fs";
import { textSceneTerms } from "../src/pack/text-scene.ts";

/** One reading as the dump writes it: its value, or that it failed. */
function either(read: () => unknown): unknown {
  try {
    return { ok: read() };
  } catch {
    // The two tables' messages differ; that both failed is what counts.
    return { error: true };
  }
}

/** A value with every object turned into its entries, so key order counts in a comparison. */
function ordered(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(ordered);
  if (value !== null && typeof value === "object") return Object.entries(value).map(([k, v]) => [k, ordered(v)]);
  return value;
}

/**
 * The NPCs with their keys sorted: `withPeople` spreads a record's names over the entry, so in TS
 * a filled-in name comes after the entry's own keys. Nothing writes the parsed skeleton out (the
 * prompt carries the file's own text), so only here does that order show.
 */
function npcsSorted(dump: Record<string, unknown>): Record<string, unknown> {
  const adventure = (dump.read as { ok?: { adventure?: { npcs?: Array<Record<string, unknown>> } } }).ok?.adventure;
  if (adventure?.npcs) adventure.npcs = adventure.npcs.map((npc) => Object.fromEntries(Object.entries(npc).sort(([a], [b]) => (a < b ? -1 : 1))));
  return dump;
}

/** Every set of facts a pick is tried under, as `crates/xtask/src/pack.rs` makes them. */
function picks(scene: ScenePictures): Array<[string, string | null]> {
  const flags = scene.pictures.flatMap((p) => (p.when ? [p.when] : []));
  const present = Object.keys(scene.people);
  const people = scene.pictures.flatMap((p) => p.people);
  const out: Array<[string, string | null]> = [];
  for (const daylight of ["day", "night"] as const) {
    for (const allFlags of [false, true]) {
      for (const everyone of [false, true]) {
        const facts = { daylight, flags: allFlags ? flags : [], present: everyone ? present : [], people: everyone ? people : [] };
        const name = daylight === "day" ? "Day" : "Night";
        out.push([`${scene.id} ${name} flags=${allFlags} everyone=${everyone}`, pickPicture(scene, facts)?.art ?? null]);
      }
    }
  }
  return out;
}

/** The pack's places, in the dump's shape. */
function placesOf(dir: string, pack: PackText): unknown {
  const adventure = pack.adventure;
  const world = packWorld(dir, adventure);
  const people = new Set(worldPeople(dir, adventure).keys());
  const scenes = adventure.scenes.map((s) => {
    const text = pack.textScenes.get(s.id);
    return text ? { ...s, bare: { ...(text.header.enter ? { enter: text.header.enter } : {}), checks: text.header.checks } } : s;
  });
  const en = readScenePictures(dir, adventure, "en");
  const ru = readScenePictures(dir, adventure, "ru");
  const chapterPlaces: Array<[string, string | null]> = [];
  const drawings: Array<[string, unknown]> = [];
  const book = packChapter(dir, adventure);
  if (book && world) {
    const ids = (JSON.parse(readFileSync(path.join(world, "map.json"), "utf8")) as { places: Array<{ id: string }> }).places.map((p) => p.id);
    for (const inside of [...Object.keys(book.places), "nowhere"]) chapterPlaces.push([`in ${inside}`, chapterPlace(book, inside, undefined) ?? null]);
    for (const place of ids) chapterPlaces.push([`at ${place}`, chapterPlace(book, undefined, { kind: "at", place }) ?? null]);
    for (const road of book.roads) {
      for (const cameFrom of [road.from, road.to]) {
        chapterPlaces.push([`road ${road.id} from ${cameFrom}`, chapterPlace(book, undefined, { kind: "on_road", road: road.id, came_from: cameFrom, miles_left: 1 }) ?? null]);
      }
    }
    const entries = Object.values(book.places).flat();
    const met = entries.flatMap((e) => e.met ?? []);
    const deeds = entries.flatMap((e) => e.deeds ?? []);
    for (const place of Object.keys(book.places)) {
      for (let i = 0; i < 8; i++) {
        const [m, d, o] = [(i & 1) === 1, (i & 2) === 2, (i & 4) === 4];
        const facts = { met: new Set(m ? met : []), deeds: d ? deeds : [], opened: new Set(o ? [place] : []) };
        drawings.push([`${place} met=${m} deeds=${d} opened=${o}`, chapterDrawing(book, place, facts) ?? null]);
      }
    }
  }
  return {
    problems: packPlaceProblems(dir, world, scenes, people),
    picturesEn: [...en],
    picturesRu: [...ru],
    picks: [...en.values()].flatMap(picks),
    plans: [...en.values()].flatMap((s) =>
      (["day", "night"] as const).map((d) => {
        const plan = plansFor(s, d);
        return [`${s.id} ${d === "day" ? "Day" : "Night"}`, plan ? [plan.art, plan.frame_ft] : null];
      }),
    ),
    chapterPlaces,
    drawings,
  };
}

/** What the TS table reads of one pack, in the dump's shape. */
function tsDump(dir: string): unknown {
  return {
    pack: path.basename(dir),
    read: either(() => {
      const pack = readPack(dir);
      return {
        adventure: pack.adventure,
        text: pack.text,
        textScenes: Object.fromEntries(pack.textScenes),
        placeNames: pack.placeNames ?? [],
        russianNames: russianNames(pack.adventure),
        russianNamesForPlayers: russianNames(pack.adventure, { npcs: false }),
        termsEn: Object.fromEntries(textSceneTerms(pack, "en")),
        termsRu: Object.fromEntries(textSceneTerms(pack, "ru")),
      };
    }),
    campaign: either(() => readCampaign(dir) ?? null),
    knownPlaceNames: either(() => knownPlaceNames(dir)),
    worldSeatNames: either(() => [...worldSeatNames(dir)]),
    seatCards: either(() => [...seatCards(dir)].map(([id, card]) => [id, card.text_ru ?? null, Object.entries(card.choices).map(([c, text]) => [c, text ?? null])])),
    goodsWithoutRu: either(() => goodsWithoutRu(dir)),
    rosterProblems: either(() => rosterProblems(dir)),
    places: either(() => placesOf(dir, readPack(dir))),
  };
}

function rustDump(packs: string[]): Array<Record<string, unknown>> {
  const args = ["pack", "dump", ...packs];
  const binary = process.env.NAT20_XTASK;
  const run = binary
    ? spawnSync(binary, args, { cwd: REPO, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 })
    : spawnSync("cargo", ["run", "--quiet", "-p", "xtask", "--", ...args], { cwd: REPO, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  assert.equal(run.status, 0, `xtask pack dump failed: ${run.error?.message ?? run.stderr}`);
  return JSON.parse(run.stdout) as Array<Record<string, unknown>>;
}

test("the Rust table reads every pack in scenarios/ as the TS table does", () => {
  const packs = repoPacks();
  const rust = rustDump(packs);
  assert.equal(rust.length, packs.length);
  for (const [i, dir] of packs.entries()) {
    // JSON both ways: a number is a number, whatever form it was written in.
    const ts = npcsSorted(JSON.parse(JSON.stringify(tsDump(dir))) as Record<string, unknown>);
    const mine = npcsSorted(rust[i]!);
    for (const key of Object.keys(ts)) {
      const theirs = (mine[key] as { error?: unknown } | undefined)?.error !== undefined ? { error: true } : mine[key];
      assert.deepEqual(ordered(theirs), ordered(ts[key]), `${path.basename(dir)}: ${key}`);
    }
  }
});
