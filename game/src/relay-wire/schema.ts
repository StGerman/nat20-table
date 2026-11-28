// The relay wire's hash (CON-34): sent by the device in `hello` and checked here, as the seat wire's
// is, so a device built against another table is refused before any call reaches it.
import { createHash } from "node:crypto";
import { z } from "zod";
import { DeviceMessageSchema, RELAY_VERSION, TableMessageSchema } from "./messages.ts";

export * from "./messages.ts";

/** The wire as JSON Schema: what the Swift relay is built against. */
export function relaySchema(): Record<string, unknown> {
  return { version: RELAY_VERSION, device: z.toJSONSchema(DeviceMessageSchema), table: z.toJSONSchema(TableMessageSchema) };
}

/** The sha256 of the wire's JSON Schema. */
export const RELAY_HASH = createHash("sha256").update(JSON.stringify(relaySchema())).digest("hex");
