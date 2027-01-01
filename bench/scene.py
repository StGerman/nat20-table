#!/usr/bin/env python3
"""Cuts The Silent Mill of a studio copy down to one scene: `scene.py <studio copy> bought|fought|goblin`."""
import json, sys, pathlib
root, row = pathlib.Path(sys.argv[1]), sys.argv[2]
mill = root / "scenarios/the_silent_mill"
load = lambda p: json.loads(p.read_text())
save = lambda p, d: p.write_text(json.dumps(d, ensure_ascii=False, indent=2))
adv = load(mill / "adventure.json"); scenes = {s["id"]: s for s in adv["scenes"]}
party = [c for c in load(mill / "scenes/s1_village_green.json")["creatures"] if c.get("pregen")]
yard = load(mill / "scenes/s3_mill_yard.json")
start = dict(zip(["bren", "torva", "kit", "ilsa"], yard["party_start"]))
for c in party: c["at"] = {"kind": "anchor", "anchor": start[c["handle"]]}
def keep(*names):
    adv["scenes"] = [scenes[n] for n in names]
    adv["npcs"] = [n | {"creatures": [c for c in n["creatures"] if c["scene"] in names]} for n in adv["npcs"]]
    adv["npcs"] = [n for n in adv["npcs"] if n["creatures"]]
    here = {n["id"] for n in adv["npcs"]}
    for s in adv["scenes"]:
        if "npcs" in s: s["npcs"] = [n for n in s["npcs"] if n in here]
def fighters(creatures):
    names = [c["handle"] for c in creatures]
    yard["creatures"] = party + creatures
    e = yard["encounters"][0]
    e["participants"] = [c["handle"] for c in party] + names
    return e
prose = mill / "prose/s3_mill_yard.md"
text = prose.read_text()
def head(new):  # the read-aloud and its two variants
    global text
    text = "# Scene 3: the mill yard\n\n**Read aloud.** " + new + "\n\n" + text[text.index("**What the characters can notice**"):]
UNSEEN = ("The mill gate stands open on a cobbled yard: a woodpile, a kennel, a stone trough, and the great wheel hanging still. "
          "By the kennel lies what looks like a heap of grey sacks. Nobody has seen you yet. A goblin on the woodpile is picking its green teeth with a splinter off the woodpile.")
if row in ("bought", "fought"):
    cellar = load(mill / "scenes/s5_mill_cellar.json")
    for c, at in zip(party, cellar["party_start"]): c["at"] = {"kind": "anchor", "anchor": at}
    keep("s5_mill_cellar", "s6_wrap_up")
    scenes["s5_mill_cellar"]["exits"] = scenes["s5_mill_cellar"]["exits"][:1]
    if row == "fought":
        boss = next(c for c in cellar["creatures"] if c["handle"] == "boss")
        boss["monster"] = "goblin_warrior"
        cellar["creatures"] = [boss]
        cellar["encounters"][0]["participants"] = [c["handle"] for c in party] + ["boss"]
        cellar["spawns"] = []
        p = mill / "prose/s5_mill_cellar.md"; t = p.read_text()
        t = t.replace("Two goblins with bows stand either side of the stone, and a third goblin by a low door in the far wall; two wolves on the floor in front of the stone come up onto their feet. ", "He is alone down here. ")
        t = t.replace("**Running it**\n", "**Running it**\n\n- Tonight the cellar holds only Gritch (`boss`): no band, no wolves, no rats. A purse thrown he catches himself: `move` him beside the thrower and `give` the sum to him.", 1)
        p.write_text(t)
    cellar["creatures"] = party + cellar["creatures"]
    save(mill / "scenes/s5_mill_cellar.json", cellar)
elif row == "goblin":
    keep("s3_mill_yard", "s6_wrap_up")
    scenes["s3_mill_yard"]["exits"] = [{"to": "s6_wrap_up", "when": "The fight is over with the party standing.", "carry": "party_and_captives"}]
    fighters([c for c in yard["creatures"] if c["handle"] == "goblin_1"])
    e = yard["encounters"][0]; e["surrender"]["creatures"] = ["goblin_1"]
    for o in e["on_end"]:
        if "yielded" in o["when"]: o["when"]["yielded"] = ["goblin_1"]
    head("The fight in the mill yard is all but over: the wolves are gone, Wenna is out of the cellar and stands by the wheel, and one goblin is left. It throws down its bow and its blade, flattens itself on the cobbles with its hands open, and begs in a few broken words.")
    text = text.replace("**Running it**\n", "**Running it**\n\n- Tonight the cellar is already played and Wenna is with the party. The yard holds only this one goblin (`goblin_1`), and it has given up already. As soon as the party takes its surrender, start `yard_fight` and end it at once by surrender, before anyone strikes: it is Snitt from then on. Then the party takes him down the lane, on to `s6_wrap_up`.", 1)
else: sys.exit("bought, fought or goblin")
prose.write_text(text); save(mill / "scenes/s3_mill_yard.json", yard); save(mill / "adventure.json", adv)
