// The art a seat may fetch (CON-42; nat20-app system design §7, design #13 §5): `GET /art/<path>`
// with `Authorization: Bearer <seat token>`, served only once this seat's own data has named the
// file: a place's picture once a scene opened there with it, a portrait once the character has seen that
// creature or met that person. A guessed name, or one not named yet, gets the same 404 as a missing
// file, so the route says nothing a window was not told. The token never rides in the URL, so an
// address is the same across runs and caches; a URL that carries one is refused. The party map's
// bases and pieces (MAP-40) are served once the seat's map names them, a chapter page's drawing (MAP-52) once
// its place names it.
import { createHash, timingSafeEqual } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import type { IncomingMessage, ServerResponse } from "node:http";
import path from "node:path";
import { REPO } from "../paths.ts";
import { faceFiles } from "../page/portraits.ts";
import { mapArt } from "../table/seat-map.ts";
import type { TableEvent } from "../table/types.ts";

/**
 * Where each kind of art lies on this Mac: `plates/<pack>/<file>` under the scenarios,
 * `places/<world>/<file>` in a world's place pictures (AGT-159), `portraits/<file>` from a world's
 * people when it has that face (MAP-38), else beside the page.
 */
export interface ArtRoots {
  worlds: string;
  portraits: string;
}

export const ART_ROOTS: ArtRoots = { worlds: path.join(REPO, "worlds"), portraits: path.join(REPO, "game/src/page/portraits") };

/** The art this seat's data has named so far, as `places/<world>/<file>` and `portraits/<file>`. */
export class ArtGate {
  private readonly named = new Set<string>();

  /** Reads what an event shown to the seat names. */
  see(event: TableEvent): void {
    if (event.kind !== "situation") return;
    if (event.map) for (const art of mapArt(event.map)) this.named.add(art);
    if (event.place?.picture) this.named.add(event.place.picture.art);
    for (const art of Object.values(event.place?.plan_art ?? {})) this.named.add(art);
    for (const art of Object.values(event.place?.drawing ?? {})) this.named.add(art);
    const s = event.situation;
    // The English seat sends the engine's name for a kind as the creature's `name`; only the Russian one adds `kind`.
    const seen: Array<[string, string | undefined]> = [];
    if (s) {
      seen.push([s.me.handle, s.me.kind ?? s.me.name]);
      for (const c of s.creatures) seen.push([c.handle, c.kind ?? c.name]);
      for (const p of s.people ?? []) if (p.state !== "heard") seen.push([p.id, undefined]);
    }
    for (const handle of Object.keys(event.positions?.creatures ?? {})) seen.push([handle, ((c) => c?.kind ?? c?.name)(s?.creatures.find((c) => c.handle === handle))]);
    for (const [handle, kind] of seen) for (const file of faceFiles(handle, kind)) this.named.add(`portraits/${file}`);
  }

  has(art: string): boolean {
    return this.named.has(art);
  }
}

/** The file on disk for an art path, or undefined for a path outside the kinds served. */
function fileOf(art: string, roots: ArtRoots): string | undefined {
  const picture = /^places\/([a-z0-9_-]+)\/([a-z0-9-]+\.jpg)$/.exec(art);
  if (picture) return path.join(roots.worlds, picture[1]!, "places", "pictures", picture[2]!);
  const plan = /^plans\/([a-z0-9_-]+)\/([a-z0-9-]+\.jpg)$/.exec(art);
  if (plan) return path.join(roots.worlds, plan[1]!, "places", "plans", plan[2]!);
  const drawing = /^chapter\/([a-z0-9_-]+)\/(light|dark)\/([a-z0-9_]+\.webp)$/.exec(art);
  if (drawing) return path.join(roots.worlds, drawing[1]!, "chapter", drawing[2]!, drawing[3]!);
  const sheet = /^map\/([a-z0-9_-]+)\/((?:area|region)-(?:light|dark)\.webp)$/.exec(art);
  if (sheet) return path.join(roots.worlds, sheet[1]!, "sheets", sheet[2]!);
  const piece = /^map\/([a-z0-9_-]+)\/pieces\/(en|ru)\/(light|dark)\/([a-z0-9_.]+\.webp)$/.exec(art);
  if (piece && !piece[4]!.startsWith(".")) return path.join(roots.worlds, piece[1]!, "sheets", "pieces", piece[2]!, piece[3]!, piece[4]!);
  const face = /^portraits\/([a-z0-9_]+\.jpg)$/.exec(art);
  if (face) return worldFace(face[1]!, roots) ?? path.join(roots.portraits, face[1]!);
  return undefined;
}

/**
 * A person's drawn face from a world's people (MAP-38, `worlds/<world>/portraits/`), which the app
 * shows in place of the page's older one; the party and the kinds stay beside the page.
 */
function worldFace(file: string, roots: ArtRoots): string | undefined {
  if (!existsSync(roots.worlds)) return undefined;
  for (const world of readdirSync(roots.worlds).sort()) {
    const candidate = path.join(roots.worlds, world, "portraits", file);
    if (existsSync(candidate)) return candidate;
  }
  return undefined;
}

const etags = new Map<string, { mtime: number; size: number; etag: string }>();

function etagOf(file: string): string {
  const st = statSync(file);
  const known = etags.get(file);
  if (known && known.mtime === st.mtimeMs && known.size === st.size) return known.etag;
  const etag = `"${createHash("sha256").update(readFileSync(file)).digest("hex").slice(0, 32)}"`;
  etags.set(file, { mtime: st.mtimeMs, size: st.size, etag });
  return etag;
}

function sameToken(given: string, token: string): boolean {
  const a = Buffer.from(given);
  const b = Buffer.from(token);
  return a.length === b.length && timingSafeEqual(a, b);
}

/** Answers one `/art/` request for the seat with this token. */
export function serveArt(
  req: IncomingMessage,
  res: ServerResponse,
  token: string,
  gate: ArtGate,
  roots: ArtRoots = ART_ROOTS,
  log: (line: string) => void = (line) => process.stderr.write(line + "\n"),
): void {
  // One stderr line per request (path, status, why), so a live bug with a missing picture shows in the
  // log. Never the token: a URL that tried to carry one is logged without its path. The path is
  // escaped, so a decoded newline cannot start a second line.
  const answer = (status: number, why: string, art?: string, headers: Record<string, string> = {}, body?: Buffer): void => {
    const shown = why === "token-in-url" ? "(path withheld)" : JSON.stringify(art ?? (req.url ?? "/").split("?")[0]).slice(1, -1);
    log(`art ${status} ${shown} ${why}`);
    res.writeHead(status, headers).end(body);
  };
  let url: URL;
  try {
    url = new URL(req.url ?? "/", "http://127.0.0.1");
  } catch {
    return answer(400, "bad-url");
  }
  if (req.method !== "GET" && req.method !== "HEAD") return answer(405, "method", undefined, { allow: "GET, HEAD" });
  // The token goes in a header only: a URL that carries one is refused, so no address holds it.
  if (url.searchParams.has("token") || url.search.includes(token) || url.pathname.includes(token) || safeDecode(url.pathname).includes(token)) return answer(400, "token-in-url");
  const auth = /^Bearer (\S+)$/.exec(req.headers.authorization ?? "");
  if (!auth || !sameToken(auth[1]!, token)) return answer(401, "token", url.pathname, { "www-authenticate": "Bearer" });
  let art: string;
  try {
    art = decodeURIComponent(url.pathname.replace(/^\/art\//, ""));
  } catch {
    return answer(404, "bad-path", url.pathname);
  }
  const file = fileOf(art, roots);
  if (!file) return answer(404, "kind", art);
  if (!gate.has(art)) return answer(404, "gate", art);
  if (!existsSync(file) || !statSync(file).isFile()) return answer(404, "missing", art);
  const etag = etagOf(file);
  const headers = { etag, "cache-control": "private, no-cache", "content-type": file.endsWith(".webp") ? "image/webp" : "image/jpeg" };
  if (req.headers["if-none-match"] === etag) return answer(304, "unchanged", art, headers);
  const body = readFileSync(file);
  answer(200, "ok", art, { ...headers, "content-length": String(body.length) }, req.method === "HEAD" ? undefined : body);
}

/** `decodeURIComponent`, or the text as it is when it does not decode. */
function safeDecode(text: string): string {
  try {
    return decodeURIComponent(text);
  } catch {
    return text;
  }
}
