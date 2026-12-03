// The DM's narration preview (M10 S4, AGT-66): what a partial `narrate` input shows the human's
// seat, and how the DM hands it to the seat. No model is called.
import assert from "node:assert/strict";
import path from "node:path";
import { test } from "node:test";
import { completeSentences, partialNarration, previewFor } from "../src/agents/preview.ts";
import { ModelDm } from "../src/agents/dm.ts";
import { REPO } from "../src/engine.ts";
import { readPack } from "../src/pack/read.ts";
import { InkSeat } from "../src/ui/ink-seat.ts";

test("a partial narrate input shows its complete sentences, for the table or the human only", () => {
  assert.equal(previewFor('{"to":"table","text":"The gate creaks. A goblin', "bren"), "The gate creaks.");
  assert.equal(previewFor('{"to":"table","text":"The gate creaks', "bren"), undefined);
  assert.equal(previewFor('{"to":"table","text":"The gate creaks open."}', "bren"), "The gate creaks open.");
  assert.equal(previewFor('{"to":"table","text":"He says \\"Run!\\" and runs. Then', "bren"), 'He says "Run!" and runs.');
  // Text before `to`: its `to` could still name another character, so nothing shows (Rule 3).
  assert.equal(previewFor('{"text":"The gate creaks. A goblin', "bren"), undefined);
  // A line to one character: nothing until its `to` is known, and only for the human.
  assert.equal(previewFor('{"to":"mar', "bren"), undefined);
  assert.equal(previewFor('{"to":"maren","text":"You hear a child. She', "bren"), undefined);
  assert.equal(previewFor('{"to":"bren","text":"You hear a child. She', "bren"), "You hear a child.");
  // A `to` after the text, against the schema's order, takes the preview back.
  assert.equal(previewFor('{"text":"You hear a child. ","to":"', "bren"), undefined);
  assert.equal(previewFor("", "bren"), undefined);
});

test("the scan reads escapes and an unfinished value", () => {
  assert.deepEqual(partialNarration('{"to":"bren","text":"Line\\nnext \\u00e9'), { first: "to", to: "bren", hasTo: true, text: "Line\nnext é", textDone: false });
  assert.equal(completeSentences("One. Two? Three", false), "One. Two?");
  assert.equal(completeSentences("Он вошёл… Тишина", false), "Он вошёл…");
});

test("the DM shows the seat only a narrate call's readable part, once per change, and only with a preview", () => {
  const pack = readPack(path.join(REPO, "scenarios/the_silent_mill"));
  const shown: Array<string | undefined> = [];
  const dm = new ModelDm({ pack, human: "bren", players: ["maren"], choice: { model: "claude-sonnet-5-5", effort: "low" }, preview: (t) => shown.push(t) });
  const onPartial = dm.sessionConfig().onPartial!;
  onPartial("narrate", '{"to":"table","text":"Dusk falls. The');
  onPartial("narrate", '{"to":"table","text":"Dusk falls. The gate');
  onPartial("request_check", '{"actor":"bren"');
  onPartial("narrate", '{"to":"table","text":"Dusk falls. The gate creaks. ');
  assert.deepEqual(shown, ["Dusk falls.", "Dusk falls. The gate creaks."]);
  const plain = new ModelDm({ pack, human: "bren", players: ["maren"], choice: { model: "claude-sonnet-5-5", effort: "low" } });
  assert.equal(plain.sessionConfig().onPartial, undefined, "off without a preview");
});

test("the terminal seat shows the preview dim until the narration comes", () => {
  const seat = new InkSeat("bren", { animate: false });
  seat.preview("Dusk falls.");
  assert.equal(seat.getView().preview, "Dusk falls.");
  seat.show({ kind: "narration", speaker: "dm", text: "Dusk falls over the mill." });
  assert.equal(seat.getView().preview, undefined);
});
