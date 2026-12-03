// The pack check (M6 step 8, TASKS.md MAP-4, decision 0031): every pack in the repository passes,
// the published schema is current, and each kind of mistake a pack can make is caught. Needs
// `cargo build -p nat20-api-server`.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { GameEngine, REPO } from "../src/engine.ts";
import { type Adventure, SCHEMA_FILE, schemaText } from "../src/pack/adventure.ts";
import { checkPack, repoPacks } from "../src/pack/check.ts";
import { writePackPlaces } from "../src/pack/place-records.ts";
import { readSkeleton, skeletonFile } from "../src/pack/read.ts";
import { peopleBook } from "../src/pack/campaign.ts";
import { SeatNames } from "../src/table/seat-lines.ts";
import { peopleOf } from "../src/ui/people.ts";

const MILL = path.join(REPO, "scenarios/the_silent_mill");

function readJson(file: string) {
  return JSON.parse(readFileSync(file, "utf8"));
}

/** A copy of The Silent Mill, laid out as in the repo so its shared lore resolves, with `edit` applied. */
function planted(edit: (skeleton: Adventure, pack: string) => void): { pack: string; close(): void } {
  const root = mkdtempSync(path.join(tmpdir(), "pack-check-"));
  const pack = path.join(root, "scenarios/the_silent_mill");
  cpSync(MILL, pack, { recursive: true });
  cpSync(path.join(REPO, "lore"), path.join(root, "lore"), { recursive: true });
  const skeleton = readJson(path.join(pack, "adventure.json")) as Adventure;
  edit(skeleton, pack);
  writeFileSync(path.join(pack, "adventure.json"), JSON.stringify(skeleton, null, 4));
  return { pack, close: () => rmSync(root, { recursive: true, force: true }) };
}

test("every pack in scenarios/ passes the pack check and loads every scene", async () => {
  const packs = repoPacks();
  assert.ok(packs.includes(MILL));
  for (const pack of packs) {
    const report = await checkPack(pack);
    assert.deepEqual(report.problems, [], pack);
    const skeleton = readJson(skeletonFile(pack)) as Adventure;
    assert.deepEqual(report.loaded, skeleton.scenes.map((s) => s.id));
    // The deck's warnings are listed and never fail the check (MAP-11): The Silent Mill has no deck,
    // and names two pictures of places that are not drawn yet (CON-26).
    if (pack === MILL) assert.deepEqual(report.warnings, ["plates/mill-road.jpg (The mill road) is not drawn yet", "plates/mill-yard.jpg (The mill yard) is not drawn yet"]);
    else assert.ok(report.warnings.every((w) => /two or more are recommended$|names no custom it keeps or breaks$/.test(w)), report.warnings.join("\n"));
  }
});

/** The Mill as a living-world pack on the Wend map (MAP-7): its skeleton moved to campaign.json with a world block. */
function campaignMill(world: Record<string, unknown>, edit: (skeleton: Adventure) => void = () => undefined): { pack: string; close(): void } {
  return planted((skeleton, pack) => {
    // A road pack carries its titles in Russian too (MAP-19).
    for (const scene of skeleton.scenes) scene.title_ru = `сцена ${scene.id}`;
    edit(skeleton);
    // The Wend place NPCs stand by the wagon: every scene a place loads has that anchor, here a spot of the scene's own (MAP-39).
    for (const scene of ["s1_village_green", "s2_mill_road"]) {
      const spot = { id: "by_the_wagon", name: "by the wagon", position_ft: { x_ft: -10, y_ft: -10, z_ft: 0 } };
      const entry = skeleton.scenes.find((s) => s.id === scene)!;
      (entry.spots ??= []).push(spot);
      const file = path.join(pack, "scenes", `${scene}.json`);
      const json = readJson(file);
      json.anchors.push(spot);
      writeFileSync(file, JSON.stringify(json, null, 4));
    }
    // The Mill's own site (ENG-44) belongs to the pack with no campaign; a campaign names its world instead.
    const { site: _site, ...campaign } = skeleton;
    writeFileSync(path.join(pack, "campaign.json"), JSON.stringify({ ...campaign, day_limit: 3, world }, null, 4));
  });
}

const WEND = {
  map: "wend",
  start: "wendford",
  hour: 8,
  road_scene: "s2_mill_road",
  scenes: { wendford: "s1_village_green" },
  route: ["wendford", "wendmouth"],
  caravan: { owner: "npc:merchant", wagons: [] },
};

test("a living-world pack's skeleton is its campaign.json: no exits needed, and the engine starts its campaign", async () => {
  const good = campaignMill(WEND, (s) => {
    for (const scene of s.scenes) scene.exits = [];
  });
  try {
    assert.equal(path.basename(skeletonFile(good.pack)), "campaign.json");
    const report = await checkPack(good.pack);
    assert.deepEqual(report.problems, []);
  } finally {
    good.close();
  }
  // The engine's deck warnings reach the report (MAP-11): a route that stays in Wendford meets no fight.
  const short = campaignMill({ ...WEND, route: ["wendford"] }, (s) => {
    for (const scene of s.scenes) scene.exits = [];
  });
  try {
    const report = await checkPack(short.pack);
    assert.deepEqual(report.problems, []);
    assert.ok(report.warnings.includes("the route wendford meets 0 cards that can come to a fight; two or more are recommended"), report.warnings.join("\n"));
  } finally {
    short.close();
  }
  const bad = campaignMill({ ...WEND, start: "the_moon" });
  try {
    const report = await checkPack(bad.pack);
    assert.ok(report.problems.some((p) => p.startsWith("the engine refused the campaign: ")), report.problems.join("; "));
  } finally {
    bad.close();
  }
  // Every card a road pack can draw reads in Russian too (MAP-19): a pack card without `text_ru` is a problem.
  const english = campaignMill(WEND, (s) => {
    for (const scene of s.scenes) scene.exits = [];
  });
  try {
    const deck = readJson(path.join(REPO, "scenarios/fair_in_wend/deck/odda.json"));
    delete deck.cards[0].text_ru;
    delete deck.cards[0].choices[0].text_ru;
    mkdirSync(path.join(english.pack, "deck"));
    writeFileSync(path.join(english.pack, "deck", "odda.json"), JSON.stringify(deck, null, 4));
    const skeleton = readJson(path.join(english.pack, "campaign.json"));
    delete skeleton.title_ru;
    delete skeleton.scenes[0].title_ru;
    writeFileSync(path.join(english.pack, "campaign.json"), JSON.stringify(skeleton, null, 4));
    const report = await checkPack(english.pack);
    assert.ok(report.problems.includes("no title_ru"), report.problems.join("; "));
    assert.ok(report.problems.includes(`scene ${skeleton.scenes[0].id}: no title_ru`), report.problems.join("; "));
    assert.ok(report.problems.includes(`card ${deck.cards[0].id}: no text_ru`), report.problems.join("; "));
    assert.ok(report.problems.includes(`card ${deck.cards[0].id}, choice ${deck.cards[0].choices[0].id}: no text_ru`), report.problems.join("; "));
  } finally {
    english.close();
  }
  const misplaced = planted((s) => Object.assign(s, { day_limit: 3 }));
  try {
    const report = await checkPack(misplaced.pack);
    assert.ok(report.problems.includes("world and day_limit belong in campaign.json, not adventure.json"), report.problems.join("; "));
  } finally {
    misplaced.close();
  }
});

test("the published schema is generated from the skeleton's type", () => {
  assert.equal(readFileSync(SCHEMA_FILE, "utf8"), schemaText(), "run `npm run pack:schema` and commit the result");
});

const PLANTS: [string, (skeleton: Adventure, pack: string) => void, string][] = [
  ["an unread format_version", (s) => (s.format_version = 3), "format_version 3 is not one this game reads"],
  ["stat_blocks in format 1", (s) => (s.stat_blocks = [{ id: "road_wolf", monster: "wolf", side: "hostile" }]), "stat_blocks needs format_version 2"],
  [
    "a stat block the engine doesn't have",
    (s) => {
      s.format_version = 2;
      s.stat_blocks = [{ id: "road_beast", monster: "no_such_beast", side: "hostile" }];
    },
    "stat_blocks road_beast: the engine refused it",
  ],
  [
    "an item no creature can carry",
    (s) => {
      s.format_version = 2;
      s.stat_blocks = [{ id: "road_wolf", monster: "wolf", side: "hostile", carries: { items: [{ item: "bag_of_holding", quantity: 1 }] } }];
    },
    "stat_blocks road_wolf: the engine refused it",
  ],
  [
    "a name the engine refuses to show",
    (s) => {
      s.format_version = 2;
      s.stat_blocks = [{ id: "road_wolf", monster: "wolf", side: "hostile", name: "Grey\nWolf" }];
    },
    "stat_blocks road_wolf: the engine refused it",
  ],
  [
    "an NPC naming a stat block entry the list doesn't have",
    (s) => {
      s.format_version = 2;
      s.npcs[0].stat_block = "town_guard";
    },
    "npc osric_hale names stat block entry town_guard, which stat_blocks doesn't list",
  ],
  [
    "a stat_blocks entry listed twice",
    (s) => {
      s.format_version = 2;
      s.stat_blocks = [
        { id: "road_wolf", monster: "wolf", side: "hostile" },
        { id: "road_wolf", monster: "wolf", side: "hostile" },
      ];
    },
    "stat block entry road_wolf is listed twice",
  ],
  ["a field the schema doesn't have", (s) => ((s.scenes[0] as Record<string, unknown>).music = "a fiddle"), "adventure.json scenes.0"],
  ["a missing card", (_, pack) => rmSync(path.join(pack, "cards/maren.md")), "cards/maren.md is named but missing"],
  ["an AI seat without a card", (s) => delete s.party[2].card, "party maren has an AI seat and no card"],
  ["prose outside the pack", (s) => (s.scenes[0].prose = "../../lore/the_wend_valley.md"), "is outside the pack"],
  [
    "a card that links outside the pack",
    (_, pack) => {
      rmSync(path.join(pack, "cards/maren.md"));
      symlinkSync(path.join(pack, "../../lore/the_wend_valley.md"), path.join(pack, "cards/maren.md"));
    },
    "cards/maren.md links outside the pack",
  ],
  ["a folder named as a card", (s) => (s.party[2].card = "cards"), "cards can't be read as a file: EISDIR"],
  [
    "a card without one of its sections",
    (_, pack) => {
      const file = path.join(pack, "cards/bren.md");
      writeFileSync(file, readFileSync(file, "utf8").replace("## Talk and silence", "**Talk and silence.**"));
    },
    'cards/bren.md has no "## Talk and silence" section',
  ],
  [
    "a file named scenes",
    (_, pack) => {
      rmSync(path.join(pack, "scenes"), { recursive: true });
      writeFileSync(path.join(pack, "scenes"), "");
    },
    "scenes can't be read as a folder: ENOTDIR",
  ],
  ["a check the scene file doesn't declare", (s) => (s.scenes[0].checks[0].check = "reeve_bribe"), "names check reeve_bribe"],
  ["an encounter the scene file doesn't declare", (s) => (s.scenes[2].encounters[0].encounter = "yard_brawl"), "names encounter yard_brawl"],
  ["an exit to an unlisted scene", (s) => (s.scenes[0].exits[0].to = "s9_nowhere"), "exits to s9_nowhere"],
  ["a scene with no exit before the last", (s) => (s.scenes[1].exits = []), "scene s2_mill_road has no exit"],
  ["an NPC linked to a creature the scene doesn't place", (s) => (s.npcs[3].creatures![0].handle = "goblin_9"), "names goblin_9, which scene s3_mill_yard doesn't place"],
  ["a glyph for a kind no scene places", (s) => (s.glyphs = { ...s.glyphs, "Goblin Warior": "👺" }), "glyphs Goblin Warior: no party handle, and no creature kind a scene places"],
  ["a glyph that is two glyphs", (s) => (s.glyphs = { ...s.glyphs, bren: "🪖🪓" }), "glyphs bren: \"🪖🪓\" is not one glyph"],
  ["a scene listing an unknown NPC", (s) => s.scenes[0].npcs.push("abel"), "lists npc abel"],
  ["an NPC listed twice", (s) => s.npcs.push(s.npcs[0]), "npc osric_hale is listed twice"],
  [
    "a scene file in no scene",
    (_, pack) => cpSync(path.join(pack, "scenes/s6_wrap_up.json"), path.join(pack, "scenes/s7_epilogue.json")),
    "scenes/s7_epilogue.json is in no scene of the skeleton",
  ],
  ["a scene without its file", (_, pack) => rmSync(path.join(pack, "scenes/s6_wrap_up.json")), "scene s6_wrap_up has no scenes/s6_wrap_up.json"],
  [
    "a party member the first scene doesn't place",
    (s) => s.party.push({ handle: "pip", seat: "ai", card: "cards/ilsa.md" }),
    "the first scene doesn't place party member pip",
  ],
  [
    "a scene file the engine refuses",
    (_, pack) => {
      const file = path.join(pack, "scenes/s4_captured_goblin.json");
      const scene = readJson(file);
      scene.party_start[0] = "the_moon";
      writeFileSync(file, JSON.stringify(scene));
    },
    "the engine refused scene s4_captured_goblin",
  ],
];

for (const [name, edit, expected] of PLANTS) {
  test(`the pack check catches ${name}`, async () => {
    const { pack, close } = planted(edit);
    try {
      const report = await checkPack(pack);
      assert.ok(
        report.problems.some((p) => p.includes(expected)),
        `expected a problem with "${expected}", got ${JSON.stringify(report.problems)}`,
      );
    } finally {
      close();
    }
  });
}

test("a format 2 pack with a creature list passes, and its creatures load beside the party", async () => {
  const { pack, close } = planted((s) => {
    s.format_version = 2;
    s.stat_blocks = [
      { id: "road_wolf", monster: "wolf", side: "hostile", name: "Grey wolf", carries: { coins: { sp: 2 } } },
      { id: "town_guard", monster: "guard", side: "hostile", carries: { coins: { sp: 5 } } },
    ];
    s.npcs[0].stat_block = "town_guard";
  });
  try {
    const report = await checkPack(pack);
    assert.deepEqual(report.problems, []);
  } finally {
    close();
  }
});

test("the pack:check command prints each problem and exits 1", () => {
  const { pack, close } = planted((s) => (s.format_version = 3));
  try {
    const cli = path.join(REPO, "game/src/pack/cli.ts");
    const run = spawnSync(process.execPath, ["--experimental-strip-types", "--no-warnings", cli, "check", pack], { encoding: "utf8" });
    assert.equal(run.status, 1, run.stderr);
    assert.match(run.stdout, /1 problem\(s\)\n {2}- format_version 3 is not one this game reads/);
  } finally {
    close();
  }
});

test("on a Wend campaign, the reeve the green places is met, keeps the pack's forms, and a later scene leaves him out once he is dead to the world", async () => {
  const mill = campaignMill(WEND, (s) => {
    for (const scene of s.scenes) scene.exits = [];
  });
  const runDir = mkdtempSync(path.join(tmpdir(), "mill-"));
  const engine = await GameEngine.start({ pack: mill.pack, runDir, seed: 1 });
  try {
    assert.ok((await engine.request("dm", { cmd: "load_scene", scene_id: "s1_village_green" })).ok);
    const started = await engine.request("dm", { cmd: "start_campaign", party: ["bren", "torva", "maren", "ilsa"] });
    assert.ok(started.ok, started.error?.message);
    const seen = await engine.request("bren", { cmd: "get_state" });
    assert.ok(seen.result?.cmd === "get_state" && seen.result.state.view === "player");
    const state = seen.result.state;
    const reeve = (state.world?.npcs ?? []).find((n) => n.id === "osric_hale");
    assert.ok(reeve, "the world's reeve is one the party has met");
    assert.equal(state.others.filter((c) => c.handle === "osric_hale").length, 1, "placed once, by the scene");
    const adventure = JSON.parse(readFileSync(skeletonFile(mill.pack), "utf8")) as Adventure;
    const names = new SeatNames("ru", new Map([["osric_hale", "Осрик Хейл"]]), peopleBook(mill.pack, adventure.party, adventure.npcs));
    const person = peopleOf(state, names).find((p) => p.id === "osric_hale");
    assert.ok(person?.forms.includes("старосте"), "the pack's forms join the world's");
    assert.equal(peopleOf(state, names).filter((p) => p.id === "osric_hale").length, 1);
    const saved = await engine.request("dm", { cmd: "save_roster" });
    assert.ok(saved.result?.cmd === "save_roster");
    // The next contract, on a world where the reeve has since died.
    const roster = saved.result.roster;
    const world = roster.world as unknown as { state: { contract?: unknown; memory: { npcs: Record<string, { alive: boolean }> } } };
    delete world.state.contract;
    (world.state.memory as { left_at?: string }).left_at = "wendford";
    delete (roster as { contract_start?: unknown }).contract_start;
    world.state.memory.npcs.osric_hale!.alive = false;
    const next = await GameEngine.start({ pack: mill.pack, runDir, seed: 1, roster });
    try {
      const loaded = await next.request("dm", { cmd: "load_scene", scene_id: "s1_village_green" });
      assert.ok(loaded.ok, loaded.error?.message);
      const again = await next.request("dm", { cmd: "start_campaign", party: ["bren", "torva", "maren", "ilsa"] });
      assert.ok(again.ok, again.error?.message);
      // The wrap-up, later in the contract: the reeve the world knows dead is not at his porch.
      const wrap = await next.request("dm", { cmd: "load_scene", scene_id: "s6_wrap_up", party: ["bren", "torva", "maren", "ilsa"] });
      assert.ok(wrap.ok, wrap.error?.message);
      const dm = await next.request("dm", { cmd: "get_state" });
      assert.ok(dm.result?.cmd === "get_state" && dm.result.state.view === "dm");
      const here = dm.result.state.creatures.map((c) => c.handle);
      assert.ok(!here.includes("osric_hale"), "the dead reeve is not placed");
      assert.ok(here.includes("bertil_pell"));
    } finally {
      next.close();
    }
  } finally {
    engine.close();
    rmSync(runDir, { recursive: true });
    mill.close();
  }
});

test("a Mill person comes from the world's record: names joined, an unknown person and a name beside a person refused, a missing portrait caught (MAP-38)", async () => {
  const resolved = readSkeleton(MILL);
  const reeve = resolved.npcs.find((n) => n.id === "osric_hale")!;
  assert.equal(reeve.name, "Osric Hale, the reeve");
  assert.ok(reeve.names?.includes("Осрика") && reeve.names.includes("старосте"), "the record's forms, then the pack's titles");
  assert.equal(resolved.npcs.find((n) => n.id === "gritch")?.name_ru, "Гритч, вожак Крапивного Зуба");

  const unknown = planted((skeleton) => {
    skeleton.npcs.push({ id: "nobody", person: "nobody", prose: "prose/npcs/gritch.md" } as never);
  });
  try {
    const report = await checkPack(unknown.pack);
    assert.ok(report.problems.some((p) => /person nobody, whom the world's people file doesn't record/.test(p)), report.problems.join("\n"));
  } finally {
    unknown.close();
  }

  const twice = planted((skeleton) => {
    skeleton.npcs[0]!.name = "Osric";
  });
  try {
    const report = await checkPack(twice.pack);
    assert.ok(report.problems.some((p) => /takes its name and name_ru from the record/.test(p)), report.problems.join("\n"));
  } finally {
    twice.close();
  }

  // The pack carries its own copy of the world, one face short.
  const faceless = planted((_skeleton, pack) => {
    cpSync(path.join(REPO, "worlds/wend"), path.join(pack, "worlds/wend"), { recursive: true });
    rmSync(path.join(pack, "worlds/wend/portraits/gritch.jpg"));
  });
  try {
    const report = await checkPack(faceless.pack);
    assert.ok(report.problems.includes("person gritch's portrait portraits/gritch.jpg is missing"), report.problems.join("\n"));
  } finally {
    faceless.close();
  }

  // A portrait outside the folder, and a people file that does not parse, are reported, not thrown.
  const outside = planted((_skeleton, pack) => {
    cpSync(path.join(REPO, "worlds/wend"), path.join(pack, "worlds/wend"), { recursive: true });
    const file = path.join(pack, "worlds/wend/npcs.json");
    writeFileSync(file, readFileSync(file, "utf8").replace('"portrait": "gritch.jpg"', '"portrait": "../map.json"'));
  });
  try {
    const report = await checkPack(outside.pack);
    assert.ok(report.problems.includes('person gritch\'s portrait "../map.json" is not a plain .jpg file name'), report.problems.join("\n"));
  } finally {
    outside.close();
  }
  const broken = planted((_skeleton, pack) => {
    cpSync(path.join(REPO, "worlds/wend"), path.join(pack, "worlds/wend"), { recursive: true });
    writeFileSync(path.join(pack, "worlds/wend/npcs.json"), '{"npcs": [],}');
  });
  try {
    const report = await checkPack(broken.pack);
    assert.ok(report.problems.some((p) => p.startsWith("the world's people file does not read")), report.problems.join("\n"));
  } finally {
    broken.close();
  }
});

test("a scene's anchors come from its place record: a stale file, an unknown anchor, a door to nowhere and a spot on a prop are caught (MAP-39)", async () => {
  const withWorld = (edit: (pack: string, skeleton: Adventure) => void) =>
    planted((skeleton, pack) => {
      cpSync(path.join(REPO, "worlds/wend"), path.join(pack, "worlds/wend"), { recursive: true });
      edit(pack, skeleton);
    });
  const cases: Array<[string, (pack: string, skeleton: Adventure) => void, RegExp]> = [
    [
      "stale",
      (pack) => {
        const file = path.join(pack, "worlds/wend/places/mill_yard.json");
        writeFileSync(file, readFileSync(file, "utf8").replace('"x_ft": 15.0', '"x_ft": 16.0'));
      },
      /scenes\/s3_mill_yard\.json: its anchors are not the ones place mill_yard gives: run npm run pack:places/,
    ],
    ["unknown", (_pack, skeleton) => void skeleton.scenes[1]!.anchors_used.push({ anchor: "no_such_thing" }), /scene s2_mill_road uses anchor no_such_thing, which place mill_road doesn't have/],
    [
      "door",
      (pack) => {
        const file = path.join(pack, "worlds/wend/places/mill_cellar.json");
        writeFileSync(file, readFileSync(file, "utf8").replace('"leads_to": "mill_storeroom"', '"leads_to": "the_moon"'));
      },
      /leads to the_moon, which is no place/,
    ],
    [
      "spot",
      (_pack, skeleton) => void (skeleton.scenes[2]!.spots ??= []).push({ id: "by_the_trough", name: "by the trough", position_ft: { x_ft: 16, y_ft: 21, z_ft: 0 } }),
      /scene s3_mill_yard: spot by_the_trough starts within 5 ft of water_trough/,
    ],
    [
      "inside a long prop",
      (_pack, skeleton) => void (skeleton.scenes[2]!.spots ??= []).push({ id: "on_the_wheel", name: "on the wheel", position_ft: { x_ft: -40, y_ft: 51, z_ft: 0 } }),
      /scene s3_mill_yard: spot on_the_wheel starts within 5 ft of mill_wheel/,
    ],
  ];
  for (const [what, edit, expected] of cases) {
    const pack = withWorld(edit);
    try {
      const report = await checkPack(pack.pack);
      assert.ok(report.problems.some((p) => expected.test(p)), `${what}: ${report.problems.join("\n")}`);
    } finally {
      pack.close();
    }
  }
});

test("pack:places refuses a bad place record and an unknown place, writing nothing (MAP-39)", () => {
  const root = mkdtempSync(path.join(tmpdir(), "pack-places-"));
  try {
    const world = path.join(root, "world");
    cpSync(path.join(REPO, "worlds/wend"), world, { recursive: true });
    const file = path.join(world, "places/mill_yard.json");
    writeFileSync(file, readFileSync(file, "utf8").replace('"height_ft": 15.0', '"height": 15.0'));
    assert.throws(() => writePackPlaces(MILL, world, [{ id: "s3_mill_yard", place: "mill_yard", anchors_used: [], spots: [] }]), /places\/mill_yard\.json/);
    cpSync(path.join(REPO, "worlds/wend/places/mill_yard.json"), file);
    assert.throws(() => writePackPlaces(MILL, world, [{ id: "s3_mill_yard", place: "mill_yrad", anchors_used: [], spots: [] }]), /names place mill_yrad/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
