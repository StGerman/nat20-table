// How a run opens its agents' sessions (AGT-149, Stas 2026-11-28: the table plays on its own Responses
// loop only): every seat on `ResponsesSession`, over the phone's relay or, for benches on this Mac,
// `DirectTransport`.
import type { SessionConfig, TurnSession } from "../turn-session.ts";
import { DirectTransport, readTokenFile } from "./direct.ts";
import { ResponsesSession } from "./session.ts";
import type { ResponsesTransport } from "./transport.ts";

/** The `open` every agent takes: one transport, made on the first session, for the whole run. */
export function sessionOpener(transport: () => ResponsesTransport): (config: SessionConfig) => TurnSession {
  let shared: ResponsesTransport | undefined;
  return (config) => {
    shared ??= transport();
    return new ResponsesSession({ ...config, transport: shared });
  };
}

/** `DirectTransport` from `NAT20_CHATGPT_TOKEN_FILE`, refused before the run when it is not set or not readable. */
export function directFromEnv(env: NodeJS.ProcessEnv = process.env): () => ResponsesTransport {
  const file = env.NAT20_CHATGPT_TOKEN_FILE;
  if (!file) throw new Error("A run on this Mac with no phone needs NAT20_CHATGPT_TOKEN_FILE, the path of a ChatGPT sign-in; with a phone, use npm run play:phone.");
  try {
    readTokenFile(file);
  } catch (error) {
    throw new Error(`NAT20_CHATGPT_TOKEN_FILE: ${error instanceof Error ? error.message : String(error)}`);
  }
  return () => new DirectTransport({ file });
}

/** Whether a model can be posted to `/v1/responses`: a run refuses any other name before it starts. */
export function responsesModel(model: string): boolean {
  return model.startsWith("gpt-");
}
