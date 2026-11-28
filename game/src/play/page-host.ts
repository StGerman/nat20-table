// The page for `--seat web` (AGT-144): the built page (game/dist/page, `npm run page:build`) served
// on 127.0.0.1 for one run, so a browser window can sit at the table before the Tauri shell exists.
// Local only, read only, and the seat wire still asks for the run's token.
import { execFileSync, spawn } from "node:child_process";
import { createReadStream, existsSync, statSync } from "node:fs";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import path from "node:path";
import { REPO } from "../engine.ts";

export const PAGE_DIR = path.join(REPO, "game/dist/page");
const TYPES: Record<string, string> = { ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css", ".jpg": "image/jpeg", ".png": "image/png", ".webp": "image/webp", ".svg": "image/svg+xml", ".json": "application/json" };

export interface PageHost {
  /** `http://127.0.0.1:<port>`: the one origin the seat wire lets in. */
  origin: string;
  close(): Promise<void>;
}

/** Refuses before the run starts when the page was never built. */
export function pageBuilt(root = PAGE_DIR): Promise<void> {
  if (!existsSync(path.join(root, "index.html")) || !existsSync(path.join(root, "main.js"))) {
    return Promise.reject(new Error(`the page is not built: run npm run page:build first (${path.relative(process.cwd(), root)}/ has no index.html or main.js)`));
  }
  return Promise.resolve();
}

/** Answers a GET with a file of the built page, or 404: read only, nothing outside `root`. */
export function pageHandler(root = PAGE_DIR): (req: IncomingMessage, res: ServerResponse) => void {
  return (req, res) => {
    let url: URL;
    try {
      url = new URL(req.url ?? "/", "http://127.0.0.1");
    } catch {
      res.writeHead(400).end();
      return;
    }
    const file = path.resolve(root, `.${url.pathname}`.replace(/\/$/, "/index.html"));
    if (!file.startsWith(root + path.sep) || !existsSync(file) || !statSync(file).isFile()) {
      res.writeHead(404).end();
      return;
    }
    res.writeHead(200, { "content-type": TYPES[path.extname(file)] ?? "application/octet-stream", "cache-control": "no-store" });
    // A file that goes between the check and the read (a page build during a run) fails this request only.
    createReadStream(file)
      .on("error", () => res.destroy())
      .pipe(res);
  };
}

/** Serves the built page; refuses before the run starts when it was never built. */
export async function servePage(root = PAGE_DIR): Promise<PageHost> {
  await pageBuilt(root);
  const server = createServer(pageHandler(root));
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      const port = typeof address === "object" && address ? address.port : 0;
      resolve({ origin: `http://127.0.0.1:${port}`, close: () => new Promise((done) => server.close(() => done())) });
    });
  });
}

/** Opens the address in the default browser on a Mac; elsewhere the caller prints it. */
export function openInBrowser(url: string): boolean {
  if (process.platform !== "darwin") return false;
  const child = spawn("open", [url], { stdio: "ignore", detached: true });
  child.on("error", () => undefined);
  child.unref();
  return true;
}

/** Puts the text on this Mac's clipboard (Universal Clipboard hands it to the phone); false elsewhere or when it fails. */
export function copyToClipboard(text: string): boolean {
  if (process.platform !== "darwin") return false;
  try {
    execFileSync("pbcopy", [], { input: text, stdio: ["pipe", "ignore", "ignore"], timeout: 2000 });
    return true;
  } catch {
    return false;
  }
}
