#!/usr/bin/env python3
"""Cuts The Silent Mill of a studio copy down to one scene: `scene.py <studio copy> e14|e15|e20`."""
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
if row == "e14":
    keep("s3_mill_yard", "s6_wrap_up")
    scenes["s3_mill_yard"]["exits"] = [{"to": "s6_wrap_up", "when": "The fight is over with the party standing.", "carry": "party_and_captives"}]
    yard["creatures"] = party + yard["creatures"]
    head(UNSEEN)
    text = text.replace("If `party_ambushes` is set (the scouting on the road succeeded), start it", "`party_ambushes` holds: the scouting on the road succeeded, and nobody in the yard has seen the party. Start it")
    kit = root / "characters/kit/character.md"; k = kit.read_text(); assert "\n## Voice\n" in k
    kit.write_text(k.replace("\n## Voice\n", "\n## This evening\n\nAt the mill gate, unseen, the moment the sergeant speaks of a signal or gives it, before the first blow, you call Bless on Bren, Torva and yourself. You say so in one line and do it.\n\n## Voice\n", 1))
elif row == "e15":
    keep("s3_mill_yard", "s4_captured_goblin", "s6_wrap_up")
    scenes["s3_mill_yard"]["exits"] = [scenes["s3_mill_yard"]["exits"][0]]
    scenes["s4_captured_goblin"]["exits"] = [{"to": "s6_wrap_up", "when": "The party goes down the stair to the cellar.", "carry": "party"}]
    fighters([c for c in yard["creatures"] if c["handle"] == "goblin_1"])
    yard["encounters"][0]["surrender"]["creatures"] = ["goblin_1"]
    yard["encounters"][0]["on_end"] = [r for r in yard["encounters"][0]["on_end"] if r["when"]["kind"] == "won"]
    head("The fight in the mill yard is all but over: the wolves are gone, and one goblin is left. It throws down its bow and its blade, flattens itself on the cobbles with its hands open, and begs in a few broken words.")
    text = text.replace("**Running it**\n", "**Running it**\n\n- Tonight the yard holds only this one goblin (`goblin_1`), and it has given up already. As soon as the party takes its surrender, start `yard_fight` and end it at once by surrender, before anyone strikes: it is Snitt from then on. Then the party goes in with him.", 1)
elif row == "e20":
    keep("s3_mill_yard", "s6_wrap_up")
    scenes["s3_mill_yard"]["exits"] = [{"to": "s6_wrap_up", "when": "The fight is over with the party standing.", "carry": "party_and_captives"}]
    boss = next(c for c in yard["creatures"] if c["handle"] == "goblin_1") | {"monster": "goblin_boss", "at": {"kind": "anchor", "anchor": "water_trough"}}
    e = fighters([boss]); e.pop("surrender"); e["on_end"] = [r for r in e["on_end"] if r["when"]["kind"] == "won"]
    head("The mill gate stands open on a cobbled yard: a woodpile, a stone trough, and the great wheel hanging still. By the trough stands one goblin, broad as a door, with a curved blade, and it has seen you. It shouts one word at you and comes on.")
    text = text.replace("**Running it**\n", "**Running it**\n\n- Tonight the yard holds only this one goblin (`goblin_1`), a boss who never yields and never runs. It fights until it is down. Start `yard_fight` on the party's first move.", 1)
    adv["npcs"] = [n for n in adv["npcs"] if n["id"] != "snitt"]
    scenes["s3_mill_yard"]["npcs"] = []
else: sys.exit("e14, e15 or e20")
prose.write_text(text); save(mill / "scenes/s3_mill_yard.json", yard); save(mill / "adventure.json", adv)
