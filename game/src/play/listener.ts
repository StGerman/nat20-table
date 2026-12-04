// One listener for a table the phone sits at (CON-34; StGerman/nat20-app `docs/system-design.md`
// §4.4): one HTTP server, one port, serving the built page and handing each WebSocket upgrade to the
// wire its path names. The app loads the page from here, so the page and the server always come
// from one build and the seat wire's hash always matches.
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import type { Duplex } from "node:stream";
import { lanAddresses } from "../seat-wire/web-seat.ts";
import { PAGE_DIR, pageBuilt, pageHandler } from "./page-host.ts";

/** The request's URL, or undefined for a request-target `URL` cannot read: such a request is dropped, never thrown on. */
export function requestUrl(req: IncomingMessage): URL | undefined {
  try {
    return new URL(req.url ?? "/", "http://127.0.0.1");
  } catch {
    return undefined;
  }
}

/** Takes one upgrade request: answers it, or destroys the socket. */
export type Upgrade = (req: IncomingMessage, socket: Duplex, head: Buffer) => void;

/** The path whose upgrade goes to the route named `DEFAULT_ROUTE` when no route has it exactly. */
export const DEFAULT_ROUTE = "*";

export interface TableListener {
  readonly port: number;
  /** The origins a page loaded from this listener sends: one per address it is reached at. */
  readonly origins: readonly string[];
  /** Hands upgrades on `path` (exact, query aside) to `upgrade`; `DEFAULT_ROUTE` takes the rest. */
  route(path: string, upgrade: Upgrade): void;
  /** Hands HTTP requests whose path starts with `prefix` to `handler` instead of the page's files (`/art/`, CON-42). */
  serve(prefix: string, handler: (req: IncomingMessage, res: ServerResponse) => void): void;
  close(): Promise<void>;
}

export interface ListenOptions {
  /** `127.0.0.1` (default), or `0.0.0.0` for the home network (`--seat-lan`). */
  host?: string;
  /** 0 (default) takes a free one. */
  port?: number;
  /** The built page; `game/dist/page` by default. */
  pageDir?: string;
}

/** Starts the listener; refuses before the run starts when the page was never built. */
export async function listenTable(options: ListenOptions = {}): Promise<TableListener> {
  const root = options.pageDir ?? PAGE_DIR;
  await pageBuilt(root);
  const routes = new Map<string, Upgrade>();
  const served = new Map<string, (req: IncomingMessage, res: ServerResponse) => void>();
  const page = pageHandler(root);
  const server = createServer((req, res) => {
    const pathname = requestUrl(req)?.pathname ?? "";
    const handler = [...served].find(([prefix]) => pathname.startsWith(prefix))?.[1];
    (handler ?? page)(req, res);
  });
  server.on("upgrade", (req: IncomingMessage, socket: Duplex, head: Buffer) => {
    const url = requestUrl(req);
    const upgrade = url && (routes.get(url.pathname) ?? routes.get(DEFAULT_ROUTE));
    if (upgrade) upgrade(req, socket, head);
    else socket.destroy();
  });
  const host = options.host ?? "127.0.0.1";
  const port = await new Promise<number>((resolve, reject) => {
    server.once("error", reject);
    server.listen(options.port ?? 0, host, () => {
      // After startup a server error is logged, never thrown: the table goes on without a window.
      server.off("error", reject);
      server.on("error", (error) => console.error(`table listener: ${error.message}`));
      const address = server.address();
      resolve(typeof address === "object" && address ? address.port : 0);
    });
  });
  const addresses = host === "0.0.0.0" ? ["127.0.0.1", "localhost", ...lanAddresses()] : [host];
  return {
    port,
    origins: addresses.map((address) => `http://${address}:${port}`),
    route: (path, upgrade) => void routes.set(path, upgrade),
    serve: (prefix, handler) => void served.set(prefix, handler),
    close: () =>
      new Promise((resolve) => {
        server.closeAllConnections();
        server.close(() => resolve());
      }),
  };
}

/**
 * The link the Fine Print app takes (nat20-app design §4.4): where the table is, the seat's token, and
 * the relay's when the phone carries the model calls. The app keeps the relay token in Swift; the
 * page's address never has it.
 */
export function tableLink(host: string, port: number, token: string, relay?: string): string {
  const query = new URLSearchParams({ host, port: String(port), token, ...(relay ? { relay } : {}) });
  return `fineprint://table?${query.toString()}`;
}
