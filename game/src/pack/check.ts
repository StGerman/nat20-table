// The pack check (M6 spec §4, decision 0031, TASKS.md MAP-4): what can break the game in a scenario
// pack is caught before anyone plays it. CI runs it on every pack in `scenarios/`; anyone can run
// it on a pack anywhere with `npm run pack:check -- <pack>`.
import { existsSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { GameEngine, REPO } from "../engine.ts";
import { Adventure, CARD_SECTIONS, FORMAT_VERSIONS, STAT_BLOCKS_SINCE } from "./adventure.ts";
import { goodsWithoutRu, readCampaign, rosterProblems, seatCards, worldDir } from "./campaign.ts";
import { packWorld, type PersonRecord, skeletonFile, withPeople, worldPeople } from "./read.ts";
import { packPlaceProblems } from "./place-records.ts";
import { expandTextScenes } from "./text-scene.ts";
import { textSceneProblems } from "./text-scene-check.ts";
import { checkPlaces } from "./places.ts";

/** Every pack in the repository: each folder of `scenarios/`. */
export function repoPacks(): string[] {
  const scenarios = path.join(REPO, "scenarios");
  return readdirSync(scenarios, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => path.join(scenarios, entry.name))
    .sort();
}

interface PackReport {
  pack: string;
  title?: string;
  /** Scenes the engine loaded, in order. */
  loaded: string[];
  problems: string[];
  /** What the engine warns of and never refuses (MAP-11): a deck's `deck: ` lines, such as a route with few fight cards. */
  warnings: string[];
}

/** The ids a scene file declares, read as plain JSON: the engine checks the rest when it loads. */
interface SceneIds {
  checks: Set<string>;
  encounters: Set<string>;
  /** Its creatures and its spawns' creatures. */
  creatures: Map<string, string>;
  /** The stat block id of each creature it places or spawns, by handle. */
  monsters: Map<string, string>;
  /** The person of the story each creature is, by handle, where it names one (API-57). */
  npcs: Map<string, string>;
  partyStarts: number;
}

function sceneIds(file: string): SceneIds {
  const scene = JSON.parse(readFileSync(file, "utf8"));
  const creatures = new Map<string, string>();
  const monsters = new Map<string, string>();
  const npcs = new Map<string, string>();
  for (const c of [...(scene.creatures ?? []), ...(scene.spawns ?? []).flatMap((s: { creatures?: unknown[] }) => s.creatures ?? [])]) {
    creatures.set(c.handle, c.side);
    if (typeof c.monster === "string") monsters.set(c.handle, c.monster);
    if (typeof c.npc === "string") npcs.set(c.handle, c.npc);
  }
  return {
    checks: new Set((scene.checks ?? []).map((c: { id: string }) => c.id)),
    encounters: new Set((scene.encounters ?? []).map((e: { id: string }) => e.id)),
    creatures,
    monsters,
    npcs,
    partyStarts: (scene.party_start ?? []).length,
  };
}

function duplicates(ids: string[]): string[] {
  return [...new Set(ids.filter((id, i) => ids.indexOf(id) !== i))];
}

/**
 * Checks the pack in `dir`: the skeleton against its schema and `format_version`, every file it
 * names, every id it names against the pack's scene files, and then that the engine loads every
 * scene in order with the party carried in.
 */
export async function checkPack(dir: string, options: { binary?: string; pregens?: string } = {}): Promise<PackReport> {
  const report: PackReport = { pack: dir, loaded: [], problems: [], warnings: [] };
  const problem = (text: string) => report.problems.push(text);
  const skeleton = skeletonFile(dir);
  const name = path.basename(skeleton);
  if (!existsSync(skeleton)) {
    problem("no adventure.json or campaign.json");
    return report;
  }
  let raw: unknown;
  try {
    raw = JSON.parse(readFileSync(skeleton, "utf8"));
  } catch (error) {
    problem(`${name} is not JSON: ${(error as Error).message}`);
    return report;
  }
  // A scene listed by its id alone is text (MAP-45): its entry is filled in from its header.
  const expanded = expandTextScenes(dir, raw);
  for (const text of expanded.problems) problem(text);
  if (expanded.problems.length > 0) return report;
  const textScenes = expanded.scenes;
  const parsed = Adventure.safeParse(expanded.raw);
  if (!parsed.success) {
    for (const issue of parsed.error.issues) problem(`${name} ${issue.path.join(".") || "(root)"}: ${issue.message}`);
    return report;
  }
  let adventure: Adventure;
  let people: Map<string, PersonRecord>;
  try {
    people = worldPeople(dir, parsed.data);
    adventure = withPeople(dir, parsed.data);
  } catch (error) {
    problem(`the world's people file does not read: ${(error as Error).message}`);
    return report;
  }
  report.title = adventure.title;
  // A living-world pack (MAP-7): its world lives in campaign.json, and its scenes are joined by the road.
  const campaign = name === "campaign.json";
  if (campaign && !adventure.world) problem("campaign.json has no world block");
  if (!campaign && (adventure.world || adventure.day_limit)) problem("world and day_limit belong in campaign.json, not adventure.json");
  // A pack with no campaign joins a world at its site (ENG-44): the place is on the map, and its
  // pack_slot is this pack's, so no other pack's place is borrowed.
  if (campaign && adventure.site) problem("site belongs in adventure.json; a campaign names its world in its world block");
  if (!campaign && adventure.site) {
    const { map, place } = adventure.site;
    const mapFile = path.join(worldDir(dir, map), "map.json");
    if (!existsSync(mapFile)) problem(`site: there is no world map ${map}`);
    else {
      let places: Array<{ id: string; pack_slot?: string }> | undefined;
      try {
        const read = JSON.parse(readFileSync(mapFile, "utf8")) as { places?: unknown };
        if (Array.isArray(read.places)) places = read.places as Array<{ id: string; pack_slot?: string }>;
        else problem(`site: the world map ${map} has no places list`);
      } catch (error) {
        problem(`site: the world map ${map} does not read: ${(error as Error).message}`);
      }
      if (places) {
        const found = places.find((p) => p?.id === place);
        if (!found) problem(`site: the world map ${map} has no place ${place}`);
        else if (found.pack_slot !== adventure.id) problem(`site: place ${place} has pack_slot ${found.pack_slot ?? "none"}, not ${adventure.id}`);
      }
    }
  }
  if (!(FORMAT_VERSIONS as readonly number[]).includes(adventure.format_version)) {
    problem(`format_version ${adventure.format_version} is not one this game reads (${FORMAT_VERSIONS.join(", ")})`);
    return report;
  }

  if (adventure.stat_blocks.length > 0 && adventure.format_version < STAT_BLOCKS_SINCE) {
    problem(`stat_blocks needs format_version ${STAT_BLOCKS_SINCE} or later`);
  }

  // Every file it names. The pack's own files stay inside it, so the folder can be moved or shared
  // whole; only lore may be shared text outside it.
  const own = [
    ...adventure.prose,
    ...adventure.party.flatMap((p) => (p.card ? [p.card] : [])),
    ...adventure.npcs.map((n) => n.prose),
    ...adventure.scenes.map((s) => s.prose),
  ];
  const outside = (relative: string) => path.isAbsolute(relative) || relative === ".." || relative.startsWith(`..${path.sep}`);
  const root = realpathSync(dir);
  for (const file of own) {
    const full = path.resolve(dir, file);
    if (path.isAbsolute(file) || outside(path.relative(path.resolve(dir), full))) problem(`${file} is outside the pack; only lore may be`);
    // A link inside the pack to a file outside it doesn't travel with the folder either.
    else if (existsSync(full) && outside(path.relative(root, realpathSync(full)))) problem(`${file} links outside the pack; only lore may be`);
  }
  // Each one is read here, as the game reads it: the engine never reads this text.
  for (const file of [...own, ...adventure.lore]) {
    const full = path.resolve(dir, file);
    if (!existsSync(full)) {
      problem(`${file} is named but missing`);
      continue;
    }
    try {
      readFileSync(full, "utf8");
    } catch (error) {
      problem(`${file} can't be read as a file: ${(error as NodeJS.ErrnoException).code ?? (error as Error).message}`);
    }
  }
  for (const member of adventure.party) {
    if (member.seat === "ai" && !member.card) problem(`party ${member.handle} has an AI seat and no card`);
    // Any character may be played by an AI, so every card has every section, the human's too.
    const card = member.card ? path.resolve(dir, member.card) : undefined;
    if (!card || !existsSync(card) || !statSync(card).isFile()) continue;
    const headings = new Set([...readFileSync(card, "utf8").matchAll(/^## +(.+?)\s*$/gm)].map((m) => m[1]));
    for (const section of CARD_SECTIONS) if (!headings.has(section)) problem(`${member.card} has no "## ${section}" section`);
  }

  // A Russian run's one name for a character is one the table's name matcher knows (AGT-38).
  for (const member of adventure.party) {
    if (member.name_ru && !(member.names ?? []).includes(member.name_ru)) problem(`party ${member.handle}: name_ru ${member.name_ru} is not among its names`);
  }

  // A road pack reads in Russian too (MAP-19, decision 0067): every card and choice it can draw,
  // from the world's deck and its own, each good of its world, and its titles.
  if (campaign) {
    const ru = (text: string | undefined) => (text ?? "").trim() !== "";
    try {
      for (const [id, card] of seatCards(dir)) {
        if (!ru(card.text_ru)) problem(`card ${id}: no text_ru`);
        for (const [choice, text] of Object.entries(card.choices)) if (!ru(text)) problem(`card ${id}, choice ${choice}: no text_ru`);
      }
    } catch (error) {
      problem(`a deck file can't be read: ${error instanceof Error ? error.message : String(error)}`);
    }
    for (const id of goodsWithoutRu(dir)) problem(`good ${id}: no name_ru`);
    // Names you can click (MAP-24, rule N2): one person per form, a card names only its cast and tells.
    try {
      for (const text of rosterProblems(dir)) problem(text);
    } catch (error) {
      problem(`the roster or a deck can't be read: ${error instanceof Error ? error.message : String(error)}`);
    }
    if (!ru(adventure.title_ru)) problem("no title_ru");
    for (const scene of adventure.scenes) if (!ru(scene.title_ru)) problem(`scene ${scene.id}: no title_ru`);
  }

  // A turn-order glyph is one grapheme (AGT-67), so it can't push the bar's text around by more than one cell's drift.
  const graphemes = new Intl.Segmenter(undefined, { granularity: "grapheme" });
  for (const [key, glyph] of Object.entries(adventure.glyphs).filter(([key]) => key !== "_comment")) {
    if ([...graphemes.segment(glyph)].length !== 1) problem(`glyphs ${key}: ${JSON.stringify(glyph)} is not one glyph`);
  }

  // Every id it names.
  const sceneIdList = adventure.scenes.map((s) => s.id);
  for (const [what, list] of [
    ["scene", sceneIdList],
    ["npc", adventure.npcs.map((n) => n.id)],
    ["party handle", adventure.party.map((p) => p.handle)],
    ["stat block entry", adventure.stat_blocks.map((s) => s.id)],
  ] as const) {
    for (const id of duplicates([...list])) problem(`${what} ${id} is listed twice`);
  }
  // The world's place records (MAP-39): every scene stands in one, and its file's anchors come from it.
  try {
    const scenes = adventure.scenes.map((s) => {
      const text = textScenes.get(s.id);
      return text ? { ...s, bare: { ...(text.header.enter ? { enter: text.header.enter } : {}), checks: text.header.checks } } : s;
    });
    for (const text of packPlaceProblems(dir, packWorld(dir, adventure), scenes, new Set(people.keys()))) problem(text);
    for (const text of textSceneProblems(dir, adventure, textScenes, packWorld(dir, adventure))) problem(text);
  } catch (error) {
    problem(`the world's places can't be read: ${(error as Error).message}`);
  }
  // What a window shows of each scene's place (CON-26); a picture named and not drawn yet is no fault.
  const places = checkPlaces(dir, sceneIdList);
  for (const text of places.problems) problem(text);
  report.warnings.push(...places.missing);
  let sceneFiles: string[] = [];
  try {
    if (existsSync(path.join(dir, "scenes"))) {
      sceneFiles = readdirSync(path.join(dir, "scenes")).filter((f) => f.endsWith(".json")).map((f) => f.slice(0, -".json".length));
    }
  } catch (error) {
    problem(`scenes can't be read as a folder: ${(error as NodeJS.ErrnoException).code ?? (error as Error).message}`);
  }
  for (const orphan of sceneFiles.filter((f) => !sceneIdList.includes(f))) problem(`scenes/${orphan}.json is in no scene of the skeleton`);
  const ids = new Map<string, SceneIds>();
  for (const id of sceneIdList) {
    const file = path.join(dir, "scenes", `${id}.json`);
    if (!existsSync(file)) {
      problem(`scene ${id} has no scenes/${id}.json`);
      continue;
    }
    try {
      ids.set(id, sceneIds(file));
    } catch (error) {
      problem(`scenes/${id}.json is not JSON: ${(error as Error).message}`);
    }
  }
  const npcIds = new Set(adventure.npcs.map((n) => n.id));
  for (const [index, scene] of adventure.scenes.entries()) {
    const declared = ids.get(scene.id);
    for (const npc of scene.npcs) if (!npcIds.has(npc)) problem(`scene ${scene.id} lists npc ${npc}, which the skeleton doesn't`);
    for (const exit of scene.exits) if (!sceneIdList.includes(exit.to)) problem(`scene ${scene.id} exits to ${exit.to}, which the skeleton doesn't list`);
    const last = index === adventure.scenes.length - 1;
    // A text scene's ways out are sentences, and its share of the run is optional (MAP-45).
    const text = textScenes.has(scene.id);
    if (!text && scene.target_minutes === undefined) problem(`scene ${scene.id}: no target_minutes`);
    if (!campaign && last && scene.exits.length > 0) problem(`scene ${scene.id} is the last and has exits`);
    if (!campaign && !last && !text && scene.exits.length === 0) problem(`scene ${scene.id} has no exit`);
    if (!declared) continue;
    for (const hint of scene.checks) if (!declared.checks.has(hint.check)) problem(`scene ${scene.id} names check ${hint.check}, which its file doesn't declare`);
    for (const hint of scene.encounters) if (!declared.encounters.has(hint.encounter)) problem(`scene ${scene.id} names encounter ${hint.encounter}, which its file doesn't declare`);
    // A scene creature's person of the story is one the skeleton lists (ENG-44), so its death deed names someone the DM knows.
    for (const [handle, npc] of declared.npcs) if (!npcIds.has(npc)) problem(`scene ${scene.id}: ${handle} is npc ${npc}, which the skeleton doesn't list`);
    if (index === 0) {
      for (const member of adventure.party) {
        if (declared.creatures.get(member.handle) !== "party") problem(`the first scene doesn't place party member ${member.handle}`);
      }
    } else if (!text && declared.partyStarts < adventure.party.length) {
      problem(`scene ${scene.id} has ${declared.partyStarts} party_start anchors for a party of ${adventure.party.length}`);
    }
  }
  // The people of the pack's world (MAP-38): a pack's person is one the world records, and every
  // record's portrait is a file in the world's portraits folder.
  const world = packWorld(dir, adventure);
  for (const npc of adventure.npcs) {
    if (!npc.person) continue;
    if (!world) problem(`npc ${npc.id} names person ${npc.person}, and the pack plays in no world`);
    else if (!people.has(npc.person)) problem(`npc ${npc.id} names person ${npc.person}, whom the world's people file doesn't record`);
  }
  for (const person of world ? people.values() : []) {
    // A bare .jpg name in the portraits folder, as the world crate checks for a campaign; a site pack starts no campaign.
    if (person.portrait === undefined) continue;
    if (!/^[a-z0-9_-]+\.jpg$/.test(person.portrait)) problem(`person ${person.id}'s portrait ${JSON.stringify(person.portrait)} is not a plain .jpg file name`);
    else if (!existsSync(path.join(world!, "portraits", person.portrait))) problem(`person ${person.id}'s portrait portraits/${person.portrait} is missing`);
  }
  const entries = new Set(adventure.stat_blocks.map((s) => s.id));
  for (const npc of adventure.npcs) {
    if (npc.stat_block && !entries.has(npc.stat_block)) problem(`npc ${npc.id} names stat block entry ${npc.stat_block}, which stat_blocks doesn't list`);
    for (const link of npc.creatures ?? []) {
      const declared = ids.get(link.scene);
      if (!sceneIdList.includes(link.scene)) problem(`npc ${npc.id} names scene ${link.scene}, which the skeleton doesn't list`);
      else if (declared && !declared.creatures.has(link.handle)) problem(`npc ${npc.id} names ${link.handle}, which scene ${link.scene} doesn't place`);
    }
  }
  if (report.problems.length > 0) return report;

  // Every scene loads, in order, with the party carried in.
  const runDir = mkdtempSync(path.join(tmpdir(), "pack-check-"));
  let engine: GameEngine | undefined;
  try {
    engine = await GameEngine.start({ pack: dir, runDir, seed: 1, binary: options.binary, pregens: options.pregens, ...(!campaign && adventure.site ? { site: adventure.site } : {}) });
    const party = adventure.party.map((p) => p.handle);
    // The creature kinds the scenes place, as the seat names them: what a glyph key may be. A kind
    // the engine shows on a scene's load is read from it; one that only ever arrives later (a spawn)
    // is named from its stat block id, goblin_warrior as Goblin Warrior.
    const kinds = new Set<string>();
    const named = new Set<string>();
    const look = async (monsters: Map<string, string>) => {
      const r = await engine!.request("dm", { cmd: "get_state" });
      if (!(r.ok && r.result?.cmd === "get_state" && r.result.state.view === "dm")) return;
      for (const c of r.result.state.creatures) {
        kinds.add(c.name);
        const monster = monsters.get(c.handle);
        if (monster) named.add(monster);
      }
    };
    for (const [index, scene] of adventure.scenes.entries()) {
      const loaded = await engine.request("dm", { cmd: "load_scene", scene_id: scene.id, party: index === 0 ? undefined : party });
      if (!loaded.ok) {
        problem(`the engine refused scene ${scene.id}: ${loaded.error?.message}`);
        break;
      }
      report.loaded.push(scene.id);
      await look(ids.get(scene.id)?.monsters ?? new Map());
    }
    // A living-world pack's campaign starts where the run starts it, on its start place's scene:
    // the engine checks the world, its deck, NPCs and every scene a journey can load (MAP-6, MAP-7).
    if (campaign && report.loaded.length === adventure.scenes.length) {
      // A start the table can't resolve still goes to the engine from the first scene, so the
      // engine says what is wrong with the campaign.
      let start = adventure.scenes[0].id;
      try {
        start = readCampaign(dir)?.startScene ?? start;
      } catch {
        // the engine's refusal below names the fault
      }
      const first = await engine.request("dm", { cmd: "load_scene", scene_id: start });
      const started = first.ok ? await engine.request("dm", { cmd: "start_campaign", party }) : first;
      if (!started.ok) problem(`the engine refused the campaign: ${started.error?.message}`);
    }
    for (const monster of new Set([...ids.values()].flatMap((d) => [...d.monsters.values()]))) {
      if (named.has(monster)) continue;
      kinds.add((monster.split(/[.:]/).at(-1) ?? monster).split("_").map((w) => w.charAt(0).toUpperCase() + w.slice(1)).join(" "));
    }
    // Every stat_blocks entry places, beside the party in the last scene: the engine knows the stat
    // block, the side and every item it carries (API-33). The next load would clear them.
    if (report.loaded.length === adventure.scenes.length && adventure.stat_blocks.length > 0) {
      const r = await engine.request("dm", { cmd: "get_state" });
      const near = r.ok && r.result?.cmd === "get_state" && r.result.state.view === "dm"
        ? r.result.state.creatures.find((c) => party.includes(c.handle))?.position_ft
        : undefined;
      // A spot with no room says nothing about the entry: the next spot around the party is tried,
      // and an entry that finds room at none of them is a problem too, so every entry is checked.
      // Offsets on the ground, east-west and north-south (`z_ft` is up).
      const spots = [[30, 0], [-30, 0], [0, 30], [0, -30], [60, 0], [-60, 0]];
      for (const [i, entry] of adventure.stat_blocks.entries()) {
        if (!near) break;
        let refused: string | undefined = "no spot near the party had room for it";
        for (const [dx, dy] of spots) {
          const placed = await engine.request("dm", {
            cmd: "place_creature",
            handle: `pack_check_${i + 1}`,
            monster: entry.monster,
            side: entry.side,
            at: { kind: "point", point: { x_ft: near.x_ft + dx, y_ft: near.y_ft + dy, z_ft: near.z_ft } },
            // The authored name goes too: the engine checks it as the DM tool will send it.
            ...(entry.name ? { name: entry.name } : {}),
            ...(entry.carries ? { carries: entry.carries } : {}),
          });
          if (!placed.ok && placed.error?.reason === "no_room") continue;
          refused = placed.ok ? undefined : placed.error?.message;
          break;
        }
        if (refused !== undefined) problem(`stat_blocks ${entry.id}: the engine refused it: ${refused}`);
      }
    }
    for (const entry of adventure.stat_blocks) {
      kinds.add((entry.monster.split(/[.:]/).at(-1) ?? entry.monster).split("_").map((w) => w.charAt(0).toUpperCase() + w.slice(1)).join(" "));
      if (entry.name) kinds.add(entry.name);
    }
    // A glyph key that is no party handle and no kind any scene places would never be drawn (AGT-67).
    if (report.loaded.length === adventure.scenes.length) {
      for (const key of Object.keys(adventure.glyphs).filter((key) => key !== "_comment")) {
        if (!party.includes(key) && !kinds.has(key)) problem(`glyphs ${key}: no party handle, and no creature kind a scene places (${[...kinds].sort().join(", ")})`);
      }
    }
  } catch (error) {
    problem(`the engine didn't start on the pack: ${(error as Error).message}`);
  } finally {
    // The deck's warnings (MAP-11), from the engine's stderr once it has exited: stderr is its own
    // pipe, so a warning can still be on its way after the campaign's response.
    await engine?.shutdown();
    const stderr = path.join(runDir, "engine-stderr.log");
    if (existsSync(stderr)) report.warnings.push(...readFileSync(stderr, "utf8").split("\n").filter((l) => l.startsWith("deck: ")).map((l) => l.slice("deck: ".length)));
    rmSync(runDir, { recursive: true, force: true });
  }
  return report;
}
