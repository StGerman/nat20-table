// DEPRECATED(CON-56): do not port; the whole of `game/src/page/`. The browser page seat goes (F23 dropped by Stas, 2026-12-11); the app is the only seat.
// The page's entry (AGT-142): it reads its host from the address and keeps one view through the
// reducer. `?port=…&token=…` is a live table over the seat wire on 127.0.0.1 (a browser opens the
// page so); `?replay=<url of a seat-wire.jsonl>` plays a recorded run, which is how it is tested.
// `?shell=native` is the page inside the SwiftUI shell (AGT-153, decision 0093): it opens no socket
// and draws no control. The shell hands it each host line (`__nat20Shell.host`) and each press
// (`__nat20Shell.act`); the page tells the shell what its controls show after every line
// (`chromeOf`), and builds the message for the shell's socket itself. No intent is built in Swift.
// The wire's version and hash are written in at build time (build.ts), so a page refuses a host
// built from another wire.
import { createElement as h, useEffect, useReducer, useRef } from "react";
import { createRoot } from "react-dom/client";
import { CLOSE_REPLACED, HostMessageSchema, type HostMessage, type PageMessage } from "../seat-wire/messages.ts";
import { UI_WORDS } from "../table/words.ts";
import type { PlayerIntent } from "../table/types.ts";
import { readLine } from "../ui/input.ts";
import { App, type Shell } from "./app.ts";
import { chromeOf, ui } from "./chrome.ts";
import { answered, EMPTY, reduce, replaced, settle, type Built, type PageView } from "./reduce.ts";

declare const __WIRE__: Built;

/** What a native shell does at the page (AGT-153, decision 0093): a pressed move, a typed line, a command. */
type ShellAct = { kind: "option"; n: number } | { kind: "typed"; text: string } | { kind: "reaction"; take: boolean } | { kind: "command"; name: "quit" | "sheet" };

declare global {
  interface Window {
    /** The native shell's way in: a host message as it came off the socket, and what the human did on a control. */
    __nat20Shell?: { host(line: string): void; act(a: ShellAct): { ok: boolean; notice?: string }; under(on: boolean): void; book(on: boolean): void; covered(px: number): void };
    /** What the page told the shell, kept where there is no shell to tell (the page's tests). */
    __nat20Posted?: unknown[];
    webkit?: { messageHandlers?: { shell?: { postMessage(message: unknown): void } } };
  }
}

/** Tells the native shell; with none (a browser, a test) the message is kept on the window. */
function post(message: unknown): void {
  const shell = window.webkit?.messageHandlers?.shell;
  if (shell) shell.postMessage(message);
  else (window.__nat20Posted ??= []).push(message);
}

type Action = { type: "host"; message: HostMessage } | { type: "settled" } | { type: "answered" } | { type: "replaced" };

function step(view: PageView, action: Action): PageView {
  switch (action.type) {
    case "host":
      return reduce(view, action.message, __WIRE__);
    case "settled":
      return settle(view);
    case "answered":
      return answered(view);
    case "replaced":
      return replaced(view, UI_WORDS[view.hello?.language ?? "en"].elsewhere);
  }
}

/** A recorded wire's lines, as the host sent them: events numbered, the rest as messages. */
function recorded(text: string): HostMessage[] {
  return text
    .split("\n")
    .filter((l) => l.trim() !== "")
    .map((l) => JSON.parse(l) as { seq?: number; event?: unknown; message?: unknown })
    .map((r) => HostMessageSchema.parse(r.event !== undefined ? { type: "event", seq: r.seq, event: r.event } : r.message));
}

/** `names=bren:Брен,torva:Торва`: the names a live host sends at `hello`, for a replay that should read as the table does. */
function namesParam(raw: string | null): { names?: Record<string, string> } {
  if (!raw) return {};
  return { names: Object.fromEntries(raw.split(",").map((pair) => pair.split(":")).filter((p) => p.length === 2 && p[0] && p[1])) };
}

/**
 * The phone's keyboard (CON-37): the window shrinks to what is left above it, so the typing line rides on
 * the keyboard and the top bar stays, instead of the phone sliding the whole page up; the home bar's
 * inset goes while the keyboard covers it.
 */
function fitKeyboard(): (() => void) | undefined {
  const viewport = window.visualViewport;
  if (!viewport) return undefined;
  const root = document.documentElement;
  const bottom = root.style.getPropertyValue("--safe-bottom");
  const fit = () => {
    const open = viewport.height < window.innerHeight - 120;
    root.style.setProperty("--vvh", `${viewport.height}px`);
    if (open) root.style.setProperty("--safe-bottom", "0px");
    else if (bottom) root.style.setProperty("--safe-bottom", bottom);
    else root.style.removeProperty("--safe-bottom");
    if (window.scrollY !== 0) window.scrollTo(0, 0);
  };
  viewport.addEventListener("resize", fit);
  viewport.addEventListener("scroll", fit);
  fit();
  return () => {
    viewport.removeEventListener("resize", fit);
    viewport.removeEventListener("scroll", fit);
  };
}

function Page(): ReturnType<typeof h> {
  const params = new URLSearchParams(location.search);
  // In the Fine Print app (nat20-app) the app's own «leave» button sits at the top left: the top bar makes room.
  // DEPRECATED(CON-38): the app's WebView leaves in nat20-app PR 4 (CON-28); this mode and its CSS go with it.
  if (params.get("app") === "fineprint") document.documentElement.dataset.app = "fineprint";
  // The app says how much of the screen its notch and home bar take, when the web view gives the page no
  // safe-area insets of its own (CON-37).
  for (const [param, prop] of [["top", "--safe-top"], ["bottom", "--safe-bottom"]] as const) {
    const px = Number(params.get(param));
    if (params.has(param) && Number.isFinite(px) && px >= 0 && px < 200) document.documentElement.style.setProperty(prop, `${px}px`);
  }
  useEffect(fitKeyboard, []);
  const [view, dispatch] = useReducer(step, EMPTY);
  const socket = useRef<WebSocket | undefined>(undefined);
  const seq = useRef(0);
  const stage = useRef<string | undefined>(undefined);
  seq.current = view.seq;
  stage.current = view.stage;
  // DEPRECATED(CON-38): `shell=native` serves only the old shell (shell/); the Fine Print app opens the page with
  // `?port=…&token=…` like a browser. This branch and the `.native` styles go with it; `chromeOf` stays for the goldens.
  // Inside a native shell (`shell=native`) the page opens no socket and draws no control: the shell
  // feeds it the host's lines and is told what its controls show after each.
  const native = params.get("shell") === "native";
  const show = (["where", "sheet", "people"].find((x) => x === params.get("show")) ?? "story") as Shell["show"];
  const now = useRef(view);
  now.current = view;
  const told = useRef("");
  // Only the story's page shows a roll on its stage. The other pages of a native shell have none
  // to wait for, so theirs is settled at once: a recorded run's replay waits for the stage to clear.
  useEffect(() => {
    if (native && show !== "story" && view.stage) dispatch({ type: "settled" });
  }, [view.stage]);
  useEffect(() => {
    if (!native || !view.hello) return;
    const chrome = JSON.stringify(chromeOf(view));
    if (chrome === told.current) return;
    told.current = chrome;
    post({ type: "chrome", json: chrome });
  }, [view]);

  useEffect(() => {
    const replay = params.get("replay");
    window.__nat20 = { landed: [], done: false };
    if (replay) {
      let stopped = false;
      void (async () => {
        const messages = recorded(await (await fetch(replay)).text());
        dispatch({ type: "host", message: { type: "hello", ...__WIRE__, run: replay, language: params.get("language") === "ru" ? "ru" : "en", handle: params.get("handle") ?? "bren", title: params.get("title") ?? "", ...namesParam(params.get("names")) } });
        const to = Number(params.get("to") ?? Infinity);
        let unpainted = 0;
        for (const message of messages) {
          if (stopped || (message.type === "event" && message.seq > to)) break;
          dispatch({ type: "host", message });
          // The window paints after the human's own roll, so its die takes the stage, and every few
          // messages between; a frame per message made a long wire slower to replay than the run was.
          const e = message.type === "event" ? (message.event as { kind?: string; own?: boolean; roll?: string }) : undefined;
          if (!(e?.kind === "engine" && e.own && e.roll) && ++unpainted < 24) continue;
          unpainted = 0;
          // The stage holds the story while the die lands, as it does at the table.
          do await new Promise((r) => requestAnimationFrame(r));
          while (stage.current !== undefined && !stopped);
        }
        await new Promise((r) => requestAnimationFrame(r));
        if (window.__nat20) window.__nat20.done = true;
      })();
      return () => {
        stopped = true;
      };
    }
    const port = params.get("port");
    // Inside a native shell the socket is the shell's: the page never opens one, whatever its address says.
    if (!port || native) return;
    let closed = false;
    const open = () => {
      // A page served by the table's own listener (the phone's, CON-34; same port as the seat) connects back to the host it came from.
      const host = location.protocol === "http:" && location.port === port ? location.hostname : "127.0.0.1";
      const ws = new WebSocket(`ws://${host}:${port}/?token=${encodeURIComponent(params.get("token") ?? "")}`);
      socket.current = ws;
      ws.onopen = () => ws.send(JSON.stringify({ type: "resume", seq: seq.current } satisfies PageMessage));
      ws.onmessage = (e) => {
        const parsed = HostMessageSchema.safeParse(JSON.parse(String(e.data)));
        if (parsed.success) dispatch({ type: "host", message: parsed.data });
      };
      // A dropped socket comes back and asks for what it missed. A window whose seat another window
      // took does not: the two would take the seat from each other every second.
      ws.onclose = (e) => {
        if (closed) return;
        if (e.code === CLOSE_REPLACED) dispatch({ type: "replaced" });
        else setTimeout(open, 1000);
      };
    };
    open();
    return () => {
      closed = true;
      socket.current?.close();
    };
  }, []);

  const send = (intent: PlayerIntent): boolean => {
    const ask = now.current.ask;
    if (native) {
      // The shell holds the socket: it is handed the message as the page would have sent it.
      if (ask) {
        post({ type: "send", message: { type: "intent", id: ask.id, intent } satisfies PageMessage });
        dispatch({ type: "answered" });
        return true;
      }
      if (intent.kind === "command" && intent.name === "quit") {
        post({ type: "send", message: { type: "command", name: intent.name } satisfies PageMessage });
        return true;
      }
      return false;
    }
    const ws = socket.current;
    if (!ws || ws.readyState !== WebSocket.OPEN) return false;
    if (ask) {
      ws.send(JSON.stringify({ type: "intent", id: ask.id, intent } satisfies PageMessage));
      dispatch({ type: "answered" });
      return true;
    }
    if (intent.kind === "command" && intent.name === "quit") {
      ws.send(JSON.stringify({ type: "command", name: intent.name } satisfies PageMessage));
      return true;
    }
    return false;
  };
  useEffect(() => {
    if (!native) return;
    document.documentElement.classList.add("native");
    window.__nat20Shell = {
      host(line) {
        const parsed = HostMessageSchema.safeParse(JSON.parse(line));
        if (parsed.success) dispatch({ type: "host", message: parsed.data });
      },
      act(a) {
        const v = now.current;
        const words = ui(v);
        if (a.kind === "option") return { ok: send({ kind: "option", number: a.n }) };
        if (a.kind === "reaction") return { ok: send({ kind: "reaction", take: a.take }) };
        if (a.kind === "command") return { ok: send({ kind: "command", name: a.name }) };
        // A typed line is read as the terminal reads it, as the page's own capsule does.
        const typed = readLine(a.text, v.ask?.prompt, words);
        if (typed.kind === "empty") return { ok: false };
        if (typed.kind === "error") return { ok: false, notice: typed.text };
        if (typed.kind !== "intent") return { ok: true };
        return send(typed.intent) ? { ok: true } : { ok: false, notice: words.busy };
      },
      // The shell's sheet stands over the lower half of the story: the story's end stays above it.
      under(on) {
        document.documentElement.classList.toggle("under-sheet", on);
        if (on) scrollTo({ top: document.documentElement.scrollHeight });
      },
      // The shell's own controls (its moves, the line the human types in) stand over this much
      // of the page's foot, which nothing else tells the page: the story ends above them. A
      // reader at the story's end stays at it; one who scrolled back is left where they read.
      covered(px) {
        const root = document.documentElement;
        const was = scrollY;
        scrollTo({ top: root.scrollHeight });
        const atEnd = scrollY - was < 40;
        root.style.setProperty("--covered", `${Number.isFinite(px) ? Math.max(0, Math.round(px)) : 0}px`);
        scrollTo({ top: atEnd ? root.scrollHeight : was });
      },
      // The window is an open book with the picture of the place on its right page: the story
      // keeps the place's name and does not draw the picture a second time (CON-27).
      book(on) {
        document.documentElement.classList.toggle("book", on);
      },
    };
    post({ type: "ready" });
  }, []);
  const shell: Shell | undefined = native ? { show, open: (what) => post({ type: "open", ...what }) } : undefined;
  return h(App, { view, send, settled: () => dispatch({ type: "settled" }), ...(shell ? { shell } : {}) });
}

createRoot(document.getElementById("page")!).render(h(Page));
