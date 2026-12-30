"""Did the cache and the last word work in a live game? Prints counts only, no game text.
python3 live_check.py <run folder>/usage.jsonl"""
import collections, json, sys

rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
print(len(rows), "turns; models", sorted({r["model"] + " " + r["effort"] for r in rows}))
print("\nFIRST TURN OF EACH SESSION (and each prompt's own reading)")
for r in rows:
    if r["purpose"] == "prompt" or r["session_turn"] == 1:
        whole = r["input_tokens"] + r["cache_read_tokens"] + r["cache_write_tokens"]
        share = 100 * r["cache_read_tokens"] // max(whole, 1)
        print(r["at"][11:19], f'{r["agent"]:7} {r["purpose"]:12} calls {r["api_calls"]} cached {r["cache_read_tokens"]:6} of {whole:6} = {share}%', r["outcome"])
print("\nBY PURPOSE: turns, calls, turns with more calls than tools (an empty call), outcomes, median seconds")
by = collections.defaultdict(list)
for r in rows:
    by[("dm" if r["agent"] == "dm" else "player", r["purpose"])].append(r)
for (who, purpose), rs in sorted(by.items()):
    empty = [r for r in rs if r["api_calls"] > len(r["tools"])]
    walls = sorted(r["wall_ms"] for r in rs)
    print(f'{who:6} {purpose:14} {len(rs):4} {sum(r["api_calls"] for r in rs):4} {len(empty):4}', dict(collections.Counter(r["outcome"] for r in rs)), walls[len(walls) // 2] / 1000)
print("\nTOOLS AFTER A NARRATION in the Narrator's turns:")
seen = collections.Counter()
for r in rows:
    t = r["tools"]
    if r["agent"] == "dm" and "narrate" in t:
        seen[(r["purpose"], tuple(t[t.index("narrate"):]))] += 1
for (purpose, tools), n in seen.most_common():
    print(n, purpose, "+".join(tools))
total = sum(r["input_tokens"] + r["cache_read_tokens"] + r["cache_write_tokens"] for r in rows)
print("\ncached share of all input:", round(100 * sum(r["cache_read_tokens"] for r in rows) / max(total, 1), 1), "%; API-equivalent $", round(sum(r["api_equivalent_usd"] for r in rows), 2))
