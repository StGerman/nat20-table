// `DirectTransport` (decision 0105, design §4.2): posts from this Mac with a developer's own ChatGPT
// token, for benches and all-AI runs. A developer tool, never shipped, never the default, never with a
// phone at the table (the phone is the relay then). The token comes from a file the run names by path;
// the path, never the token, is all a run records.
import { readFileSync, writeFileSync } from "node:fs";
import type { CallEnd, ResponsesCall, ResponsesTransport } from "./transport.ts";

export const RESPONSES_URL = "https://api.openai.com/v1/responses";
const TOKEN_URL = "https://auth.openai.com/api/accounts/oauth/token";

/** The sign-in a developer keeps on their Mac: what the Mac sign-in spike wrote. */
export interface TokenFile {
  access_token: string;
  refresh_token?: string;
  client_id?: string;
}

export interface DirectOptions {
  /** The token file (`NAT20_CHATGPT_TOKEN_FILE`). */
  file: string;
  /** Where to post; a test points it at the fake server. */
  url?: string;
  fetch?: typeof fetch;
}

export class DirectTransport implements ResponsesTransport {
  readonly signInFix = "Refresh the ChatGPT sign-in in NAT20_CHATGPT_TOKEN_FILE, then start the run again.";
  private readonly options: DirectOptions;
  private readonly fetch: typeof fetch;
  private refreshing: Promise<boolean> | undefined;
  /** The access token the last refresh of this transport wrote. */
  private issued: string | undefined;

  constructor(options: DirectOptions) {
    this.options = options;
    this.fetch = options.fetch ?? fetch;
  }

  post(body: object, signal: AbortSignal): ResponsesCall {
    let finish: (end: CallEnd) => void = () => undefined;
    const done = new Promise<CallEnd>((resolve) => (finish = resolve));
    const self = this;
    async function* events(): AsyncGenerator<string> {
      // A token past its expiry gets a 400, not a 401, from the API (bench 2026-12-03): refresh it
      // first, and stop as a sign-in when that fails. A token this transport was just given is never
      // refreshed again here, so a clock running ahead can't spend the refresh token on every call.
      if (signal.aborted) throw signal.reason;
      const stale = self.read().access_token;
      if (stale !== self.issued && expired(stale) && !(await self.refresh(stale))) return finish({ status: 401 });
      const sent = self.read().access_token;
      let response = await self.send(body, signal);
      // One refresh and one try again on a 401, as the device does (CON-35).
      if (response?.status === 401) {
        await response.body?.cancel();
        if (await self.refresh(sent)) response = await self.send(body, signal);
      }
      if (!response) return finish({ status: 0 });
      if (response.status !== 200 || !response.body) return finish(await endOf(response));
      try {
        yield* sseData(response.body);
      } catch (error) {
        // The connection dropped mid-stream: no answer, tried again like one that never came.
        if (signal.aborted) throw signal.reason;
        return finish({ status: 0, message: error instanceof Error ? error.message : String(error) });
      }
      finish({ status: 200 });
    }
    return { events: events(), done };
  }

  private async send(body: object, signal: AbortSignal): Promise<Response | undefined> {
    const token = this.read().access_token;
    if (signal.aborted) throw signal.reason;
    try {
      return await this.fetch(this.options.url ?? RESPONSES_URL, {
        method: "POST",
        headers: { authorization: `Bearer ${token}`, "content-type": "application/json", accept: "text/event-stream" },
        body: JSON.stringify(body),
        signal,
      });
    } catch (error) {
      if (signal.aborted) throw signal.reason;
      return undefined;
    }
  }

  /**
   * Refreshes the token file's access token when `rejected` got a 401 or is past its expiry; false
   * when it cannot. Every
   * agent shares one transport, so a 401 that several calls get at once spends the rotating refresh
   * token once: the others wait on the same refresh, and one that comes after it finds a new token.
   */
  private refresh(rejected: string): Promise<boolean> {
    if (this.read().access_token !== rejected) return Promise.resolve(true);
    this.refreshing ??= this.refreshOnce().finally(() => (this.refreshing = undefined));
    return this.refreshing;
  }

  private async refreshOnce(): Promise<boolean> {
    try {
      return await this.refreshFile();
    } catch {
      // An unreadable or unwritable token file is a sign-in that can't be refreshed, never a hang.
      return false;
    }
  }

  private async refreshFile(): Promise<boolean> {
    const kept = this.read();
    if (!kept.refresh_token || !kept.client_id) return false;
    const form = new URLSearchParams({ grant_type: "refresh_token", client_id: kept.client_id, refresh_token: kept.refresh_token, resource: "https://api.openai.com/v1" });
    const response = await this.fetch(TOKEN_URL, { method: "POST", headers: { "content-type": "application/x-www-form-urlencoded" }, body: form }).catch(() => undefined);
    if (!response || response.status !== 200) return false;
    const grant = (await response.json().catch(() => ({}))) as { access_token?: string; refresh_token?: string };
    if (!grant.access_token) return false;
    writeFileSync(this.options.file, JSON.stringify({ ...kept, access_token: grant.access_token, refresh_token: grant.refresh_token ?? kept.refresh_token }), { mode: 0o600 });
    this.issued = grant.access_token;
    return true;
  }

  private read(): TokenFile {
    return readTokenFile(this.options.file);
  }
}

/**
 * Whether an access token is a JWT whose `exp` is less than a minute away. A token that is not a
 * JWT is left to the 401 path.
 */
export function expired(token: string, now = Date.now()): boolean {
  try {
    const exp = (JSON.parse(Buffer.from(token.split(".")[1] ?? "", "base64url").toString("utf8")) as { exp?: unknown }).exp;
    return typeof exp === "number" && exp * 1000 < now + 60_000;
  } catch {
    return false;
  }
}

/** The token file, refused when it is missing or has no access token (before the run, `directFromEnv`). */
export function readTokenFile(file: string): TokenFile {
  let kept: Partial<TokenFile>;
  try {
    kept = JSON.parse(readFileSync(file, "utf8")) as Partial<TokenFile>;
  } catch (error) {
    // Never the parser's own message: it quotes the start of the file, which can be a token.
    throw new Error(`${file} ${(error as NodeJS.ErrnoException).code === "ENOENT" ? "does not exist" : "is not a JSON sign-in"}`);
  }
  if (typeof kept.access_token !== "string" || kept.access_token === "") throw new Error(`${file} has no access_token`);
  return kept as TokenFile;
}

/** A refused call's status and its error's code, never anything about the account. */
async function endOf(response: Response): Promise<CallEnd> {
  const body = (await response.json().catch(() => ({}))) as { error?: { code?: string; message?: string } };
  return { status: response.status, ...(body.error?.code ? { code: body.error.code } : {}), ...(body.error?.message ? { message: body.error.message } : {}) };
}

/** Each SSE event's `data:` payload, its lines joined, verbatim. */
export async function* sseData(stream: ReadableStream<Uint8Array>): AsyncGenerator<string> {
  const decoder = new TextDecoder();
  let buffer = "";
  for await (const chunk of stream) {
    // Line ends are made plain on the whole buffer, so a CRLF split between two chunks still ends an event.
    buffer = (buffer + decoder.decode(chunk, { stream: true })).replace(/\r\n/g, "\n");
    let end: number;
    while ((end = buffer.indexOf("\n\n")) >= 0) {
      const event = buffer.slice(0, end);
      buffer = buffer.slice(end + 2);
      const data = event.split("\n").filter((line) => line.startsWith("data:")).map((line) => line.slice(5).replace(/^ /, ""));
      if (data.length > 0) yield data.join("\n");
    }
  }
  // A last event with no blank line after it.
  buffer = (buffer + decoder.decode()).replace(/\r\n/g, "\n");
  const data = buffer.split("\n").filter((line) => line.startsWith("data:")).map((line) => line.slice(5).replace(/^ /, ""));
  if (data.length > 0) yield data.join("\n");
}
