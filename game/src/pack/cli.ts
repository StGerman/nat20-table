// The pack commands (M6 step 8, TASKS.md MAP-4):
//   npm run pack:check -- [pack ...]   checks each pack; every pack in `scenarios/` when none is named
//   npm run pack:schema                writes `game/schema/adventure.schema.json` from `adventure.ts`
//   npm run pack:places -- [pack ...]  writes each scene file's anchors from its place record (MAP-39),
//                                      and a text scene's whole engine file (MAP-45)
// The check starts the engine, so it needs `cargo build -p nat20-api-server` first. It exits 1 when
// any pack has a problem.
import { writeFileSync } from "node:fs";
import path from "node:path";
import { REPO } from "../engine.ts";
import { SCHEMA_FILE, schemaText } from "./adventure.ts";
import { checkPack, repoPacks } from "./check.ts";
import { writePackPlaces } from "./place-records.ts";
import { packWorld, readSkeleton, readTextScenes } from "./read.ts";

async function check(packs: string[]): Promise<number> {
  let failed = 0;
  for (const pack of packs.length > 0 ? packs : repoPacks()) {
    const report = await checkPack(pack);
    const name = path.relative(process.cwd(), path.resolve(pack)) || ".";
    // Warnings never fail the check (MAP-11: fights are a recommendation).
    const warnings = report.warnings.map((w) => `  - warning: ${w}`);
    if (report.problems.length === 0) {
      console.log(`${name}: ok, ${report.title}, ${report.loaded.length} scenes load in order${warnings.length > 0 ? `; ${warnings.length} warning(s)` : ""}`);
      for (const w of warnings) console.log(w);
      continue;
    }
    failed += 1;
    console.log(`${name}: ${report.problems.length} problem(s)`);
    for (const problem of report.problems) console.log(`  - ${problem}`);
    for (const w of warnings) console.log(w);
  }
  return failed > 0 ? 1 : 0;
}

const [command, ...args] = process.argv.slice(2);
if (command === "check") {
  process.exitCode = await check(args);
} else if (command === "places") {
  for (const pack of args.length > 0 ? args : repoPacks()) {
    const adventure = readSkeleton(pack);
    const world = packWorld(pack, adventure);
    if (!world) continue;
    // A text scene's engine file is generated whole, from its place and its header (MAP-45).
    const text = readTextScenes(pack);
    const scenes = adventure.scenes.map((s) => {
      const header = text.get(s.id)?.header;
      return header ? { ...s, bare: { ...(header.enter ? { enter: header.enter } : {}), checks: header.checks } } : s;
    });
    for (const file of writePackPlaces(pack, world, scenes)) console.log(`wrote ${path.relative(REPO, file)}`);
  }
} else if (command === "schema") {
  writeFileSync(SCHEMA_FILE, schemaText());
  console.log(`wrote ${path.relative(REPO, SCHEMA_FILE)}`);
} else {
  console.error("usage: cli.ts check [pack ...] | cli.ts places [pack ...] | cli.ts schema");
  process.exitCode = 2;
}
