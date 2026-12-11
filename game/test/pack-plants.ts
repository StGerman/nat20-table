// The mistakes the pack check must catch, each planted in a copy of The Silent Mill (MAP-4):
// `pack-check.test.ts` holds the TS check to them, `pack-check-parity.test.ts` holds the Rust check
// to the TS one on each (CON-52).
import { cpSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { REPO } from "../src/engine.ts";
import type { Adventure } from "../src/pack/adventure.ts";

const MILL = path.join(REPO, "scenarios/the_silent_mill");

export function readJson(file: string) {
  return JSON.parse(readFileSync(file, "utf8"));
}

/** A copy of The Silent Mill, laid out as in the repo so its shared lore resolves, with `edit` applied. */
export function planted(edit: (skeleton: Adventure, pack: string) => void): { pack: string; close(): void } {
  const root = mkdtempSync(path.join(tmpdir(), "pack-check-"));
  const pack = path.join(root, "scenarios/the_silent_mill");
  cpSync(MILL, pack, { recursive: true });
  cpSync(path.join(REPO, "lore"), path.join(root, "lore"), { recursive: true });
  const skeleton = readJson(path.join(pack, "adventure.json")) as Adventure;
  edit(skeleton, pack);
  writeFileSync(path.join(pack, "adventure.json"), JSON.stringify(skeleton, null, 4));
  return { pack, close: () => rmSync(root, { recursive: true, force: true }) };
}


/** The Mill as a living-world pack on the Wend map (MAP-7): its skeleton moved to campaign.json with a world block. */
export function campaignMill(world: Record<string, unknown>, edit: (skeleton: Adventure) => void = () => undefined): { pack: string; close(): void } {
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

export const WEND = {
  map: "wend",
  start: "wendford",
  hour: 8,
  road_scene: "s2_mill_road",
  scenes: { wendford: "s1_village_green" },
  route: ["wendford", "wendmouth"],
  caravan: { owner: "npc:merchant", wagons: [] },
};

/** Each plant: its name, the edit, and a piece of the problem the check must report. */
export const PLANTS: [string, (skeleton: Adventure, pack: string) => void, string][] = [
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

