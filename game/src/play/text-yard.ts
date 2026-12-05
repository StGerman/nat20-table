// The Mill yard as a text scene, played live (MAP-46, design `docs/design/text-scenes-design.md`
// §6 rows 2 and 3):
//   npm run play:text-yard -- [play:scene flags]   builds the copy of the Mill whose yard is text
//                                                  under runs/text-yard-pack/ and plays its yard
//   npm run play:text-yard -- read <run folder>…   says what each run shows of rows 2 and 3
// An opening alone is `--max-steps 1`: the run stops after the Narrator's first wake (it ends as
// `stalled`, and its folder holds what the proof reads). Run on Stas's Mac, one run at a time.
import path from "node:path";
import { REPO } from "../paths.ts";
import { npmCommand, playRun } from "./driver.ts";
import { buildTextYard, proofLine, readYardProof } from "./text-yard-proof.ts";

const args = process.argv.slice(2);
if (args[0] === "read") {
  let failed = false;
  for (const dir of args.slice(1)) {
    const proof = readYardProof(path.resolve(dir));
    console.log(proofLine(dir, proof));
    failed ||= proof.opening === false || (proof.fight !== undefined && !(proof.fight.surprise_as_rolled && proof.fight.terms_whole && !proof.fight.false_deed));
  }
  process.exit(failed ? 1 : 0);
}
const pack = buildTextYard(path.join(REPO, "runs/text-yard-pack"));
await playRun({ command: npmCommand("play:text-yard"), folder: "text-yard", defaults: { pack, scene: "s3_mill_yard" } }, args);
