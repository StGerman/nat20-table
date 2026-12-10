// The seat wire's hash (AGT-141, decision 0090), made from nat20-seat-contract by `npm run gen`
// (`cargo run -p xtask -- gen`, CON-48) into `generated/nat20-seat.wires.json`; the page's build
// writes it in. The table's own event and prompt types are kept inside the contract crate's by
// `game/test/seat-types.ts`, so the hash covers what this table sends.
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { WIRE_VERSION } from "./messages.ts";

export * from "./messages.ts";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");

/** Both wires' versions and hashes, as the contract crate makes them. */
export const WIRES: { seat: { version: number; hash: string }; relay: { version: number; hash: string } } = JSON.parse(
  readFileSync(path.join(ROOT, "generated/nat20-seat.wires.json"), "utf8"),
);
if (WIRES.seat.version !== WIRE_VERSION) throw new Error(`seat wire ${WIRE_VERSION} here, ${WIRES.seat.version} in the contract crate: run npm run gen`);

/** The seat wire's hash, sent in `hello`. */
export const WIRE_HASH = WIRES.seat.hash;
