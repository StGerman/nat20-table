// The relay wire (CON-34, decision 0105; nat20-app `docs/brief.md` §4, `docs/system-design.md` §4.3):
// the table hands each model call to the player's device, which adds its own ChatGPT token, posts it
// and streams every SSE payload back verbatim. A second WebSocket at `/relay` on the seat's listener,
// read only by the Swift app, never by the page. No message has a field that could carry a token, a
// plan name or a usage figure.
import { z } from "zod";

/** The wire's version: bumped on any change to a message, with the hash. */
export const RELAY_VERSION = 1;

/** A relay closed because another device took its place (one relay per table). */
export const CLOSE_RELAY_REPLACED = 4001;
/** A relay that did not open with a good `hello` in time, or sent what the wire has no word for. */
export const CLOSE_RELAY_REFUSED = 4400;

/** A call's id: `c1`, `c2`, … per run. */
const CallId = z.string().regex(/^c[0-9]{1,9}$/);

/** What the device sends. */
export const DeviceMessageSchema = z.discriminatedUnion("type", [
  /** A relay is here and signed in, built against this wire. */
  z.strictObject({ type: z.literal("hello"), wire: z.int(), hash: z.string().regex(/^[0-9a-f]{64}$/) }),
  /**
   * No token, or its refresh failed: the device dropped the calls it held, and the table waits for a
   * sign-in on the phone; the device says `hello` again once signed in, and the calls go out again.
   */
  z.strictObject({ type: z.literal("signed_out") }),
  /** One SSE `data:` payload of a call, verbatim. */
  z.strictObject({ type: z.literal("event"), id: CallId, data: z.string().max(4_000_000) }),
  /** The call ended: the HTTP status (0 for no answer) and the error's `code` when there was one. */
  z.strictObject({ type: z.literal("done"), id: CallId, status: z.int().min(0).max(599), code: z.string().max(200).optional() }),
]);
export type DeviceMessage = z.infer<typeof DeviceMessageSchema>;

/** What the table sends. */
export const TableMessageSchema = z.discriminatedUnion("type", [
  /** The `hello` was good: the device is the table's relay now. */
  z.strictObject({ type: z.literal("welcome") }),
  /** POST this body as it is to `/v1/responses`, adding only `Authorization`. */
  z.strictObject({ type: z.literal("call"), id: CallId, body: z.record(z.string(), z.unknown()) }),
  /** Abort that call; nothing more is sent for it. */
  z.strictObject({ type: z.literal("cancel"), id: CallId }),
]);
export type TableMessage = z.infer<typeof TableMessageSchema>;
