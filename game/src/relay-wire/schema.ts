// The relay wire's hash (CON-34): sent by the device in `hello` and checked here, as the seat wire's
// is, so a device built against another table is refused before any call reaches it. Made from
// nat20-seat-contract by `npm run gen` (CON-48), as the seat wire's is.
import { WIRES } from "../seat-wire/schema.ts";
import { RELAY_VERSION } from "./messages.ts";

export * from "./messages.ts";

if (WIRES.relay.version !== RELAY_VERSION) throw new Error(`relay wire ${RELAY_VERSION} here, ${WIRES.relay.version} in the contract crate: run npm run gen`);

/** The relay wire's hash. */
export const RELAY_HASH = WIRES.relay.hash;
