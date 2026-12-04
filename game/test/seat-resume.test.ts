// Resume is lossless (CON-42; nat20-app system design §5.2): on every recorded tape, the screen a
// window rebuilds from `resume {seq: 0}`, and from a resume cut at each checkpoint, equals the one
// it built live. No engine, no model.
import assert from "node:assert/strict";
import { test } from "node:test";
import { EMPTY, type PageView } from "../src/page/reduce.ts";
import { canonical, logOf, resumed, step, withActions } from "../src/page/tape.ts";
import { TAPES, helloOf, tapeLines } from "./tapes.ts";

/** The screen as the goldens write it: canonical JSON, parsed back so a mismatch shows where. */
function drawn(v: PageView): unknown {
  return JSON.parse(canonical(v));
}

for (const tape of TAPES) {
  test(`resume: the ${tape.name} tape rebuilt from 0 and from every checkpoint equals the screen built live`, () => {
    const lines = withActions(tapeLines(tape));
    const hello = helloOf(tape, lines);
    const views: PageView[] = [];
    let live = step(EMPTY, { message: hello });
    for (const line of lines) views.push((live = step(live, line)));
    assert.deepEqual(drawn(resumed(EMPTY, hello, lines, 0)), drawn(live), "from seq 0");
    let cuts = 0;
    lines.forEach((line, i) => {
      const cut = "message" in line && (line.message.type === "ask" || line.message.type === "unnarrated");
      if (!cut) return;
      cuts++;
      const at = views[i]!;
      assert.deepEqual(drawn(resumed(at, hello, lines, at.seq)), drawn(live), `from the ${line.message.type} at line ${i + 1} (seq ${at.seq})`);
    });
    assert.ok(cuts > 0, "the tape has checkpoints");
    assert.equal(logOf(lines).seq, live.seq, "hello's seq is the last event's");
  });
}
