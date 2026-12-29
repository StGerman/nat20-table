# 0175. The app opens on the story played last, and the phone keeps the list itself

- **Status:** Accepted
- **Date:** 2026-12-29
- **Decided by:** Stas for part 1 (card in the project thread, 2026-12-29 21:27Z); part 3 is his name, picked by Claude at his ask from the two he gave (21:31Z); part 4 is his (card, 21:39Z; Claude recommended B); part 2 is Claude's proposal, taken with the design (card, 21:44Z)

## Context

Stas asked whether the app can show the open tables: where each is, who it is played as, which chapter. Today it keeps one link and shows the Mac's name. On 2026-12-17 he chose an admin list only, with no player-facing screen (CON-105). The seat already tells the phone the title, the hero and the place, and a game with a phone at its seat waits for that phone.

## Options

### 1. The look

#### A. The latest story is the page, the others are lines under it
- Pro: Continue is one tap; with one story, which is all a v1 cloud account has, the screen is not empty.
- Con: the other stories are smaller; a long list scrolls.

#### B. A plain list
- Pro: every story alike; best with many.
- Con: with one story it is a list of one.

#### C. A shelf of paintings, swiped sideways
- Pro: the most beautiful.
- Con: one story in view at a time.

### 2. Where the list comes from

#### A. The phone writes a card while it sits, and the lobby answers only for the account's cloud story
- Pro: no new route on the Mac, nothing dialled when the app opens; the Mac half ships before the cloud.
- Con: only tables this phone sat at; a reinstalled phone forgets its Mac stories, as it forgets the last link today.

#### B. The phone asks every table with its seat token
- Pro: fresh even if another phone took the seat.
- Con: a new route and a dial for each story, to learn what the phone was already told.

#### C. Every table registers with the lobby, as CON-105 plans for Stas
- Pro: one list on every device.
- Con: a home game would need an account and our server; the place would be sent to the lobby for nothing else.

### 3. What the server in front of the games is called

#### A. `nat20-lobby`
- Pro: games already call the server that meets a player before a match and sends them to it a lobby server; short.
- Con: the screen is called a lobby in talk too, so in the docs the screen is "Your stories".

#### B. `nat20-concierge`
- Pro: says that it knows the guests and opens doors for them.
- Con: easy to misspell in a command.

#### C. `nat20-front`, as 0141 has it
- Con: says where it stands, not what it does; Stas: «очень плохой нейминг».

### 4. A cloud story its player has left

#### A. Saves in v1
- Pro: the story waits without a limit and outlives a lost host or a deploy; an account can keep several.
- Con: the largest of the four; v1.0 ships later.

#### B. The Machine sleeps on Fly, with no limit of ours
- Pro: small; a sleeping Machine costs its storage only.
- Con: Fly does not guarantee the snapshot, so now and then a story is lost; not tried with our server.

#### C. The Machine sleeps for a day
- Con: B's risk, and a limit the player has to be told about.

#### D. The game ends after 30 minutes, as in the spec
- Pro: nothing to build.
- Con: a friend who comes back in an hour has lost the story.

## Decision

1 A, 3 A and 4 A. 2 A is proposed. How a save is made and read back gets its own design and record.

## Consequences

- "The front" in 0141 and 0142 reads as the lobby; those records stay as written, and the designs and open rows take the new name. The Fly app is `nat20-lobby`; nothing was deployed under the old name.
- CON-105 stays an admin list; its "No player-facing screen" holds for that row only.
- CON-73 and CON-80 widen: `/open` takes a hero and a story, and the app gets the screen that chooses them. Made heroes move to the account, a gap in 0141's design.
- CON-129 becomes a v1.0 need, and so does the saves half of CON-93. The serverless table in that row stays after v1.0.
- An account keeps many stories, with one table running at a time; the spec's R3 and R6 change with the saves design.

## Revisit when

A player looks for a story the phone does not list, or the saves design finds that a game cannot be brought back from its record.

## Sources

- `docs/design/your-stories-design.md`; the canvas page [Lobby](https://claude.ai/artifact/QdTgMytUhzNxjBbZvYmtXw#page-lobby).
- Decisions 0140, 0141, 0142, 0169; `docs/scope/cloud-deploy-spec.md` R3, R6.
- [Fly: suspend and resume](https://docs.fly.io/reference/suspend-resume), [autostop and autostart](https://docs.fly.io/launch/autostop-autostart); `iroh-relay` 1.7.0, `src/server/clients.rs`.
