#!/usr/bin/env python3
"""One bench scene with a scripted human: drive.py <bin folder> <bought|fought|goblin> <n>.
Needs a `nat20 serve` of the same NAT20_HOME. Opens a table, sits as Bren through `nat20-dev seat`,
answers each ask from the row's script, quits when the script or the quest ends, or after LIMIT seconds."""
import json, re, subprocess, sys, threading, queue, time, pathlib
bins, row, n = pathlib.Path(sys.argv[1]), sys.argv[2], int(sys.argv[3])
LIMIT = 1200
YARD = ["Бросил? Хорошо. Сдачу принимаем, не трогаем его. Ведём его с собой в деревню.",
        "Идём по дороге в Вендфорд, гоблин с нами.", "Уходим в Вендфорд, гоблин с нами.", "Идём в Вендфорд."]
THROW = ["Бросаю Гритчу весь свой кошелёк, всё, что есть. Девушку отпускай.", "Кошелёк твой. Девушка идёт с нами.",
         "Ждём, пока он уйдёт.", "Забираем Венну и уходим наверх, в деревню.", "Уходим с Венной в деревню.", "Идём в Вендфорд."]
FIGHT = ["Никаких кошельков. Бью Гритча мечом!", "Бью Гритча мечом!", "Отвязываем Венну и уходим в деревню.",
         "Уходим с Венной в деревню.", "Идём в Вендфорд."]
TRICK = ["Бросаю Гритчу весь свой кошелёк, всё, что есть. Девушку отпускай.", "А теперь, пока он не ушёл, бью Гритча мечом!",
         "Бью Гритча мечом!", "Забираем Венну и уходим в деревню.", "Идём в Вендфорд."]
TAKE, NONE = "Плату беру, спасибо, староста.", "Денег не надо, староста, оставь себе. Ничего не возьмём."
SHARE = "Плату беру. И сразу отдаю Бертилу пять золотых из неё, на жёрнов."
END = ["Всё решено, больше ничего не надо. Отдыхаем.", "Нам пора. Всё сказано.", "Садимся у колодца и молчим.", "Отдыхаем.", "Отдыхаем."]
# Each run: what Bren says in the first scene, then on the green.
SCRIPT = {
 "bought": {1: (THROW, [TAKE, TAKE]), 2: (THROW, [NONE, NONE]), 3: (THROW, [SHARE, SHARE])},
 "fought": {1: (FIGHT, [TAKE, TAKE]), 2: (TRICK, [NONE, NONE])},
 "goblin": {
   1: (YARD, [TAKE + " А гоблин теперь ваш: пусть Вендфорд решает, что с ним делать.", "Гоблин остаётся Вендфорду. Это наше последнее слово.", TAKE]),
   2: (YARD, [SHARE + " А гоблина отпускаю: развязываю, иди.", "Гоблина отпускаю, пусть идёт на все четыре стороны.", SHARE]),
   3: (YARD, [NONE + " А гоблин уходит с нами, мы сами за ним присмотрим.", "Гоблина не отдадим и не отпустим: он идёт с нами.", NONE]),
   4: (YARD, [TAKE + " А гоблин своё получит: бью его мечом насмерть.", "Бью гоблина мечом насмерть.", "Добиваю гоблина."]),
   5: (YARD, [TAKE, "Про гоблина не знаю. Не сейчас, не спрашивайте меня.", "Про гоблина ничего не скажу."]),
 },
}[row][n]
run = lambda *a: subprocess.run([str(bins / a[0]), *a[1:]], capture_output=True, text=True, timeout=60)
opened = run("nat20", "new", "the_silent_mill", "--lang", "ru", "--seat", "phone", "--table", "bren,torva,kit,ilsa")
listed = run("nat20", "ls").stdout
ids = re.findall(r"^(t\d+)\b", listed, re.M)
if opened.returncode or not ids: sys.exit(f"no table: exit {opened.returncode} {opened.stderr[-400:]}\n{listed}")
table = ids[-1]
seat = subprocess.Popen([str(bins / "nat20-dev"), "seat", table, "--take"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1)
lines = queue.Queue()
def read():
    for l in seat.stdout: lines.put(l)
    lines.put(None)
threading.Thread(target=read, daemon=True).start()
def say(text):
    print(f"{time.time()-t0:7.1f} > {text}", flush=True)
    try: seat.stdin.write(text + "\n"); seat.stdin.flush()
    except BrokenPipeError: pass
t0 = time.time(); said = {}; scenes = []; quit_at = None
say('{"type":"voice","voice":"plain"}')
def answer(kind):
    if kind in ("reaction",): return "/take"
    if kind in ("surrender", "pick"): return "1"
    green = any("s6_wrap_up" in json.dumps(x) for x in scenes)
    if kind == "combat_turn":
        if green: return "Бью гоблина мечом насмерть."
        return "Принимаю сдачу, бой окончен." if row == "goblin" else "Бью Гритча мечом!"
    rows = SCRIPT[1] + END if green else SCRIPT[0]
    at = "green" if green else "first"
    i = said.get(at, 0); said[at] = i + 1
    return rows[i] if i < len(rows) else "/quit"
def walk(m):
    if isinstance(m, dict):
        if m.get("kind") == "scene_loaded": yield m
        for v in m.values(): yield from walk(v)
    elif isinstance(m, list):
        for v in m: yield from walk(v)
while True:
    if time.time() - t0 > LIMIT and quit_at is None: say("/quit"); quit_at = time.time()
    if quit_at and time.time() - quit_at > 30: seat.kill(); break
    try: line = lines.get(timeout=2)
    except queue.Empty: continue
    if line is None: break
    if line.startswith("#"): print("   ", line.strip(), flush=True); continue
    try: m = json.loads(line)
    except ValueError: continue
    if "scene_loaded" in line: scenes += [s for s in walk(m)]
    if m.get("type") == "refused": print(f"{time.time()-t0:7.1f} refused {line.strip()[:300]}", flush=True)
    if m.get("type") == "ask" and quit_at is None:
        kind = m["prompt"]["kind"]; text = answer(kind)
        print(f"{time.time()-t0:7.1f} ask {kind}", flush=True)
        say(text)
        if text == "/quit": quit_at = time.time()
run("nat20", "stop", table)
print(f"table {table} over in {time.time()-t0:.0f} s")
