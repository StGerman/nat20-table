// How a Responses call that did not answer 200 ends a turn (AGT-149, design §4.1). The device has
// already refreshed and retried a 401 once (CON-35), so a 401 here is a stop; a server error or no
// answer is tried again a few times; a 400 is a bug of ours. (An expired token also gets a 400, so
// `DirectTransport` refreshes one before the call and reports a failed refresh as a 401.)
import { ConnectionLost, LoginExpired, PlanNotEligible, UsageLimitReached } from "../../errors.ts";
import type { CallEnd } from "./transport.ts";

/** Waits before each try again after a server error, a rate limit or no answer: three more tries, then the turn fails. */
export const RETRY_DELAYS_MS = [1000, 4000, 16000];

/** The codes that stop the run, with the status each is told as: the plan's window is spent, or the plan cannot share. */
export const STOP_CODES: Readonly<Record<string, number>> = {
  subscription_sharing_usage_limit_exceeded: 429,
  subscription_sharing_user_not_eligible: 403,
};

/** Whether a call that ended so is worth sending again: no answer, a server error, or a rate limit that is not the plan's. */
export function retryable(end: CallEnd): boolean {
  if (end.code !== undefined && end.code in STOP_CODES) return false;
  return end.status === 0 || end.status === 429 || end.status >= 500;
}

/** The error a turn fails with when its call ended so and is not tried again. */
export function errorOf(agent: string, end: CallEnd, signInFix?: string): Error {
  if (end.status === 401) return new LoginExpired(`ChatGPT answered 401${end.code ? ` ${end.code}` : ""}`, signInFix);
  if (end.code === "subscription_sharing_usage_limit_exceeded") return new UsageLimitReached(end.resetsAt);
  if (end.code === "subscription_sharing_user_not_eligible") return new PlanNotEligible();
  if (end.status === 0 || end.status === 429 || end.status >= 500) return new ConnectionLost(`${agent}: no answer from the model (${end.status || "no connection"})`);
  return new Error(`${agent}: the model refused the request (${end.status}${end.code ? ` ${end.code}` : ""}${end.message ? `: ${end.message}` : ""})`);
}
