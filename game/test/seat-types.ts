// The TS table sends only what nat20-seat-contract declares (CON-48): its own `TableEvent`,
// `HumanPrompt` and `PlayerIntent` are checked against the types generated from the contract crate,
// so `tsc -p game` fails when a field, a variant or a value is added on one side only. The wire's hash
// is made from the contract crate alone, so this check is what keeps the TS table's events inside it.
// A compile-time check only: nothing here runs.
import type * as Contract from "../../packages/engine-client/src/generated/seat.ts";
import type { HumanPrompt, PlayerIntent, TableEvent } from "../src/table/types.ts";

/** The union members of `G` with the same tag as `H` (the engine's `view` and `scope`, else `kind`), or `G` itself when `H` has none. A roll has both `view` and `kind`: `view` is its tag. */
type Peer<H, G> = H extends { view: infer V }
  ? Extract<G, { view: V }>
  : H extends { scope: infer S }
    ? Extract<G, { scope: S }>
    : H extends { kind: infer K }
      ? Extract<G, { kind: K }>
      : G;

/**
 * `true` when every value of `H` is a value of `G` and `H` names no key `G` lacks, at any depth; else
 * the path to the first difference. `null` in `G` only marks a field the contract may leave out.
 */
type Fits<H, G, Seen = never> = [H] extends [never]
  ? true
  : H extends readonly (infer E)[]
    ? NonNullable<G> extends readonly (infer F)[]
      ? Fits<E, F, Seen>
      : ["array where the contract has", G]
    : H extends object
      ? [H] extends [Seen]
        ? true
        : FitsObject<H, Peer<H, NonNullable<G>>, Seen | H>
      : [H] extends [NonNullable<G>]
        ? true
        : ["value", H, "not in", G];

type FitsObject<H, G, Seen> = [G] extends [never]
  ? ["no contract variant for", H]
  : Exclude<keyof H, keyof G> extends never
    ? AllTrue<{ [K in keyof H]-?: K extends keyof G ? Fits<NonNullable<H[K]>, G[K], Seen> : never }>
    : ["keys the contract lacks", Exclude<keyof H, keyof G>];

type AllTrue<T> = Exclude<T[keyof T], true> extends never ? true : Exclude<T[keyof T], true>;

/** `true` only when every member of the union `T` is `true`; else the members that are not. */
type Ok<T> = [Exclude<T, true>] extends [never] ? true : Exclude<T, true>;

/** Every `kind` of `G` but its catch-all is sent by `H`: the contract declares nothing the table never makes. */
type Covers<H extends { kind: string }, G extends { kind: string }> =
  Exclude<Exclude<G["kind"], "unknown">, H["kind"]> extends never ? true : ["kinds the table never sends", Exclude<G["kind"], H["kind"] | "unknown">];

export const events: [Ok<Fits<TableEvent, Contract.TableEvent>>, Covers<TableEvent, Contract.TableEvent>] = [true, true];
export const prompts: [Ok<Fits<HumanPrompt, Contract.HumanPrompt>>, Covers<HumanPrompt, Contract.HumanPrompt>] = [true, true];
export const intents: [Ok<Fits<PlayerIntent, Contract.PlayerIntent>>, Covers<PlayerIntent, Contract.PlayerIntent>] = [true, true];
