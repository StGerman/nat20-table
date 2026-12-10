// The TS table speaks only what nat20-seat-contract declares (CON-48): its own seat and relay
// messages, with the `TableEvent`, `HumanPrompt` and `PlayerIntent` inside them, are checked both
// ways against the types generated from the contract crate, so `tsc -p game` fails when a key, a
// variant or a value is on one side only, or a key the contract requires is optional or missing here.
// The wires' hashes are made from the contract crate alone, so this check is what keeps the TS table
// inside them. A compile-time check only: nothing here runs.
import type * as Contract from "../../packages/engine-client/src/generated/seat.ts";
import type { DeviceMessageSchema, TableMessage } from "../src/relay-wire/messages.ts";
import type { HostMessage, PageMessage } from "../src/seat-wire/messages.ts";
import type { HumanPrompt, PlayerIntent, TableEvent } from "../src/table/types.ts";
import type { z } from "zod";

/** `true` only when `A` and `B` are the same type. */
type Same<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;

/** Whether `H` is one of the types in `Seen` (identity, not assignability). */
type Has<Seen extends unknown[], H> = Seen extends [infer F, ...infer R] ? (Same<F, H> extends true ? true : Has<R, H>) : false;

/** The union members of `G` with the same tag as `H` (the engine's `view` and `scope`, a message's `type`, else `kind`), or `G` itself when `H` has none. A roll has both `view` and `kind`: `view` is its tag. */
type Peer<H, G> = H extends { view: infer V }
  ? Extract<G, { view: V }>
  : H extends { scope: infer S }
    ? Extract<G, { scope: S }>
    : H extends { type: infer T }
      ? Extract<G, { type: T }>
      : H extends { kind: infer K }
        ? Extract<G, { kind: K }>
        : G;

/** The keys of `T` that are not optional. */
type RequiredKeys<T> = { [K in keyof T]-?: object extends Pick<T, K> ? never : K }[keyof T];

/**
 * `true` when every value of `H` is a value of `G`, `H` names no key `G` lacks and requires every key
 * `G` requires, at any depth; else the first differences. `null` in `G` marks a field the contract may
 * leave out.
 */
type Fits<H, G, Seen extends unknown[] = []> = [H] extends [never]
  ? true
  : H extends readonly (infer E)[]
    ? NonNullable<G> extends readonly (infer F)[]
      ? Fits<E, F, Seen>
      : ["array where the contract has", G]
    : H extends object
      ? Has<Seen, H> extends true
        ? true
        : FitsObject<H, Peer<H, NonNullable<G>>, [...Seen, H]>
      : [H] extends [NonNullable<G>]
        ? true
        : ["value", H, "not in", G];

type FitsObject<H, G, Seen extends unknown[]> = [G] extends [never]
  ? ["no contract variant for", H]
  : [Exclude<keyof H, keyof G>] extends [never]
    ? [Exclude<RequiredKeys<G>, RequiredKeys<H>>] extends [never]
      ? AllTrue<{ [K in keyof H]-?: K extends keyof G ? Fits<NonNullable<H[K]>, G[K], Seen> : never }>
      : ["keys the contract requires and the table may leave out", Exclude<RequiredKeys<G>, RequiredKeys<H>>]
    : ["keys the contract lacks", Exclude<keyof H, keyof G>];

type AllTrue<T> = Exclude<T[keyof T], true> extends never ? true : Exclude<T[keyof T], true>;

/** `true` only when every member of the union `T` is `true`; else the members that are not. */
type Ok<T> = [Exclude<T, true>] extends [never] ? true : Exclude<T, true>;

/** Every tag of `G` but its catch-all is made by `H`: the contract declares nothing the table never makes. */
type Covers<H, G, Tag extends string> = [Exclude<Exclude<G[Tag & keyof G], "unknown">, H[Tag & keyof H]>] extends [never]
  ? true
  : ["the table never makes", Exclude<Exclude<G[Tag & keyof G], "unknown">, H[Tag & keyof H]>];

/** The seat wire as the TS table sends it: its event and prompt are the table's own types (the zod schema leaves them loose). */
type Host =
  | Exclude<HostMessage, { type: "event" | "ask" }>
  | (Omit<Extract<HostMessage, { type: "event" }>, "event"> & { event: TableEvent })
  | (Omit<Extract<HostMessage, { type: "ask" }>, "prompt"> & { prompt: HumanPrompt });

type DeviceMessage = z.infer<typeof DeviceMessageSchema>;

export const events: [Ok<Fits<TableEvent, Contract.TableEvent>>, Covers<TableEvent, Contract.TableEvent, "kind">] = [true, true];
export const prompts: [Ok<Fits<HumanPrompt, Contract.HumanPrompt>>, Covers<HumanPrompt, Contract.HumanPrompt, "kind">] = [true, true];
export const intents: [Ok<Fits<PlayerIntent, Contract.PlayerIntent>>, Covers<PlayerIntent, Contract.PlayerIntent, "kind">] = [true, true];
export const host: [Ok<Fits<Host, Contract.HostMessage>>, Covers<Host, Contract.HostMessage, "type">] = [true, true];
export const page: [Ok<Fits<PageMessage, Contract.PageMessage>>, Covers<PageMessage, Contract.PageMessage, "type">] = [true, true];
export const device: [Ok<Fits<DeviceMessage, Contract.DeviceMessage>>, Covers<DeviceMessage, Contract.DeviceMessage, "type">] = [true, true];
export const table: [Ok<Fits<TableMessage, Contract.TableMessage>>, Covers<TableMessage, Contract.TableMessage, "type">] = [true, true];
