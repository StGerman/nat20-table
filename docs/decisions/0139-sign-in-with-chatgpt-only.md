# 0139. Players sign up with their ChatGPT sign-in only; Apple only if App Review asks

- **Status:** Accepted
- **Date:** 2026-12-14
- **Decided by:** Stas (decision card in the thread on the cloud deploy product spec, 2026-12-14 21:09Z). Supersedes the sign-up part of [0128](0128-one-cloud-host-with-sign-up.md); 0128's host and deploy parts stand until the host design pass.

## Context

0128 had players sign up with Apple, then sign in with ChatGPT for the model: two sign-ins in a row on a first open, which Vera may read as being asked twice. The app already signs in with ChatGPT for every model call (0105), and that sign-in gives an ID token. App Store guideline 4.8 asks for an equivalent private sign-in option only when an app uses a third-party or social login for the user's primary account; whether a sign-in the game cannot run without counts is App Review's call.

The app registers as a dynamic client (`client_id=dynamic_agent_client`), so each install has its own client id and the server cannot pin the token's audience to one value.

## Options

### A. ChatGPT sign-in only; its ID token makes the account
- Pro: one sign-in, the one the player needs anyway; no Apple service id or key to set up.
- Con: no audience pin (dynamic client); App Review may still ask for Apple under 4.8.

### B. Sign in with Apple for the account, ChatGPT for the model (0128)
- Pro: satisfies 4.8 by itself; Apple's audience is our bundle ids.
- Con: two sign-ins on the first open; an Apple service id and key to run.

### C. Both offered from the start
- Pro: no App Review round trip.
- Con: the cost of A and B together, for a case that may never come.

## Decision

A. Before the ChatGPT sign-in the app asks the server for a fresh nonce, which the server keeps for a few minutes and accepts once; the app puts it in the sign-in request. At sign-up the app posts the resulting ID token; the server verifies its signature against the issuer's published keys, then checks issuer, expiry and that the token's nonce is one it issued and has not yet consumed, consumes it, and exchanges the token for our own account token. The ChatGPT access token never reaches the server. Sign in with Apple is added as a second option only if App Review asks for it under guideline 4.8.

## Consequences

- The account record keys on the ChatGPT ID token's subject instead of Apple's `sub`; the rest of 0128's account (`id`, email, display name, `last_seen`, `tables_opened`, deletion) is unchanged. `SignUp` carries a ChatGPT ID token, not an Apple identity token (CON-73, CON-79).
- With no audience pin, a valid ID token issued to any client could make an account. Acceptable for an account whose only use is telemetry; the signature check stops a forged token and the single-use server nonce stops a replayed one.
- The product spec's R1 already states this (`docs/scope/cloud-deploy-spec.md`).

## Revisit when

- App Review asks for Sign in with Apple under 4.8: add it as a second option.
- The app reaches Android or the web, or OpenAI changes how ID tokens are issued to dynamic clients.

## Sources

- `docs/scope/cloud-deploy-spec.md` R1 and its "Decided" note; `docs/design/cloud-deploy-design.md` §2.1; decisions 0105, 0128.
- App Store Review Guidelines 4.8; OpenAI Sign in with ChatGPT developer docs (dynamic client registration).
