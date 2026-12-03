// Which loop a run's agents play on (AGT-149, design §3): the Claude loop (`AgentSession`, the default,
// so the benches and `play:demo` run as before) or the table's own Responses loop over a transport.
import type { SessionConfig, TurnSession } from "../sdk-session.ts";
import { DirectTransport, readTokenFile } from "./direct.ts";
import { ResponsesSession } from "./session.ts";
import type { ResponsesTransport } from "./transport.ts";

export const LOOPS = ["claude", "responses"] as const;
export type Loop = (typeof LOOPS)[number];

/** The `open` an agent takes, or undefined for the Claude loop (each agent's own default). */
export function sessionOpener(loop: Loop, transport: () => ResponsesTransport): ((config: SessionConfig) => TurnSession) | undefined {
  if (loop === "claude") return undefined;
  let shared: ResponsesTransport | undefined;
  return (config) => {
    shared ??= transport();
    return new ResponsesSession({ ...config, transport: shared });
  };
}

/** `DirectTransport` from `NAT20_CHATGPT_TOKEN_FILE`, refused before the run when it is not set. */
export function directFromEnv(env: NodeJS.ProcessEnv = process.env): () => ResponsesTransport {
  const file = env.NAT20_CHATGPT_TOKEN_FILE;
  if (!file) throw new Error("--loop responses with --transport direct needs NAT20_CHATGPT_TOKEN_FILE: the path of a ChatGPT sign-in on this Mac.");
  try {
    readTokenFile(file);
  } catch (error) {
    throw new Error(`NAT20_CHATGPT_TOKEN_FILE: ${error instanceof Error ? error.message : String(error)}`);
  }
  return () => new DirectTransport({ file });
}

/** Whether a model can be posted to `/v1/responses`: the Responses loop refuses a Claude name before the run. */
export function responsesModel(model: string): boolean {
  return model.startsWith("gpt-");
}
