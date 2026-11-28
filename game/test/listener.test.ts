// The table's listener (CON-34; nat20-app `docs/system-design.md` §4.4): one port serves the built page
// and the seat wire, so the phone's app loads the page from the Mac and the page connects back. A page
// from the listener's own origin and a local program with no origin sit down; a foreign origin, a wrong
// token and a path no wire takes do not.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import WebSocket from "ws";
import { DEFAULT_ROUTE, listenTable, tableLink } from "../src/play/listener.ts";
import { WebSeat } from "../src/seat-wire/web-seat.ts";

function builtPage(): string {
  const dir = mkdtempSync(path.join(tmpdir(), "nat20-page-"));
  writeFileSync(path.join(dir, "index.html"), "<!doctype html><title>page</title>");
  writeFileSync(path.join(dir, "main.js"), "// page");
  mkdirSync(path.join(dir, "plates"));
  writeFileSync(path.join(dir, "plates", "mill.jpg"), "jpg");
  return dir;
}

/** Opens a socket and says whether the listener let it in. */
function opens(url: string, origin?: string): Promise<boolean> {
  return new Promise((resolve) => {
    const ws = new WebSocket(url, origin ? { origin } : {});
    ws.once("open", () => {
      ws.close();
      resolve(true);
    });
    ws.once("error", () => resolve(false));
  });
}

test("the listener serves the built page and nothing outside it", async () => {
  const listener = await listenTable({ pageDir: builtPage() });
  try {
    const base = `http://127.0.0.1:${listener.port}`;
    const index = await fetch(`${base}/index.html?port=1&token=t`);
    assert.equal(index.status, 200);
    assert.match(index.headers.get("content-type") ?? "", /text\/html/);
    assert.equal((await fetch(`${base}/`)).status, 200, "/ is the page's index");
    assert.equal((await fetch(`${base}/plates/mill.jpg`)).headers.get("content-type"), "image/jpeg");
    assert.equal((await fetch(`${base}/../package.json`)).status, 404);
    assert.equal((await fetch(`${base}/missing.js`)).status, 404);
  } finally {
    await listener.close();
  }
});

test("the listener refuses before the run when the page was never built", async () => {
  await assert.rejects(listenTable({ pageDir: mkdtempSync(path.join(tmpdir(), "nat20-empty-")) }), /page is not built/);
});

test("the seat wire on the listener lets in its own page and a local program, never a foreign origin or a wrong token", async () => {
  const listener = await listenTable({ pageDir: builtPage() });
  const runDir = mkdtempSync(path.join(tmpdir(), "nat20-listener-"));
  const seat = new WebSeat("bren", { runDir, run: "listener", origins: listener.origins });
  listener.route(DEFAULT_ROUTE, (req, socket, head) => seat.upgrade(req, socket, head));
  try {
    const url = `ws://127.0.0.1:${listener.port}/?token=${seat.token}`;
    assert.equal(await opens(url, listener.origins[0]), true, "the page loaded from this listener");
    assert.equal(await opens(url), true, "a local program with no origin (the old shell, the tests)");
    assert.equal(await opens(url, "http://evil.example"), false, "a foreign origin");
    assert.equal(await opens(`ws://127.0.0.1:${listener.port}/?token=wrong`, listener.origins[0]), false, "a wrong token");
  } finally {
    await seat.close();
    await listener.close();
  }
});

test("an upgrade on a path no route takes is dropped", async () => {
  const listener = await listenTable({ pageDir: builtPage() });
  try {
    listener.route("/relay", (_req, socket) => socket.destroy());
    assert.equal(await opens(`ws://127.0.0.1:${listener.port}/elsewhere`), false);
  } finally {
    await listener.close();
  }
});

test("on the home network the listener's origins name every address it is reached at", async () => {
  const listener = await listenTable({ host: "0.0.0.0", pageDir: builtPage() });
  try {
    assert.ok(listener.origins.includes(`http://127.0.0.1:${listener.port}`));
    assert.ok(listener.origins.includes(`http://localhost:${listener.port}`));
    assert.ok(listener.origins.every((origin) => origin.endsWith(`:${listener.port}`)));
  } finally {
    await listener.close();
  }
});

test("the app's link names the host, the port and the seat's token, and nothing else", () => {
  const link = new URL(tableLink("192.168.1.5", 51234, "abc123"));
  assert.equal(link.protocol, "fineprint:");
  assert.equal(link.host, "table");
  assert.deepEqual(Object.fromEntries(link.searchParams), { host: "192.168.1.5", port: "51234", token: "abc123" });
});

test("a seat that trusts its own host lets in a page by any name the listener was reached at", async () => {
  const listener = await listenTable({ pageDir: builtPage() });
  const seat = new WebSeat("bren", { runDir: mkdtempSync(path.join(tmpdir(), "nat20-listener-")), run: "same-host", origins: [], sameHost: true });
  listener.route(DEFAULT_ROUTE, (req, socket, head) => seat.upgrade(req, socket, head));
  try {
    const url = `ws://127.0.0.1:${listener.port}/?token=${seat.token}`;
    assert.equal(await opens(url, `http://127.0.0.1:${listener.port}`), true, "the origin is the host the request came to");
    assert.equal(await opens(url, `http://mac.local:${listener.port}`), false, "an origin that is not the request's host");
  } finally {
    await seat.close();
    await listener.close();
  }
});

test("a request-target the URL parser refuses is dropped, and the table goes on", async () => {
  const listener = await listenTable({ pageDir: builtPage() });
  try {
    const { connect } = await import("node:net");
    await new Promise<void>((resolve) => {
      const socket = connect(listener.port, "127.0.0.1", () => socket.write("GET http://[ HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n"));
      socket.on("close", () => resolve());
      socket.on("error", () => resolve());
      socket.resume();
    });
    assert.equal((await fetch(`http://127.0.0.1:${listener.port}/index.html`)).status, 200, "still serving");
  } finally {
    await listener.close();
  }
});

test("a line over the busy line keeps the table's own lines under it, and the latest comes back", async () => {
  const listener = await listenTable({ pageDir: builtPage() });
  const seat = new WebSeat("bren", { runDir: mkdtempSync(path.join(tmpdir(), "nat20-listener-")), run: "overlay", origins: listener.origins });
  listener.route(DEFAULT_ROUTE, (req, socket, head) => seat.upgrade(req, socket, head));
  const busy: Array<string | undefined> = [];
  const ws = new WebSocket(`ws://127.0.0.1:${listener.port}/?token=${seat.token}`);
  ws.on("message", (raw) => {
    const message = JSON.parse(String(raw)) as { type: string; on?: string };
    if (message.type === "busy") busy.push(message.on);
  });
  try {
    await new Promise((resolve) => ws.once("open", resolve));
    seat.busy("thinking");
    seat.overlay("waiting for the phone");
    seat.busy("the engine is starting");
    seat.overlay(undefined);
    await new Promise((r) => setTimeout(r, 50));
    assert.deepEqual(busy, ["thinking", "waiting for the phone", "the engine is starting"]);
  } finally {
    ws.close();
    await seat.close();
    await listener.close();
  }
});
