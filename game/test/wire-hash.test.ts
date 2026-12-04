// The seat wire's hash covers the events' and prompts' bodies (CON-42): a field changes it, a comment
// does not, and so does a field of a type a body names, however deep. No engine, no model.
import assert from "node:assert/strict";
import { test } from "node:test";
import { bodyTypes, typeSurface } from "../src/seat-wire/schema.ts";

const SOURCE = `// a file
import type { X } from "./x.ts";
/** The event. */
export type TableEvent =
  /** A line. */
  | { kind: "narration"; text: string; at?: (n: number) => string }
  | { kind: "end"; text: string };
export function helper(): void {}
export interface SeatPlace {
  name: string; // the place's name
  plate: string;
}
`;

test("the wire hash reads each exported type's declaration with comments and spacing out", () => {
  const surface = typeSurface(SOURCE);
  assert.deepEqual(surface, ['export type TableEvent = | { kind: "narration"; text: string; at?: (n: number) => string } | { kind: "end"; text: string };', "export interface SeatPlace { name: string; plate: string; }"]);
  assert.deepEqual(typeSurface(SOURCE.replace("/** A line. */", "/** Another word. */").replace("helper", "helper2")), surface, "a comment or a function leaves it");
  assert.notDeepEqual(typeSurface(SOURCE.replace("plate: string;", "plate: string; frame?: number;")), surface, "a field changes it");
});

test("the wire hash follows the types a body names, and the types those name", () => {
  const nested = (state: string) =>
    new Map([
      ["TableEvent", ['export type TableEvent = { kind: "people"; people: Person[] };']],
      ["Person", ["export interface Person { name: string; state: PersonState; }"]],
      ["PersonState", [`export type PersonState = ${state};`]],
      ["Unrelated", ["export type Unrelated = { x: number };"]],
    ]);
  const bodies = bodyTypes(nested('"here" | "dead"'), ["TableEvent"]);
  assert.deepEqual(Object.keys(bodies), ["Person", "PersonState", "TableEvent"], "only the types the body reaches");
  assert.notDeepEqual(bodyTypes(nested('"here" | "dead" | "gone"'), ["TableEvent"]), bodies, "a variant two types down changes it");
  assert.throws(() => bodyTypes(nested('"here"'), ["Missing"]), /declares no Missing/);
});
