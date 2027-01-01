#!/usr/bin/env python3
"""What the engine wrote in each run: read.py <run folder>... Scenes, endings, deeds, coin and fights, in order."""
import json, pathlib, sys
KINDS = {"scene_loaded", "scene_ended", "deed_remembered", "combat_started", "combat_ended", "creature_died", "creature_killed"}
for run in map(pathlib.Path, sys.argv[1:]):
    print("==", run.name)
    for line in open(run / "engine-log.jsonl"):
        x = json.loads(line); req, res = x["request"], x["response"]
        if req["cmd"] in ("give", "end_scene", "start_combat", "end_combat", "remember"):
            args = {k: v for k, v in req.items() if k not in ("v", "id", "viewer", "cmd", "session_id")}
            why = "" if res.get("ok") else "  REFUSED " + json.dumps(res.get("error"), ensure_ascii=False)[:220]
            print("  >", req["cmd"], json.dumps(args, ensure_ascii=False)[:260] + why)
        for e in res.get("events", []):
            if e["kind"] in KINDS: print("     ", e["kind"], e.get("text", "")[:200])
