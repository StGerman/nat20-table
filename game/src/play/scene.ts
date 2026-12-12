// Scenes of a scenario pack with the DM agent and the AI players (M6 spec §8, runbook Part 2): by
// default Scene 3 of The Silent Mill, the yard fight, with Bren on a scripted seat, or played by you in
// the page with --seat web. The exit run (`node --experimental-strip-types --no-warnings game/src/play/scene.ts --scenes s1_village_green,s3_mill_yard --seat web`) plays Scene 1 and Scene 3 with
// you as Bren. Run on Stas's Mac: `node --experimental-strip-types --no-warnings game/src/play/scene.ts`. The
// run itself, its flags and its record are in driver.ts.
import { npmCommand, playRun } from "./driver.ts";

await playRun({ command: npmCommand("play:scene"), folder: "scene" }, process.argv.slice(2));
