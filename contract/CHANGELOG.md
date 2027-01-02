# Contract changelog

Every change to `crates/nat20-api-contract` gets a line here with the new `CONTRACT_VERSION` (CLAUDE.md Rule 1, Rule 2).
Within major 1, changes are additive only. Nothing is released yet, so versions carry a `-dev.N` suffix until v1 is complete (CON-2).

## A host of many games (CON-168, 2027-01-02)
- New (protocol §10.3): the routes the lobby calls on a host, `POST /games`, `GET /games` and `DELETE /games/{table}`, with `HostedGame`, `HostGames` and `HostError`. New fixture `contract/seat/host/games.jsonl`.
- No app sees them: the hashes of the seat, relay and agent wires are unchanged, and a game's own calls to the lobby are as they were.

## The newest table an app can talk to (CON-167, 2027-01-02)
- Additive (protocol §10.1): `POST /open?wires=<id>` (`OpenQuery`) and the refusal `other_build` (409). The id is the new `cloud` in `generated/nat20-seat.wires.json`, one sha256 over the seat, relay and agent hashes; the app has it as `Lobby.wires`.
- A new line in `contract/seat/lobby/refused.jsonl`. The hashes of the seat, relay and agent wires are unchanged.

## 1.0.0-dev.138, any creature the party can face (API-132, 2027-01-02)
- Additive (protocol §4.10): `bestiary`, the SRD's stat blocks with their Challenge Ratings and Experience Points; `place_creature` gains `capped`, which refuses a creature above the party's level or a foe over the SRD's High budget for it, and says what fits.
- New fixture `bestiary.jsonl`. It holds no list, which grows with core. Recorded again: `errors.jsonl`, whose list of commands gains this one.
- The seat wire is unchanged.

## 1.0.0-dev.137, foes give up, run or come to terms one by one (API-131, 2027-01-02)
- Additive (protocol §4.4): `stand_down{handles, how: yield | run, why}`; `end_combat` gains `why`, with which a `truce` waits for no quiet round; the DM's `EncounterView` gains `running_away`; an `on_end` rule's `when` gains `ran{who?}` and `agreed`, and several of its rules may write one deed (a fight for a captive is remembered as that whether the foes gave up, ran or died).
- Behaviour, and a change of meaning: `won` holds only when nobody of the other side gave up or ran; it held for any party win. `surrender{yielded}` holds for whoever gave up during the fight too, and needs no surrender condition in the scene: each name must be a participant, where it had to be in the condition (fewer `bad_scene`). `awaiting: combat_over` carries the reason in the event; it always said `side_down`. `because: {kind: down}` counts a foe that ran.
- New fixture `stand_down.jsonl`, with the scene `stand_down_yard`, two of whose rules write one deed. Recorded again, for their messages only: `errors.jsonl`, whose list of commands gains this one, `truce.jsonl` and `word_won.jsonl`.
- The seat wire is unchanged: `why` is in no event, and a foe that leaves is told by `surrendered` and `fled`.

## 1.0.0-dev.136, a foe can be urged, and Advantage names its fact (API-130, 2027-01-02)
- Additive (protocol §4.3): `request_check` gains the check kind `influence{target, skill, much_to_lose?}`, whose DC the engine sets, and `because`, the fact that gives Advantage: a check that succeeded, one of the target's side who is out of it, or being twice their number. The engine checks the fact. A saved scene's creature gains `unmoved`.
- Behaviour: `request_check` is served in a fight, where an ability check takes the actor's action on its own turn; it was `not_implemented`. A check's log entries carry the round.
- New fixture `word_won.jsonl`, with the scene `word_won_yard`.
- The seat wire is unchanged: an `influence` roll's `dc_source` is `rule`.

## 1.0.0-dev.135, a scene carried into another (API-129, 2027-01-02)
- Additive (protocol §2): `carry_scene{scene_id}`, by which the checks, hazards and endings of a scene the party passed by work in the loaded one, once; a saved scene (`save_roster`, `resume`) gains `endings` and `carried`.
- Behaviour: a person placed with `place_creature` who is free and on their feet goes home when the party leaves; one the party left tied, yielded or down in another scene can't be placed (`rejected`, the new reason `person_kept`). An ending reached in a scene stays reached in the session that goes on from a save.
- New fixture `scene_carried.jsonl`, with the scene `left_ford`. Recorded again: `scene_as_left_people.jsonl`, whose saved scene now names the ending reached, and `errors.jsonl`, whose list of commands gains this one.
- The seat wire is unchanged.

## 1.0.0-dev.134, a scene the party comes back to stands as they left it (API-128, 2027-01-02)
- Additive (protocol §2, §2.1, §4.15): `load_scene`'s result gains an optional `again`; `save_roster`'s gains `scenes` and `came_to`, and `new_session{resume}` takes both; a scene file gains `on_load_with`, and a scene creature `with`, the person who must come along for the deed to be written or the creature to be there.
- Behaviour, in a session with no campaign: a scene loaded again stands as the party left it, its dead dead, its foes wounded, tied or gone, its things where they lie, its checks and fights spent, and `stands` is not rolled again. Until now it was set up afresh from its file. A creature taken along may be carried back into the scene that first placed it (it was `bad_scene`).
- New fixture `scene_as_left.jsonl`, with the scenes `left_yard`, `left_cellar` and `left_home`, and `scene_as_left_people.jsonl`, with `left_hall`: somebody freed, healed or given something elsewhere is so wherever an earlier visit left them, and one of the party who stayed behind keeps their level, and a save on a second visit has the scene as it stands then, so a torch picked up is not there twice. Recorded again: `hurt_person.jsonl`, whose green now takes a party in; `carry.jsonl`, whose refusal of a carried creature the scene also places now asks for a scene not yet visited; `margin_notes.jsonl`, `roster_dead.jsonl`, `site.jsonl` and `site_deeds.jsonl`, whose saves now hold the scenes left.
- `save_roster` also writes down the scene a session stands in when the party brought somebody its file doesn't place, such as a prisoner: a session that goes on has them there.
- The seat wire is unchanged.

## The player's own hero in the cloud, and agent wire 5 (CON-129, CON-144, 2027-01-01)
- Agent wire 5 (protocol §10): the arrivals book's clerk is an agent of his table, `clerk`, woken with the new kind `book`; his prompt is in the table's pack. The wire's version and hash change, so the app needs the phone library of this table. His link now carries `peer`, `via` and `pass`, and the book is visited from any network; `contract/seat/arrivals.jsonl` is the book with no model and is unchanged.
- Additive (protocol §10.1): `GET /heroes`, `GET /art/{path}` and the refusal `hero_busy` (409).
- Additive (protocol §10.2): `POST /games/{table}/hero` with `GameHero`; `GameStore.hero`; `GameLeft.hero`. Removed before any Machine ran: `GamePlay::Story.hero`, which `GameStore.hero` says.
- New lines in `contract/seat/lobby/story.jsonl` and `machine.jsonl`. The hashes of the seat and relay wires are unchanged.

## The lobby and a game's Machine: where a story is kept (CON-76, CON-150, 2027-01-01)
- Additive (protocol §10.2): `POST /games/{table}/store` gives the Machine what it writes its story with and where it reads it from, `GameStore` and `UploadForm`.
- Removed before any Machine ran: `GamePlay::Story.from`. The lobby knows which opening is the newest, so the order names none.
- `contract/seat/lobby/machine.jsonl` shows the refusal; the rest is in `crates/nat20-lobby/tests/`. The hashes of the seat, relay and agent wires are unchanged.

## Engine contract unchanged, a captive gets no credit for the walk home (MAP-94, 2027-01-01)
- No wire type changes. Behaviour (protocol §2.1): an `on_load` deed is `by` those carried in who are of the party's side. Until now it named everyone in `load_scene{party}`, so a goblin led home captive was remembered as one of those who saved Wenna.
- Recorded again: `tied_person.jsonl`, where a freed apprentice was credited with bringing himself home.
- The seat wire is unchanged.

## The lobby and a game's Machine, a new wire (CON-77, 2027-01-01)
- Additive (protocol §10.2, `nat20-seat-contract::machine`): the order a cloud table's Machine is started with, and its two calls back, `POST /games/{table}/ready` and `POST /games/{table}/left`. Server to server: the app has none of it.
- New fixture `contract/seat/lobby/machine.jsonl`.
- `run.json` may name the `account` a cloud table played for. The engine contract and the hashes of the seat, relay and agent wires are unchanged.

## Seat wire, a place as a model, and its hour (CON-159, 2027-01-01)
- Additive (protocol §10): a `situation`'s `place` gains `model`, the place for a window that draws it itself (its ground's one picture, its solids in feet, their skins, its lamps and what lies around), and `hour`, `morning`, `day`, `evening` or `night`. Both may be absent. Nothing is sent about the people.
- Behaviour: `daylight` is `night` exactly when `hour` is. A run with no world clock takes the hour from the scene, which may now state one, so such a scene can be by night; until now it was always day. A turn of the hour sends the place again also when it has no painted plan.
- The art route serves `ground/<world>/<file>` and `skins/<world>/<file>` once a place's model named them.
- Records: a place record reads an optional `model` and then needs no painted plans; a world's skins are listed in `places/skins/skins.json`; a scene's header, or its entry in the skeleton, reads an optional `hour`. The load refuses a solid that leaves the frame, stands on another anchor's point or names an anchor that is not there.
- New fixture `contract/seat/model.jsonl`, with its tape.
- The seat wire's hash changes; the app and the table are updated together. The engine contract, the relay and the agent wires are unchanged.

## The lobby's routes, a new wire (CON-73, 2027-01-01)
- Additive (protocol §10, `nat20-seat-contract::lobby`): what the app asks the lobby, the one server of the cloud it always finds (decisions 0139, 0141, 0175): `GET /nonce`, `POST /signup`, `GET /adventures`, `GET /stories`, `POST /open`, `DELETE /stories/{id}`, `DELETE /account`, with refusals of their own, `LobbyError`. `xtask gen` writes the app's types to `generated/Lobby.generated.swift`.
- New fixtures `contract/seat/lobby/story.jsonl` and `refused.jsonl`, replayed by `crates/nat20-lobby/tests/lobby.rs`.
- The engine contract and the hashes of the seat, relay and agent wires are unchanged.

## `/admin`, a made hero at an all-AI table (CON-92, 2027-01-01; no schema change)
- Behaviour (protocol §10): `POST /admin/tables` with `source.hero` and `seat: ai` opens a table where an AI player plays the made hero, in the seat of the companion who shares the hero's trade. Until now it was refused (`bad_adventure`), so an adventure seated by role, which only a made hero opens, could not be played with no person at it. The player's card is the hero's `character.md` below its header, or the book's entry when the file holds the header alone; the table calls on it by the hero's own names, never by the seat's handle.
- A `hero` with `table` or `party` is refused as before, in new words: "A made hero sits in the world's table with their own party: not with a table or a saved party." `contract/seat/adventure.jsonl` holds it.
- No wire type and no hash changes: only the doc of `TableSource::Adventure.hero` says more.

## 1.0.0-dev.133, a blow at a helpless enemy once the fight is over (API-133, 2027-01-01)
- No wire type changes. Behaviour (protocol §4.4, §4.8): out of a fight, an attack on an enemy who is down and alive resolves as any other option when no enemy of the attacker's is left conscious in the scene. Until now it was `wrong_mode` ("call start_combat first"), and `start_combat` refused too, for want of a conscious foe, so nobody could strike a foe the party had knocked out.
- New fixture `fallen_blow.jsonl`. `spare.jsonl` does not move: a goblin still stands there, so the blow starts a fight.
- The seat wire is unchanged.

## 1.0.0-dev.132, a captive may be led among its faction's enemies (API-127, 2027-01-01)
- No wire type changes. Behaviour (protocol §2): `load_scene{party}` with a creature that is not of the party, a goblin that gave up or a boss tied up, into a scene whose people its faction calls enemies is served; the two go by their sides. Until now it was refused as `bad_scene` ("hostile to each other but not on opposing sides"), so no captive of the Mill could be brought to the green. Two neutral creatures of enemy factions both written in one scene file are refused as before.
- New fixture `captive_green.jsonl`, with the scene `captive_green`.
- The seat wire is unchanged.

## 1.0.0-dev.131, somebody already tied up when the party meets them (API-126, 2027-01-01)
- Additive (protocol §2.1): a scene creature gains an optional `bound{by?, with}`, and a scene file `on_load_unless`, the deeds that keep `on_load` from being written. Until now a prisoner of a scene's text was no creature in the engine.
- Behaviour: a neutral creature may stand among hostile ones of a faction that hates it (it was `bad_scene`), and they leave it be; a person placed again keeps the Hit Points they were left with until the party rests a night; one the party brings into a scene that also places them is that person (it was `bad_scene`).
- New fixture `tied_person.jsonl`, with the scenes `tied_cellar` and `tied_home`.
- The seat wire is unchanged.

## 1.0.0-dev.130, somebody ill, and somebody placed hurt (API-125, 2027-01-01)
- Additive (protocol §2.1, §4.10): `hurt` gains the injury `sick`, with the Poisoned condition until something ends it, `in_plain_sight` a kind `sick`, and `place_creature` an optional `hurt`, from the pack's `stat_blocks` entry. Until now somebody the text calls sick was placed as a healthy commoner, so curing them did nothing.
- New fixture `sick_person.jsonl`.
- The seat wire is unchanged.

## `/admin`, an adventure seated by role names no hero (MAP-58, 2027-01-01; no schema change)
- Behaviour: `GET /admin/adventures` leaves `hero` out for an adventure seated by role, as it does for one on no world table. No character of the pack sits at the human's seat there, and the table opens it only with a made hero (`source.hero`); without one `POST /admin/tables` is refused as before. The first such adventure is *The Lodger's Birthday*, which the list now holds; `contract/seat/admin-lists.jsonl` shows it.
- No wire type and no hash changes: `AdventureInfo.hero` was optional already, and only its doc says more.

## 1.0.0-dev.129, somebody already hurt when the party meets them (API-124, 2027-01-01)
- Additive (protocol §2.1, §5): a scene creature gains an optional `hurt{hp, injury}`, and `in_plain_sight` a kind `broken_leg`. Until now a person with a broken leg in a scene's text was whole in the engine, so healing them did nothing.
- Behaviour: a person healed whole writes the deed `healed_<npc>`, and a later scene that places them hurt places them whole. The injury's end is a public `effect_ended`.
- Core: `nat20_core::effect.injury.broken_leg` (core #309). New fixture `hurt_person.jsonl`.
- The seat wire is unchanged.

## Engine contract unchanged, one more person who casts (MAP-74, 2027-01-01)
- No wire type changes. One stat block of ours joins the overlay, `nat20_demo::monster.room_emptier` (Dissonant Whispers), for `place_creature`, a scene file and a world's people.
- Behaviour (protocol §4.16): what a person's stat block alone puts in their pack (a Priest's amulet) is the block's, so it is not written back with their items. Until now it was, and they had one more at every visit.

## Engine contract unchanged, a flight from Dissonant Whispers is logged (DAT-15, 2027-01-01)
- No wire type changes. Behaviour (protocol §4.1): a creature that flees from Dissonant Whispers logs a `moved` of its own, on the caster's turn.
- New fixture `whispers.jsonl`, with the Bard Linnet (`characters/linnet`) and the scene `whisper_yard`. Recorded again: the refusals of `cast.jsonl` and `join.jsonl`, whose lists of known pregens gain Linnet's.

## Engine contract unchanged, Sanctuary, Dissonant Whispers and six stat blocks (DAT-15, 2027-01-01)
- No wire type changes: the core pin brings the spells `sanctuary` and `dissonant_whispers`, and the blocks `green_hag`, `lamia`, `druid`, `dryad`, `priest` and `priest_acolyte` for `place_creature`, a scene file and a world's people.
- Behaviour: an attack or a damaging spell at a creature under Sanctuary logs its `action` and the attacker's Wisdom save first; on a failure it goes on against another target or ends there, with no attack roll.
- Recorded again: `level_four.jsonl`, `level_up.jsonl`, `morning_spells.jsonl`, `rest_hour.jsonl`, `roster.jsonl` and `spell_swap.jsonl`, where the Cleric may now choose Sanctuary.

## Engine contract unchanged, two more people who cast (MON-27, 2027-01-01)
- No wire type changes. Two stat blocks of ours join the overlay, `nat20_demo::monster.sheep_counter` (Sleep) and `nat20_demo::monster.coat_minder` (Charm Person, Silent Image, Invisibility), for `place_creature`, a scene file and a world's people.

## 1.0.0-dev.128, the dice that take damage off are seen (ENG-102, 2026-12-31)
- Additive (protocol §5, §6): `RollKind` gains `damage_reduction`, a public `roll` between the damage's own and the `damage_taken`, for Resistance, Deflect Attacks, Cutting Words and the Gloves of Missile Snaring. Its `roller` is the creature that took the damage off.
- Behaviour: the damage's own roll shows what the dice came to before that. Until now Deflect Attacks stood in it as a negative modifier ("1d6 (1) -1 = 0"), and Resistance's 1d4 was seen nowhere, so the damage was less than its roll and had no `source_roll`; now it cites it.
- New fixture `resistance.jsonl`; `monk.jsonl` recorded again. The fixtures' Teasel knows Resistance in place of Guidance, so `beast_shape.jsonl`, `rest_hour.jsonl` and `wilds.jsonl` were recorded again too.
- The seat wire carries the kind, so its hash changes: the app and the table are updated together.

## 1.0.0-dev.127, a blow with two kinds of damage names both (API-114, 2026-12-31)
- Additive (protocol §5): `damage_taken` gains an optional `parts`, a list of the new `DamagePart` (`damage_type`, `amount`), when more than one type got through; its text names them all: "skeleton takes 12 damage: 8 piercing and 4 force." where it was "skeleton takes 12 piercing damage.". Absent with one type, and that text is the same. `damage_type` is the first type that got through; until now it was the blow's first even when the target was immune to it.
- Behaviour: a monster's own action drops its folder from its name, in options, on the log and in its text: "goblin_1 uses Nimble Escape." where it was "Monster Nimble Escape". Its `option_id` is the same (`monster/nimble_escape`).
- Ten fixtures recorded again: `marked_quarry.jsonl` and `paladin.jsonl` for the parts, the rest for the names.
- The seat wire carries both, so its hash changes: the app and the table are updated together.

## 1.0.0-dev.126: a party carried to one anchor stands apart (API-123, 2026-12-30)
- Behaviour, no schema change: `load_scene{party}` and `load_scene{join}` no longer stand two creatures in one space. A creature stands on its `party_start` anchor when nobody is there, neither the party before it nor a creature the scene places; otherwise in the first free space beside it, two abreast and 5 feet apart: 5 feet east, 5 feet south, both, and on south. That is every creature past the list and every repeat of an anchor. Before, they all stood on the anchor, and core's line of sight stops at the first body it meets, so a creature on a shared point could be neither seen nor attacked while another body was there: a scripted foe felled the first of the party and then passed its turns.
- A client that read a carried creature's `position_ft` as its anchor's reads the new point; the anchors themselves do not move.
- Fixtures recorded again, nine of them: `join.jsonl` (one who joins stands beside the one carried), `carry.jsonl` and `explore_actions.jsonl` (a creature past the list), `captive.jsonl` and `scene_on_load.jsonl` (an anchor listed twice), `site_deeds.jsonl` and `margin_notes.jsonl` (the space to the east is a goblin's, so the second of the party stands to the south), and the two seeded yard fights of `scene_deeds.jsonl` and `site.jsonl`, which play the same requests to the same ends; the lost fight of `scene_deeds.jsonl` is eight turns longer, since both of the party can now be struck.

## Seat wire, an `end` line names the adventure that follows (CON-155, 2026-12-30)
- Additive (protocol §10): `end` gains an optional `then`, the title of the adventure that follows at the same table. A window that reads it shows no end page and connects again with the link it has; the new run answers with its own `hello`. Absent when nothing follows, which is every `end` until now.
- Behaviour: the table sends `then` only once the next adventure has taken the party, the party is saved and the run's log is written; when one of them fails, the `end` line's text says so and carries no `then`, and a party that is not taken is not written. A level earned and not taken is offered before the next adventure's first scene opens, which waits for it, also when that scene starts again from its start. When the next adventure does not start after all, or the run fails in its last writes, one more `end` with no `then` takes the first back.
- `/admin`: no field changes. `source.hero` of an adventure says in its doc that a hero with a saved party of their own plays it: an adventure seated by role starts that party new, once for each hero, any other goes on with it, and a hero who died is refused. Its test is `crates/nat20-table/tests/hero_party.rs`: a recorded fixture has no hero's folder.
- `contract/seat/stories.jsonl` and its tape gain an `end` with `then`.
- The seat wire's hash changes; the app and the table are updated together. The engine contract, the relay and the agent wires are unchanged.

## Relay behaviour, one cache key for every session of a prompt (AGT-214, 2026-12-30; engine contract unchanged)
- No wire type changes and no hash changes: a call's body stays opaque. `prompt_cache_key`, and with it the headers `session-id` and `session_id`, is now the same in every session of one agent's prompt (protocol §10).

## Engine contract unchanged, a gained level's Hit Points are the character's at once (CON-155, 2026-12-30)
- No wire change: the core pin moves to the head of core #300, which adds core #299 to fork `master` and brings in the knock-out commit the table already pinned. A level-up raised the Hit Point maximum and left the current Hit Points where they were, so a character at 12 of 12 stood at 12 of 20 at the next level. Now whatever a level-up's decision adds to the maximum (the level, a higher Constitution, a feat) is added to the current Hit Points too; a character at 0 Hit Points stays down (protocol §4.14). SRD 5.2.1 names the maximum alone, so this is our reading.
- Recorded again, for the Hit Points after a `level_up` only: `divine_sense.jsonl`, `feat_swap.jsonl`, `gifts.jsonl`, `hunters_lore.jsonl`, `invocation_swap.jsonl`, `level_four.jsonl`, `level_up.jsonl`, `rest_hour.jsonl`, `roster.jsonl`, `spell_swap.jsonl`, `spellbook.jsonl`, `wilds.jsonl`.
- `beast_shape.jsonl` gains a round: the Druid now enters the fight at 19 of 19, so the Goblin Boss needs a third blow to bring her to 0 Hit Points, where the wolf's shape falls away as before.

## 1.0.0-dev.125, a roster keeps its dead (API-122, 2026-12-30)
- Additive (protocol §4.15): `dead` on a roster character, `true` for one who is dead and left out for the living, so a roster saved before this reads as all alive and needs no new format. Until now a roster did not say who died, and the next session's Long Rest stood them up.
- `save_roster` keeps the dead with what they had: a party character dead in the scene, one a `load_scene` of the session left where they fell, and one the session's roster already held dead.
- `load_scene` leaves out a pregen creature whose roster character is dead, in the scene file, a `cast` seat or a `join`, and the same within a session for one left dead in an earlier scene. A caravan whose escort contract is under way carries its dead instead: each is built in the first scene and is dead there, so its party stays the one `start_campaign` named.
- `new_session{resume: {dead}}` (CON-149) now names the bodies that lie in the scene the session was left in: they are built there and are dead, whatever the roster says; the roster's other dead are left out.
- A caravan's roster keeps its dead too: a Blade left dead in an earlier scene stays in the party's list, and one who died before this contract, whom `start_campaign` no longer names, comes after it. A `load_scene` whose viewer is a creature the scene leaves out as dead is `unknown_creature` before anything changes.
- Fixture `roster_dead.jsonl`: a character dead in the scene is saved dead; left behind, she stays in the roster after the three in the scene; the next session's scene loads with three and saves four; a session that goes on has her body in its scene; a caravan on the road loads with its dead Blade in the scene, dead, and keeps her in its roster once she is left behind; a new contract's roster keeps the one who died before it; a dead character as the viewer of a load is refused and the scene stays.
- Recorded again, for the new field only: one `save_roster` of `site_resume.jsonl`, taken with a dead character in the scene.

## 1.0.0-dev.124, the DM sees what a site's world remembers (API-121, 2026-12-30)
- Additive (protocol §4.15, §5): `site_deeds` in the DM's state, every deed the memory of a session at a site holds, with no campaign: `deed`, `by`, `day`, `contract`, `saw`, as `world.deeds` shows a campaign's. Left out when there is none or a campaign runs. Until now a deed a site session wrote reached the DM only as its `deed_remembered` event, and one a saved party brought from an earlier session not at all.
- DM only: no player view type has the field (the visibility table's deeds row).
- Fixture `site_deeds.jsonl`: a session at a site writes a deed and the DM's state lists it, a player's does not; the roster is saved; the next session at the site lists the deed from the first, with its day and contract, before anything is played.
- Recorded again, for the new field only: four DM states of `site.jsonl` and three of `margin_notes.jsonl`, the ones read at a site after a deed.

## 1.0.0-dev.123, a party creature joins at a later scene (API-120, 2026-12-30)
- Additive (protocol §2, §4): `load_scene.join`, a list of `{handle, pregen}` (`CastSeat`, as `cast` uses). Each adds a party creature of that handle, decided by the client, built from the build and from the roster's entry of that handle if there is one, at the scene's `party_start` after those carried in. A handle that cannot be a creature's (`dm`, `world`, not a plain name), carried in, defined by the scene or its spawns, or listed twice is `bad_request`, and so is a scene with no `party_start`; an unknown build is `bad_scene`. A scene with no creature of its own loads with `join` alone.
- The DM's to send: a creature's viewer gets `not_visible`. Only in a session with no campaign: while a campaign runs it is `bad_request`, since a caravan's party is the one `start_campaign` named. No view type changes: the creature is a party creature in every view.
- Fixture `join.jsonl`: a hero joins an empty road alone; each refusal changes nothing; two companions join a carried hero at the next scene, the second on the last anchor; one of them reads her own state; all three are carried on. Fixture `join_caravan.jsonl`: a caravan's party takes nobody in.

## 1.0.0-dev.122, the DM sees who would be surprised and who is a captive (AGT-210, 2026-12-30)
- Additive (protocol §4.4): `EncounterView.surprises` in the DM's state, the side the scene would have surprised if that encounter started now. Left out when nobody would be.
- Additive (protocol §2): `captives` in the DM's state, the living creatures that surrendered or are tied up. Left out when there is none.
- Recorded again, only for the two new fields: `attunement`, `captive`, `encounter`, `fight_terms`, `m3_trail`, `scene_deeds`, `site` and `spare`.
- The players' views do not change.
- Agent wire, additive (protocol §10): four `BriefingLine`s for a wake's `context`, with their sentences in `prompts/briefing.md`: `fight_waits { call }`, `spell_heard { caster }` and `left_earlier { who }` for the Narrator, `undone { words }` for a player. `contract/seat/agent/turn.jsonl` carries all four. The agent wire's hash changes; the phone and the table are updated together.

The table server's scene save keeps who was left behind, so its format is 2: a story saved under format 1 can't go on (saves design §5). No released build wrote one.

## 1.0.0-dev.121, a melee attack can leave its target alive (API-119, 2026-12-30)
- Additive (protocol §4.4, decision 0177): `submit` gains `spare`. A blow of that attack that would bring the target to 0 Hit Points leaves it at 1, Unconscious and `knocked_out`, a new value of `life_state`. On an option that deals damage and is no melee attack it is refused with the new reason `cannot_spare`, and nothing is spent.
- Additive: `react` gains `spare`, the list of everybody the reactor means to leave alive, so an Opportunity Attack made before any blow at that foe can hold back. Absent, the last word on that creature stands.
- `health` is `down` for a creature that is knocked out too: it counts as down for the end of a fight, its Experience Points, `search`, `loot` and tying up. Outside a fight an option that deals no damage reaches it, so it can be tied and woken without a new fight.
- An `on_end` surrender rule (protocol §4.13) counts a creature of the surrender condition that ends the fight knocked out: it was taken alive, so the scene remembers a captive and not a yard of dead.
- `spare.jsonl` is new: a Sacred Flame refused, one goblin knocked out by a sword and the other killed, the fight over with full pay, the first searched, still an enemy to a sword, tied and woken by first aid; then a scene's own fight whose last goblin is knocked out writes `goblin_taken_alive`, not `yard_to_the_end`; then an Opportunity Attack with `react.spare`, before any other blow, knocks out a goblin that walks away. No other fixture moves.
- Seat wire: it carries the engine's events, so its hash changes with them; the app and the table are updated together.

## Engine contract unchanged, a scripted foe out of reach comes for the party (MON-29, 2026-12-30)
- No wire change: the monster policy behind `awaiting` changed (design `what-never-worked-design.md` rules W1 to W4 and F6, decision 0174). A foe with no attack in reach or range, and nobody it can reach this turn, walks toward its nearest target and Dashes when that brings it closer; it used to end its turn where it stood. One that `stays` holds its place, and a charmed one still walks to nobody who charmed it.
- A burning foe drops and rolls as its action, which leaves it Prone with the fire out, before it thinks of anything else.
- `far_foes.jsonl` is new: a rat 110 feet off reaches the party on its second turn, a wolf that `stays` never moves, and an oiled goblin set alight drops and rolls. `m5_fights.jsonl` is recorded again from its cellar fight on, where the rats that arrive in round 3 now come up instead of standing still.

## 1.0.0-dev.120, everyone sees who burns and who is bound, and a captive left behind is on the record (API-118, 2026-12-30)
- Additive (protocol §5, decision 0174): `in_plain_sight` on a creature in every view, a list of `{kind: "burning"}` and `{kind: "bound", by?, with}`, left out when empty.
- `effect_started` and `effect_ended` for `burning` are logged, and to everyone; the log had neither.
- Additive (protocol §2): the public event `left_behind { handle, how, bound? }`, right before `scene_loaded`, for each living creature that surrendered or is tied up and that the party does not take along; `load_scene.released` lists those it lets go.
- Additive (protocol §4.4): `start_combat.alerted` starts a fight with the scene's surprise lost.
- Additive: `spell.verbal` on an option whose spell has a Verbal component; `stays` on a scene creature and `place_creature`, for a creature that holds its place. The monster policy reads `stays` from MON-29 on; until then no scripted creature walks to a foe out of its reach anyway.
- `captive.jsonl` is new: a goblin that surrendered is tied with no roll, seen as bound in all three views, fails to slip the rope, and is left bound, unbound and released; an oiled goblin burns in all three views; a surprise is lost to `alerted`. The other fixtures with a spell among their options are recorded again for `verbal`, and those that leave a captive for `left_behind`.
- Seat wire: it carries the engine's events, so its hash changes with them; the app and the table are updated together.

## Engine contract unchanged, fire, ropes and a held-back blow come from the engine (ENG-105 to ENG-109, 2026-12-30)
- No wire change: the core pin moves to the head of core #298, on fork `master`, which adds core #293 to #296 and #298. A lit Torch strikes, oil that takes Fire damage sets its wearer burning, water or a blanket puts a fire out, Rope and Manacles tie a creature up, and a melee blow can knock out (nothing asks for that yet: API-119).
- What is done to a creature with a thing from the pack is an option of its own, named after the deed: `item/strike_with_torch`, `item/put_out_fire`, `item/tie_up_with_rope`, `item/bind_with_rope` and the same two with manacles. `use/torch` and `use/rope` would not say which.
- An unlit Torch is listed unavailable, "The torch is not lit.". Tying, untying, first aid and putting out a fire are offered only while they can be done, as the other situational actions are.
- Every fixture with a Torch in a pack is recorded again for that one line, and one step of `equip.jsonl` offers the rope: no roll, event or refusal moves.

## Seat wire, an `end` line says whether the story waits (CON-151, 2026-12-30)
- Additive (protocol §10): `end` gains an optional `story`: `waits` for a game that stopped early and goes on when its player comes back, `lost` for one this build can't open any more. Absent for a story that came to its end.
- Behaviour: a story opened again after the server went down in the middle of a beat says, in an `info` line with no title, that the last moment was lost; only when the player had read any of it.
- New fixture `contract/seat/stories.jsonl` with its tape: that line, then an `end` of each kind.
- The seat wire's hash changes; the app and the table are updated together. The engine contract, the relay and the agent wires are unchanged.

## 1.0.0-dev.119, a session goes on with one left in the middle (CON-149, 2026-12-30)
- Additive (protocol §4.15): `new_session` takes `resume {flags, dead}` beside a `roster`. The flags an earlier session set stand again, its dead are dead, and at a `site` the visit is the same one, so the day and the contract count stay. Without it nothing changes.
- New fixture `site_resume.jsonl`: a visit to a site saved and gone on with, with its flag and its dead, and the same roster loaded as a new visit, a day later and one contract more.
- The seat, relay and agent wires and their hashes are unchanged.

## Table server, a story goes on from its scene's start (CON-149, 2026-12-30)
- Behaviour (protocol §10): a story whose save this build answers otherwise than it says opens at the start of its scene, on a page of its own; one saved in another format gets a page with one `end` line and is forgotten. Anything else that goes wrong is still 503 and loses nothing.
- No type changes. The tests are `crates/nat20-cli/tests/stories.rs`, on a server that is stopped and started again.

## Table server, a story waits for its phone (CON-148, 2026-12-30)
- Behaviour (protocol §10): a game a phone plays keeps its table's id and tokens when the server starts again, and opens from its save when the phone comes. The seat, relay and agents sockets answer 503 for a story that can't be opened now; 401 still means the server doesn't know the link. `DELETE /admin/tables/{id}` leaves the story, and `GET /admin/tables/{id}` answers for one no game plays.
- No type changes; the engine contract, the seat, relay and agent wires and their hashes are unchanged. The test is `crates/nat20-cli/tests/stories.rs`: a recorded seat has no server that dies.

## 1.0.0-dev.118, a foe pays Experience Points by how its fight ended (API-117, 2026-12-29)
- Additive (protocol §4.14, decision 0174): `xp_awarded` gains `half_for`, the foes that paid only half their worth, and `rest_for`, those that paid the rest of it in a later fight. Both are left out when empty, so no other recorded award moves.
- Behaviour: a fight that ends by `truce` or `scenario` now pays for the fallen; it paid nothing. A foe that flees, or stands at a truce, pays half its worth, rounded down; a fled foe paid in full. What a foe has paid is kept for the session, under its `npc` id when it has one, so no foe pays twice.
- `fled.jsonl`: the rout with nobody fallen pays 50 instead of 100, and the one with a goblin dead 75. `truce.jsonl`: the truce pays half for both goblins, and a new session fights them again after it: a second truce pays nothing, and their death pays the rest.
- Two scenes whose foes run so that a party can level up get Bandit Captains for Goblin Bosses, worth twice as much: `level_up_yard` and `g0_road`. The fixtures played in the first, and those where a fight ends short of victory, are recorded again (`feat_swap`, `fight_terms`, `gifts`, `invocation_swap`, `level_four`, `level_up`, `m3_trail`, `rest_hour`, `roster`, `scene_deeds`, `spell_swap`, `wilds`): every request is answered or refused as before, with other names and amounts.
- Seat wire: it carries the engine's events, so its hash changes with them; the app and the table are updated together.

## 1.0.0-dev.117, `search` names what the fallen carry and `loot` takes what is named (API-116, 2026-12-29)
- Additive (protocol §4.9, decision 0174): `search { actor, from }`, the DM's, names the coins and the things a fallen or surrendered creature within reach carries, in the public event `searched`. It moves nothing and rolls nothing, and an empty body is an answer, not an error.
- Additive: `loot` gains an optional `what`, coins or one item, as in `give` and `steal`. Without it `loot` takes everything, as before.
- `goods.jsonl` is recorded again with the search refused on a goblin that still stands and from a player, a purse taken in part, a thing taken by name, more than there is, a thing that is not there, and a body with nothing left. Its earlier steps answer as before under new ids. `errors.jsonl` is recorded again for the list of commands in one message.
- Seat wire: it carries the engine's events, so its hash changes with them; the app and the table are updated together.

## 1.0.0-dev.116, Divine Sense says what it finds (ENG-76, 2026-12-30)
- Additive (protocol §4.2, §5): `Revealed` gains an optional `creature_type`, with the new `CreatureType` (the SRD's fourteen kinds), and `distance_ft`. While a Paladin's Divine Sense lasts, `Sheet.revealed` has an entry for each living Celestial, Fiend and Undead within 60 feet; the DM and the Paladin's own player see it, nobody else. In an entry with a `creature_type` the lists say nothing.
- The meaning of an entry with no `creature_type` (Hunter's Lore) doesn't change.
- New fixture `divine_sense.jsonl` with the scene `sense_yard`: Kit at level 3 senses a skeleton and a quasit but not the goblin, walks and loses the skeleton for a zombie, makes his sword sacred, and a Short Rest ends both. Bren is told nothing.

## Engine contract unchanged, the Paladin's levels 3 and 4 (API-86, 2026-12-30)
- No wire change: the core pin moves to core #292 (ENG-76). A Paladin at level 3 has Channel Divinity (`paladin.channel_divinity`, 2 uses, one back on a Short Rest) with the options `paladin/divine_sense` and `paladin/devotion/sacred_weapon`, and the Oath of Devotion's spells always prepared; at level 4 a feat. Sacred Weapon is part of the Attack action: once it is submitted in a fight, the creature's Action is owed to an attack.
- Divine Sense lasts and ends as the SRD says; what it finds is `1.0.0-dev.116`, above.
- No fixture changes.

## Engine contract unchanged, a walk cut short no longer counts as reaching its target (ENG-104, 2026-12-29)
- No wire change: the core pin moves to fork `master` 1a2e5420, which adds core #291. A walk towards a target that ends early, because another creature stands on the last spot, said the target was in reach when it was not: the creature took no second look, its attack was refused, and its turn was lost. Now the walk says how far it really got, so `legal_actions` offers no strike that can't land, and a scripted creature uses its turn.
- `m3_trail.jsonl` is recorded again at its seed: only the options and targets of five `legal_actions` change.
- `m5_fights.jsonl` moves to seed 30 (was 176), recorded with a new policy driver: both fights are won, the rats arrive on round 3, and every step is legal.
- `merchant_death.jsonl` moves to seed 261 (was 17): the dog kills the grey wolf, Old Tobin and Bren die, Maren wins the fight and has the only say on the purse.
- `allies.jsonl`: the first session moves to seed 261 (was 17) and no longer kills a horse, so a third session, seed 7, does: the dog and the horse die, and the wagon is lost. The second session is unchanged.

## Seat wire, a told illusion on the human's map (AGT-209, 2026-12-29)
- Additive (protocol §10, §4.24, decision 0171): `SeatPositions` gains `marks`, what is heard or seen at a place of the scene, with who heeds it and where each creature that walked to it came from. Left out when there is none, so no recorded seat event moves.
- The agent wire's `BriefingLine::lay_illusion` is new: the wake that tells a cast which can carry a mark asks the Narrator to give it a place. The Narrator has the tools `lay_mark` and `notice_mark`, and `move` takes a `mark`.
- New fixture `contract/seat/marks.jsonl` with its tape: a hare's squeal by the woodpile, two wolves that run to it and one that only looks, their loss of interest, and the end of the spell. The seat wire's hash changes; the goldens are stamped by `xtask gen` and the Swift types regenerate. The app and the table are updated together.
- The engine contract is unchanged.

## 1.0.0-dev.115, a told illusion has a mark in the scene (API-115, 2026-12-29)
- Additive (protocol §4.24, decision 0171): `lay_mark` and `notice_mark`, `move.to` with `kind: mark`, `marks` in the state of the DM and of a player, the public events `mark_laid`, `mark_noticed` and `mark_gone`, and `mark` on `moved`. Both states leave `marks` out when there is none. The DM's state also lists `unplaced_illusions`, the lasting illusions that have no mark yet, so the table can remind the Narrator; it is left out too when there is none. No recorded state moves.
- Whose illusion it is (`by`, `effect`) is in the DM's state only; the leak scan looks for both on a mark.
- New fixture `illusion_mark.jsonl` with the scene `squeal_yard`: a hare's squeal ten feet from a kennel, refused out of range and before the spell is cast, three wolves that walk to it and stop on three spots, a recast and a new scene that end it, and a fight in which nobody notices it. `errors.jsonl` is recorded again for the list of commands in one message.
- Seat wire: it carries the engine's events, so its hash changes with them; the app and the table are updated together.

## Seat and agent wires, the player chooses how the agents think (CON-142, 2026-12-29)
- Additive (protocol §10): `PageMessage` gains `minds { narrator_model?, players_effort? }`, with the new `PlayersEffort` (`low`|`medium`|`high`): the Narrator's model, by the `slug` the player's sign-in lists it under, and how hard every AI player thinks. Sent before each `voice` and on each change; nothing answers it, and a name no model could have is `refused`. A field left out is the table's own.
- Additive: the agent wire's `wake` gains an optional `mind { model, effort }`, the same on every wake of one session: what that session thinks with instead of its pack entry. A device keeps it with the agent's last turn, so an app the system killed goes on with it.
- Behaviour: a session keeps what it began with, so a change holds from the next scene on. When a chosen model refuses the Narrator's first call, the scene is told on the table's own.
- New fixture `contract/seat/minds.jsonl` with its tape, and a wake with a `mind` in `contract/seat/agent/turn.jsonl`. Both wires' hashes change; the goldens are stamped by `xtask gen` and the Swift types regenerate. The app, its phone library and the table are updated together.
- The engine contract is unchanged.

## Seat wire, a place says whether it is day or night (CON-137, 2026-12-29)
- Additive (protocol §10): `SeatPlace` gains an optional `daylight`, `day` or `night`, by the rule the table picks the place's picture and plan by: the night and the small hours are night, everything else and a run with no world clock is day. When the watch turns in the same place its plan and `daylight` change together; a place with no painted plan keeps what it opened with.
- New fixture `contract/seat/daylight.jsonl` with its tape: a place by day, the next by night, and dawn in the same yard. The seat wire's hash changes; the goldens are stamped by `xtask gen` and the Swift types regenerate. The app and the table are updated together.
- The engine contract is unchanged.

## Engine contract unchanged, the sheet's limited uses are uses (CON-115, 2026-12-27)
- No type changes. `resources` no longer lists what core counts for itself and no rest brings back: how many kinds of weapon a mastery covers, a change of them earned, a Monk's second strike in a Flurry of Blows. They read as "Weapon Mastery 3 of 3 (doesn't recharge)" among the limited uses, though nobody spends them. A thing with one use for good keeps its line, `recharge: "never"`.
- Every fixture with the sheet of a hero who has Weapon Mastery is recorded again, and `monk.jsonl`: those entries are gone, nothing else moves.

## Engine contract unchanged, the log has a mark's die and a shape's Temporary Hit Points (API-112, API-113, 2026-12-27)
- No type changes. The 1d6 of Hunter's Mark and of Hex is a `roll` of its own ("reed rolls force damage: 1d6 (4) = 4."), logged before the `damage_taken` it counts in. Until now that damage was more than the roll above it and cited nothing (Rule 4).
- `hit_points` is logged when Temporary Hit Points alone change, to the owner and the DM. Until now a Druid who took a shape had them on the sheet and not in the log, until the first blow.
- New fixture `marked_quarry.jsonl`: Reed marks a skeleton and hits it. `beast_shape.jsonl` and `rest_hour.jsonl` are recorded again for the new `hit_points`, which stands after the shape it came with.

## 1.0.0-dev.114, a pull is told as a pull (API-108, 2026-12-27)
- Additive (protocol §4.4): `moved` has `pulled: true` beside `forced` when the creature was dragged toward whoever moved it; its text is "… is dragged closer." where it was "… is sent flying.". Absent when it was driven away, which reads as before.
- A scripted creature takes an action of its stat block that only moves its target (the Ettercap's Reel), at a creature that isn't beside it yet. Until now it left Reel unused, so nothing at a table pulled anyone.
- New fixture `pulled.jsonl`: an Ettercap's web holds Bren and it reels him in, 20 feet. No other fixture moves.
- Seat wire: it carries the engine's events, so its hash changes with them.

## 1.0.0-dev.113, the spells to have ready, changed in the morning (API-111, 2026-12-27)
- Additive (protocol §4.23, decision 0168): `prepare_spells{actor}` with the result `prepare_spells{choice?, state}`, the event `spells_prepared{actor}` (owner and DM), the reason `not_after_a_rest`, `can_change_spells` on a sheet and `after_a_rest` in `LevelUpChoice`, both left out when false. The choice is a level-up's and is answered with `answer_level_up`.
- A roster keeps each change under `choice.morning_spells` or `choice.morning_cantrip`. One without them loads as before.
- New fixture `morning_spells.jsonl`: a Wizard changes a spell and a cantrip, a Cleric two spells, a Ranger one and not a second; a leg of the road and a fight end the morning; a roster keeps what was changed. `level_up.jsonl` is recorded again for `can_change_spells` in the sheets after a night, `errors.jsonl` for the list of commands in one message.
- Seat wire: `ChoiceAct::prepare_spells` and the agent wire's `BriefingLine::morning_spells` are new, so its hash changes: the app and the table are updated together. A `level_up` options list asks for the spells to have ready too.

## Seat wire unchanged, a table's QR code holds its link in a short form (CON-102, 2026-12-27)
- No wire type changes and no wire's hash moves; the link the server returns is the same. The code `nat20 new` and `nat20 qr` draw says it as `FINEPRINT://T/…` (protocol §10), which Fine Print reads from nat20-app #154 on. An older app reads only the long form: paste the printed link there.

## Engine contract unchanged, a Wizard has a spellbook (CHR-31, ENG-101, API-110, 2026-12-27)
- No wire type changes. The core pin moves to 47c6df23 (core #286, #287, #288). A Wizard's level asks what to write into the book (`choice.spellbook`, and `choice.evocation_savant` for an Evoker at level 3) before what to have ready (`choice.spells`, from the book); protocol §4.14.
- A Wizard's sheet lists the whole book, so it has spells with `prepared: false`, and a Ritual among them is offered in `legal_actions`. `area.jsonl`, `cast.jsonl`, `compelled.jsonl`, `m4_party.jsonl` and `pregens.jsonl` are recorded again for that and nothing else.
- A pregen file and a roster of before the book load as they are.
- New fixture `spellbook.jsonl`: Ilsa's level 3, a spell that isn't in the book refused, and a roster that answers only `choice.spells`.
- Core can also change prepared spells after a Long Rest (ENG-101); no command asks for it yet (API-111).

## Seat wire unchanged, the arrivals book's description names what the hero carries (CON-89, 2026-12-27)
- Behaviour, no type changed (own-hero design §4.6, §4.9, protocol §10): the clerk's description ends on a third line, "Carries: …" / «При себе: …», written by code from the set of arms chosen for the hero. It comes as one more `narration` before "That you?", and as the last entry of `BookPage.description`. `contract/seat/arrivals.jsonl` is recorded again: the halfling wizard carries a quarterstaff, and every `seq` after that line moves by one.

## Engine contract unchanged, a creature the engine plays follows its own hit (MON-27, 2026-12-26)
- No wire type changes. A scripted creature takes the reaction its own action offers it (a block that casts Divine Smite smites on a hit); until now it declined every reaction an enemy had not set off.
- Six stat blocks of ours are in the overlay, `nat20_demo::monster.<id>`: `bog_wife`, `tooth_puller`, `council_surveyor`, `clause_debtor`, `soup_sister`, `firework_mage`, each with up to three spells, for `place_creature`, a scene file and a world's people.

## 1.0.0-dev.112, people remember a neighbour's death and what they were told (API-107, 2026-12-26)
- No type changes. A roster person placed on arrival or by a mention (protocol §4.16) who dies in the scene writes `killed_<id>`, by whoever dealt the last blow, with its `deed_remembered`; until now only a card fight's named NPC and a scene creature with `npc` did. A `remembers` line can read it.
- New fixture `resident_death.jsonl`: the innkeeper of the Crossing Inn dies in a fight, the deed is remembered, and she is not there at the next visit. `allies.jsonl` and `merchant_death.jsonl` are recorded again: the merchant is a roster person, so his death writes `killed_old_tobin` before `old_tobin_dead`.
- A `remembers` line of `npcs.json` may be marked `told`: the person was not there, and the deed's `saw` takes them in the next time they and the party meet (protocol §4.16). A file without it reads as before.

## 1.0.0-dev.110, a roster keeps what an item cast today (API-106, 2026-12-26)
- Additive: `RosterCharacter.cast_today`, a list of `CastToday {item, spells}`: the spells cast since the last dawn from an item that casts each of its own once a day (the Helm of Telepathy, core #279). Left out when empty. `new_session` puts them back with the session's first scene, as it does `charges_spent`; dawn clears both (protocol §4.15, §4.21).
- A roster without the field loads as before. A server older than this version refuses one that has it, as it does any field it does not know.
- Fixture `once_a_day.jsonl`: a hero casts Detect Thoughts from the helm, saves, and in the next session has only Suggestion left; after a night both are back.

## Engine contract unchanged, a push stops beside whoever stands in the way, and a Stunned hero walks (ENG-95, ENG-96, 2026-12-26)
- No wire type changes. The core pin moves to b4fd08c3 (core #282, #283, #284, #285). A push or a pull ends beside the first creature on its way, where it used to go on into that creature's space; its `moved` with `forced` says where it ended, as before.
- A creature that can't act and has a Speed (Stunned, Incapacitated alone, laughing) has its `turn_start` and an `action` wait now, with an empty `legal_actions`; it may `move`, and `end_turn` ends the turn. One with a Speed of 0 is passed over as before. A client that takes an empty list for an error must not.
- A scripted creature in that state stays where it is and ends its turn (protocol, "A scripted creature and its conditions").
- New fixture `pushed_beside.jsonl`: Bren's Warhammer sends a goblin toward Maren, and it stops 3 feet on, beside her. No other fixture moves.

## Engine contract unchanged, a table is reached from any network by default (CON-102, 2026-12-26)
- No wire type changes and no wire's hash moves. `nat20 serve` listens over iroh without `--remote` on a machine that has the relay's token, so its links carry `peer`, `via` and `pass` (protocol, the seat server). A server without the token gives the links it gave before.

## 1.0.0-dev.111, a Short Rest takes its hour (API-105, 2026-12-26)
- No type changes, and the schema hash moves with the doc comments. `short_rest` lets 60 minutes pass for every creature in the scene before the dice are spent (SRD 5.2.1): a spell of ten minutes, a Rage or a level 2 Druid's Beast shape has ended after it, with its event, and an 8-hour spell has an hour less.
- With a campaign the world clock moves on too, with one `time_passed` after the `rest`, and the rest is `rejected` with `card_pending` while a road card waits and `night_falls` when it would reach midnight. **A client that sent `pass_time` for a rest's hour stops doing so**, or the hour counts twice.
- New fixture `rest_hour.jsonl`; `road_cards` asks for a rest while a card waits. `m4_party`, `m5_fights`, `rest` and `scene_deeds`: what ran out ends at the rest, so later roll ids move, and `scene_deeds` has the clock's hour.

## Engine contract unchanged, a caster may take their own help (API-82, 2026-12-26)
- No wire type changes. `legal_actions` lists the actor among the `targets` of a spell that only helps and whose rule lets it take its caster (Cure Wounds, Healing Word, Bless, Guidance, Mage Armor), at `distance_ft: 0` (protocol, `Option`). A Wand of Magic Missiles no longer lists its own wielder. A client that took `targets` for creatures other than the actor now finds the actor there.
- New fixture `heal_yourself.jsonl`: a hurt Cleric casts Cure Wounds and Healing Word on herself, then Bless on herself and a friend. The listings of 13 fixtures have the caster in them.

## Engine contract unchanged, the clerk's book is visited at home (CON-129, 2026-12-26)
- No wire type changes and no wire's hash moves. On a server started with `nat20 serve --remote`, the link to an arrivals book with the model's clerk has no `peer`, `via` or `pass`: his calls need the relay wire, which iroh does not carry (protocol, the seat server). A device that dialled such a link would wait for him for ever. Every other table's link is as it was.

## Engine contract unchanged, an Eldritch Invocation changed at a new level (ENG-100, 2026-12-26)
- No wire type changes. The core pin moves to e7fbc571 (core #281): a Warlock's later levels ask one more choice, `keep` first and recommended (protocol §4.14). A client that sends no `picks` goes on as before, an answer later.
- `save_roster` writes the answers as `choice.warlock.eldritch_invocations_swap` and `choice.warlock.eldritch_invocations_swap_for`; a roster without them replays with every invocation kept.
- New fixture `invocation_swap.jsonl`: a Warlock gives Eldritch Mind for Lessons of the First Ones, which teaches Skilled, then Lessons for the Pact of the Tome, and the three skills are gone. The level-ups of `gifts` and `spell_swap` answer the new choice, so their later prompt ids move.

## Engine contract unchanged, a Fighting Style or a Metamagic option changed at a new level (ENG-97, 2026-12-26)
- No wire type changes. A Fighter's and a Sorcerer's later levels ask one more choice, `keep` first and recommended (protocol §4.14). A client that sends no `picks` goes on as before, an answer later.
- `save_roster` writes the answers as `choice.fighting_style_swap`, `choice.sorcerer.metamagic_swap` and `choice.sorcerer.metamagic_swap_for`; a roster without them replays with every feat kept.
- New fixture `feat_swap.jsonl`: a Fighter gives Defense for Two Weapon Fighting, a Sorcerer Twinned Spell for Quickened Spell, and both have them again from the roster.

## Engine contract unchanged, Magic Initiate's Druid list (ENG-98, 2026-12-26)
- No wire type changes. The core pin moves to a7076d3b (core #276, #277): wherever a feat of Origin is offered (level 4, a Human's Versatile), `magic_initiate_druid` is one more option. Its two choices, its free spell and its spell swap go by the same ids as the Cleric's and the Wizard's lists.
- Fixtures `level_four` and `wilds`: the option is in their lists of feats.

## Seat contract 1, the table suggests three moves (AGT-181, 2026-12-26; no type changed)
- Behaviour (protocol §10, "Suggested moves"): at a table with a human, an `explore` ask out of a fight now gets `suggest`: `waiting`, then three rows of at most 60 characters or `none`; or the rows at once, with no `waiting`, when they are there already: written while the Narrator's turn went on after his line, or sent before at the same moment. No type and no hash changes. An all-AI table sends none.
- The suggester, `suggest:<handle>`, is one more agent on the agent wire: in the prompt pack with its file `suggest`, woken with a `wake` of kind `suggest` and one `text` line, no tools, a new session at each question. `turn_done` brings its three rows.

## Admin, a hero's whole figure (2026-12-26; engine contract unchanged)
- Changed, admin only (protocol §10): `GET /admin/heroes/{id}/doodle` answers the whole pencil figure, the light page's `heroes/light/<figure>.webp`, instead of a square of the head and shoulders, because a bust does not show the trade (Stas). A launcher from before this draws the figure squeezed into its circle, so the Mac's menu is updated with the table.
- No type changes; the seat, relay and agent wires and their hashes are unchanged.

## Engine contract unchanged, a feat's spell swapped at a new level (ENG-92, 2026-12-26)
- No wire type changes. The core pin moves to 7a632853 (core #272): Magic Initiate changes one of its spells at any new level, Druidic Warrior a cantrip at a Ranger's and Blessed Warrior at a Paladin's (SRD 5.2.1). Each asks one more choice after the class's swaps, `keep` first and recommended, then what to learn for it (protocol §4.14). A client that sends no `picks` goes on as before, an answer later.
- `save_roster` writes the answers as `choice.spell_swap.<feat>` and `choice.spell_swap_for.<feat>`; a roster without them replays with every spell kept.
- Fixture `spell_swap.jsonl`: the Sorcerer also gives Magic Initiate's Healing Word for Guiding Bolt, and has it again from the roster. The level-ups of `beast_shape`, `gifts` and `wilds` answer the new choice, so their later prompt ids move.

## Admin, a hero's drawn head (2026-12-26; engine contract unchanged)
- Additive, admin only (protocol §10): `GET /admin/heroes/{id}/doodle` answers a character's head and shoulders as `image/webp`, or 404 `not_found`. The Mac's launcher draws it in the middle of the table's round code, and draws an F on a 404, so an older server is no refusal.
- No type changes; the seat, relay and agent wires and their hashes are unchanged.
- Fixture `contract/seat/admin-lists.jsonl`: the two 404s, a name that is no folder name and a hero nobody made.

## Engine contract unchanged, a spell swapped at a new level (API-100, 2026-12-26)
- No wire type changes. A level-up of a Bard, a Sorcerer or a Warlock asks what spell to trade for another and what to learn for it, then the same about a cantrip; a Cleric or a Druid is asked about a cantrip only (protocol §4.14). The swap comes last, `keep` is the first option of every step and the recommended one, and a client that sends no `picks` goes on as before, an answer or two later.
- `save_roster` writes the answers as `choice.spell_swap`, `choice.spell_swap_for`, `choice.cantrip_swap` and `choice.cantrip_swap_for`; a roster without them replays with every spell kept.
- Fixture `spell_swap.jsonl`: a Sorcerer gives Shield for Thunderwave and Mage Hand for Light, a Warlock picks Hex to give up and keeps it after all, and both come back from the roster the same; a roster that learns a spell the class can't is refused. The level-ups of `beast_shape`, `gifts`, `level_four`, `level_up`, `roster` and `wilds` answer the new choice, so their later prompt ids move.

## Agent wire 4, the prompt pack (CON-97, 2026-12-26; engine contract unchanged)
- New route `GET /table/{id}/pack/{pack}`, over TCP and over iroh (protocol §10): `AgentPack`, the prompt files, each agent's prompt as pieces of them, its model, effort and tools, and the settlements its wakes end on. The agent wire's hash covers the pack.
- `welcome` gains `pack`, the pack's id (its sha256), and comes once the table's agents are seated. `hello` gains `pack`, the four versions the runtime knows (`templates`, `variables`, `tools`, `results`, all 1 now), required.
- `held` is said after every `welcome`, and is also true while the device gets the pack: a slow download costs no wake its time.
- New close code 4426: this app's wire or pack versions don't fit the table's, so it needs an update. It was 4400, which stays for no good `hello` and for a message the wire has no word for.
- New `BriefingLine` kinds for what opens a new session: `story_so_far`, `scene_now`, `scene_unread`, `stand_here`, `established`, `voice_chosen`, `voice_plain`, `sheet`, `sheet_unread`, `notes`, `newest_notes`.
- Behaviour at the table: a Narrator's new session begins in Plain, and the voice the player chose is told in its first wake's context, as a change of voice in play always was; before, it was in the instructions. Every other prompt reads as it did.
- The seat and relay wires, their hashes and the generated Swift are unchanged. No device speaks the agent wire yet.
- Fixture `contract/seat/agent/turn.jsonl`: `hello` and `welcome` carry `pack`.

## 1.0.0-dev.109, a player draws a weapon on its own turn (AGT-203, 2026-12-26)
- Behaviour: in a fight `equip` and `unequip` are the actor's own viewer's to send too, on its own turn and at the same cost (protocol §4.20). They were `not_visible`. Another creature's viewer, and the actor's out of a fight, still get that. Additive.
- Fixture `weapon_in_hand.jsonl`: Kit takes a javelin from his pack and throws it. `equip.jsonl`: the refusal's words.

## 1.0.0-dev.108, the sheet says what each spell and feature does (CHR-33, 2026-12-26)
- New `summary` on `SpellLine` and `FeatureLine`: one to three plain sentences, no DC and no odds. For a spell and for a feature that is an action it is the text their option carries; for a feat and a lasting trait, a line of the engine's own. Additive.
- New `mastery` on `ItemLine`: the mastery property of a weapon the creature has mastered, as a `FeatureLine`. Additive.
- Behaviour: a Sorcerer's `features` list the trade of a spell slot for Sorcery Points only for the levels of slot they have, not for all nine.
- Seat contract 1, additive: a `sheet` gains `told`, what each spell and feature does by its id, in the run's language; a thing's `state` also says what the weapon's mastery does.
- Every fixture with a sheet is recorded again: only these fields differ. `contract/seat/things.jsonl` shows `told`.

## 1.0.0-dev.107, the shape a creature is in (CON-114, 2026-12-26)
- New struct `Form{id, name}` and an optional `form` on `CreatureFull`, `CreatureObserved` and `Sheet`: the Beast whose shape a creature is in (Wild Shape). Public, and nothing of the Beast's numbers with it (protocol §4.2, §5). Additive.
- New public event `form_changed{actor, form?, was?, reason}`, `reason` one of `taken`, `left`, `expired`, `dropped`. Additive.
- New reject reason `in_beast_shape`: a creature in a Beast's shape casts no spell and puts nothing on. A spell was refused as `invalid_target` or `insufficient_resource`, and a wolf could take up a sword it was given. Additive.
- Behaviour: a shape is no longer listed in `effects`. `save_roster` writes a Druid's own gear and attunements while the Druid is a wolf; it wrote the wolf's.
- Fixture `beast_shape.jsonl`: Teasel becomes a wolf, can't cast, is saved with the gear that merged, is a Druid again by choice, then a wolf brought to 0 Hit Points: unconscious first, and then the shape falls away. Scene `wolfs_yard`.
- Seat contract 1, additive (protocol §10): `SituationMe` and `SituationCreature` gain an optional `form`, the seat's word for the Beast. The seat wire's hash changes; the goldens are stamped by `xtask gen` and the Swift types regenerate.

## Engine contract unchanged, the core pin with a spell swapped at a new level (API-100, 2026-12-26)
- No wire type changes and no fixture changes. The core pin moves to core master 11d75409, with core #270 and core #271. At a new level core now offers a Bard, a Sorcerer or a Warlock one spell and one cantrip to swap for others, and a Cleric or a Druid one cantrip (SRD 5.2.1); before, no swap could be made. The adapter answers that nothing is given back, as every level-up has been until now; offering the swap at the table is API-100's own change.
- Core's Hex, its move to a new target, Eldritch Blast, Hellish Rebuke, Lightning Bolt and Counterspell have a `summary`.

## 1.0.0-dev.106, what a hunter knows of the quarry (CON-113, 2026-12-26)
- New `Sheet.revealed` and struct `Revealed`: what a feature has shown the sheet's owner of another creature, its immunities, resistances and vulnerabilities. Absent when there is nothing. The owner's and the DM's (protocol §4.2, §5). Additive.
- Behaviour: a Ranger with Hunter's Lore has an entry for the creature their Hunter's Mark is on. The engine knew it and told nobody.
- Fixture `hunters_lore.jsonl`: Reed marks a skeleton and his sheet has its nature, which Bren's views never have; then he marks a goblin boss, and the entry says there is nothing to know. Scene `hunters_lane`.

## Agent wire 3, the table wakes its agents over it (CON-96, 2026-12-26; engine contract unchanged)
- New route `GET /table/{id}/agents?relay=…`, over TCP and over iroh (protocol §10): a device says `hello` and the table's agents think there. Close codes 4001 (another device took over) and 4400 (no good `hello`, or a message the wire has no word for).
- `wake` gains `session`, required: an agent's history lives on the device, within one numbered session. `hello` gains `sessions`, the ones the device holds.
- New runtime messages: `writing` (a narration as it is written), `held` (the device can't call the model now, so no wake's time runs) and `usage` (one run's tokens and times: `UsageRecord`, as `usage.jsonl` always had it). `turn_failed` gains `detail`, and `TurnFailure` gains `plan_not_eligible`.
- `deadline_ms` is the time the run may take with the calls held not counted; the table waits 2 s more before it cancels.
- Behaviour at the table: none meant. Until a device takes them, the agents think in the table's process and speak this wire there, over the relay or the server's sign-in as before. The relay, the seat wire, their hashes and the generated Swift are unchanged.
- Fixture `contract/seat/agent/turn.jsonl`: every message above.

## Engine contract unchanged, the core pin with a spell's casts in order (CON-113, CON-114, 2026-12-26)
- No wire type changes and no fixture changes. The core pin moves to core #269's head, d2232c01, with core #267 and core #268.
- A spell a caster has twice, such as a Ranger's Hunter's Mark, lists its free cast before the slot's, every time: `cast/hunters_mark/1` is the free one and `cast/hunters_mark/1/1` spends a slot. The order was random at each asking, so either id could spend either.
- A Druid in a Beast's form keeps her coins at hand, what she is given there, and her attunements over a rest. The form outlasts its Temporary Hit Points: the first blow that took them ended it.

## Agent wire 2, a wake says facts (CON-97, 2026-12-26; engine contract unchanged)
- `wake` gains `context`: `BriefingLine`s, 114 kinds, each a name and its values. The sentences the table wrote into every briefing are templates of the same names in `prompts/briefing.md`, which the agent's runtime fills (protocol §10). New `WakeKind` `drive`, the Narrator playing a held hero's body, which the wire lacked.
- The seat and relay wires, their hashes and the generated Swift are unchanged. No device speaks the agent wire yet.
- Behaviour: none. While the agents run on the table, the table fills the same templates, and every briefing reads as it did.
- Fixture `contract/seat/agent/turn.jsonl`: the first wake carries a `context`.

## Engine contract unchanged, a table reached from any network (CON-101, 2026-12-26)
- No wire type changes and no wire's hash moves. A server started with `nat20 serve --remote` also answers the seat and the art over iroh, one HTTP/1.1 connection to a stream (protocol, the seat server). The relay wire and `/admin` do not answer there.
- A table's link gains `peer`, `via` and `pass` on such a server. Additive: an app that does not know them sits down over `host` and `port` as before.
- Fixture `contract/seat/remote.jsonl`.

## Seat contract 1, what became of the suggested moves (AGT-181, 2026-12-26; engine contract unchanged)
- Additive (protocol §10): the seat wire's `intent` gains `suggestions{seen, tapped}`, what the window alone knows of the rows it was sent for that ask: whether they were on the screen, and which were tapped, in order. Absent when the ask was sent none or the window doesn't say. A `tapped` row below 1 is refused as any number below 1 is.
- `suggest` is unchanged. The protocol now says what it carries at an `explore` ask, where the table does not send it yet.
- New fixture `contract/seat/suggestions.jsonl` with its tape. The seat wire's hash changes; the goldens are stamped by `xtask gen` and the Swift types regenerate.

## Engine contract unchanged, a Druid's forms and a Ranger's prey say what they do (API-103, 2026-12-26)
- No wire type changes. At a level-up the Hunter's Prey options and the lands of the Circle of the Land had no `summary`, and a form of Wild Shape had "You know the form of a Rat for your Wild Shape." Each now has a line of ours, in no numbers of the stat block.
- Pregen files: `skill_choices` answers the Expertise a class asks for (the Rogue's at level 1, the Bard's at level 2), by the class's id as `source`. It took the file's class skills for that answer, and core refused it.
- Fixture `wilds.jsonl`: a Druid reaches level 4 and a Ranger level 3 on every recommended pick. Two characters for it, `druid_l1` and `ranger_l1`; `cast.jsonl`'s list of known pregens has them.

## Engine contract unchanged, a Warlock's gifts told apart (API-102, 2026-12-26)
- No wire type changes. At a Warlock's level-up the invocations taken for one cantrip (Agonizing Blast, Eldritch Spear, Repelling Blast) had the same option id, the cantrip's, so a pick could not say which. Each now has both in its id and its name: `agonizing_blast_eldritch_blast`, "Agonizing Blast (Eldritch Blast)". Metamagic options and invocations have a line of ours for `summary`, where core's rule stood.
- Fixture `gifts.jsonl`: a Sorcerer picks two Metamagic options and a Warlock two invocations at level 2. Two characters for it, `sorcerer_l1` and `warlock_l1`; `cast.jsonl`'s list of known pregens has them.

## 1.0.0-dev.105, options that go to a free space (API-101, 2026-12-26)
- New `ActionOption.spots`: the free spaces an option with `targeting: "point"` can go to, each with the `aim` that names it. Absent on every other option. Additive.
- New aim `{kind: away}`: as far from the other side as the option reaches. New reject reason `no_free_space`. Additive.
- Behaviour: Misty Step and the Blink Dog's Teleport are offered; they were left out of the list with no word. Taking one logs a `moved`.
- Fixture `teleport.jsonl`: Bren reads two Scrolls of Misty Step, one away from a goblin and one back to the post; an aim left out, a target, a taken space and a space out of range are refused.

## Engine contract unchanged, names for two weapon attacks (API-83, 2026-12-26)
- No wire type changes. The second form of a Push weapon's attack is named "Warhammer attack with a push", where it read "Melee Push Attack (Warhammer)", and the hit Cleave adds is "Greataxe follow-through", where it read "Cleave (Greataxe)". Ids are the same. The names move in `m5_fights.jsonl` and `shoved.jsonl`.

## 1.0.0-dev.104, a shove is told (CON-127, 2026-12-26)
- New optional `moved.forced`: true when a blow or a spell pushed or pulled the creature. Absent on a walk. Additive.
- Behaviour: a creature shoved by a Push weapon, Thunderwave or a monster's kick logs a `moved`, after the damage. The engine moved it and the log said nothing, so a view of the map kept it where it had stood and the Narrator was told that nobody moved.
- Fixture `shoved.jsonl`: Bren picks up a Warhammer and hits a goblin with its Push attack; every view has the goblin's `moved`, 10 feet back.

## Engine contract unchanged, a scripted creature minds its conditions (API-85, 2026-12-26)
- No wire type changes and no fixture changes. Behaviour: a scripted creature turned by Turn Undead walks away from the Cleric; a charmed one goes for anyone but its charmer, where it did nothing or roared at the charmer; a Frightened one strikes whom it can from where it stands; a target Invisible to it comes last (protocol §4.4).

## Engine contract unchanged, the core pin with a turned Undead that flees (API-85, 2026-12-26)
- No wire type changes and no fixture changes. The core pin moves to core #266's head, d8a6ee90. An Undead turned by Turn Undead keeps its turn while a walk takes it farther from the Cleric; core skipped that turn. So a turned creature the DM plays is asked to act: it may walk away or end its turn, and has no action. A scripted one ends its turn until the policy's own part (API-85) reads the walk.

## Engine contract unchanged, level 4 (API-84, ENG-50, 2026-12-26)
- No wire type changes. Behaviour: `level_up` reaches level 4. The Ability Score Improvement, which answered `not_implemented`, is asked as two `LevelUpChoice`s of one pick each over the six abilities, and is recommended among the feats. A feat option now has a `summary`, as a spell has.
- Behaviour: a class that may swap a known spell at a new level is not asked, and keeps its spells. It answered `not_implemented`.
- Fixture `level_four.jsonl`: Maren reaches level 4 on every recommended pick, Torva by hand with one point in each of two abilities; two picks for one point are refused; a saved party loads with the same scores.

## 1.0.0-dev.103, what did not take (CON-112, ENG-94, 2026-12-26)
- New event `condition_immune{target, condition, source}`, DM only: a condition `source` tried to lay on `target` did not take, because `target` is immune to it. The Narrator had a failed save and no Prone, and no word that they belong together. Additive.
- Behaviour: a `mirror_image` roll is logged with `failure` too, when no die turns the hit aside. The engine rolled those dice and the log had none of them.
- Fixture `condition_immune.jsonl`: Bren topples a Swarm of Rats, which can't be prone; the DM reads it, Bren's and Maren's views have the hit and the save alone. In `mirror_image.jsonl` the last image's die shows a 1 before the goblin's damage; the lines after it move by one.

## Engine contract unchanged, the core pin with Mirror Image's other dice and blocked conditions (ENG-94, CON-112, 2026-12-26)
- No wire type changes and no fixture changes. The core pin moves to core #265's head, 4afd771f, which brings core #264 and #265. Core now keeps the d6s of a Mirror Image that did not turn a hit aside, and logs a condition an immunity kept off. The table reads neither yet: the wire's part is dev.103.

## 1.0.0-dev.102, whoever laid an effect hears of it (CON-112, 2026-12-26)
- New optional `also` on the visibility scope `owner`: a second creature whose player may see the event. `effect_started` and `effect_ended` carry the effect's `source` there, so a Fighter's player hears that the goblin they hit is sapped, and when it no longer is. Absent when a creature lays an effect on itself, and when the target is dead. Additive.
- New optional `effect_ended.roll`: the roll that used the effect up, such as the sapped goblin's next attack, a helped check or the d6s that lose one of Mirror Image's duplicates. Absent when time, Concentration or a rest ended it. Additive.
- Fixture `sapped.jsonl`: Bren saps a goblin, which spends it on its next attack; Bren's view and the goblin's have both events, Maren's has neither. The older fixtures gain `also` and `roll` on the same events; no other line moves.

## 1.0.0-dev.101, the words of what the engine leaves to the Narrator (CON-112, ENG-83, 2026-12-26)
- New optional `action.narrated`, public: the option's `summary`, or the chosen variant's own rule, on an act whose effect the engine records and does not resolve (Thaumaturgy, Disguise Self, a whistle that calls birds). Absent on every other act. Additive.
- New optional `OptionSpell.ritual`: true on a spell offered as a Ritual, which spends no slot and no use. Additive.
- Behaviour: a Ritual has its own option id and name, `cast/unseen_servant/1/ritual`, "Unseen Servant (Ritual)". It was one more `cast/unseen_servant/1`, told from the others by nothing but its cost, and the ids of the casts beside it moved with it.
- Fixture `narrated_cast.jsonl`: Kit calls an Unseen Servant as a Ritual, which stays on him as an effect, and slams a door with Thaumaturgy; a companion's view has the words and not the effect; a Cure Wounds has none; in a fight the Ritual is not offered. In `item_charges.jsonl` the broken whistle has its words.

## 1.0.0-dev.100, the pool an option spends from (CON-112, API-88, 2026-12-26)
- New optional `ActionCost.pool`: `PoolCost{id, amount}`, the uses of a limited feature an option spends, by the id of the sheet's `resources` line. On options and on reaction offers. Additive.
- Behaviour: a reaction that spends only a pool, such as Tactical Mind or a Monk's redirect, now carries `cost`.
- Behaviour: a Warlock's Pact Magic slots are on the sheet as `spell_slots`, and a cast from one has `cost.spell_slot`. Neither was on the wire.
- Behaviour: a pregen of a class that may swap a spell at a level (Bard, Sorcerer, Warlock, Ranger) loads, keeping the spells its file names. It was refused.
- Fixture `monk.jsonl`: a Monk deflects a goblin's hit, sends it back for a Focus Point, then spends one on a Flurry of Blows. The fixtures' options gain `pool`; no other line moves, but `cast.jsonl`'s list of known pregens, which has the new `monk_l3`.

## 1.0.0-dev.99: a compelled creature on the wire (CON-124, 2026-12-26)
- New (protocol §4.22, decision 0157), all additive. An effect that compels a creature has `compelled{kind, words?, one_turn?}` on its line in `effects` and on `effect_started`; `effect_ended` gives its `reason`. These are public, and another player's view of a creature gains `effects` with such lines only. New event `turn_driven{actor, by, hold, one_turn?}`. `legal_actions` gains `driven{by, kind, words?, one_turn?, walk_to?}`. An option may say `takes_words`, and `submit` takes `words`, which never name a DC or an AC. New command `release{actor, why}`. New reject reason `resist_first`.
- Behaviour: a turn of a creature that a hold keeps from turn to turn opens with the option `resist` and nothing else. On a failed save, and on a turn under Command, only `dm` decides for the creature, and `give`, `steal`, `loot`, `drop`, `equip` and `unequip` by it are refused.
- Behaviour: out of a fight an option that compels never lists a creature of the party's side among its targets, and refuses one sent anyway (`invalid_target`). A fight with no foe left goes on while a standing hero is held.
- Behaviour: the options of Command's words are `drop` and `grovel`, and a scripted creature under a word follows it, where it stood still.
- New fixture `compelled.jsonl` (scene `word_yard`): a Command that drops a sword, a Suggestion resisted on its second turn, and one the DM releases. `errors.jsonl` line 3 lists the new command.

## Engine contract unchanged, the core pin with Compelled (ENG-65, ENG-93, MON-28, API-99, 2026-12-26)
- No wire type changes and no fixture changes. The core pin moves to fork `master` 68470061, which brings core #261 to #263. #261 and #262 (decision 0157): one effect, Compelled, by which a creature's turn is not its own. Command lays it for one turn, and Suggestion, Dominate Person, a possession and a lycanthrope's curse until it is resisted or ends.
- Behaviour: Command's five words are five effects, `spell/command/approach` and so on, where one narrated `spell/command` stood. A creature a word holds is offered only what the word allows. A scripted one stands still on that turn, and a party member is offered `compelled/drop`, `compelled/grovel` or `compelled/resist` by its core name, until the wire has its own part of this (CON-124).
- New content: the four lycanthropes as `monster`s, `werewolf`, `wererat`, `wereboar` and `weretiger`, each with its three forms as Bonus Actions and the bite that lays the curse.

## 1.0.0-dev.98, the dice of Mirror Image (CON-126, 2026-12-26)
- New roll kind `mirror_image`, public: the d6s rolled for a creature's images when a hit lands on one of them, logged right after the attack. Additive.
- Behaviour: an attack that hits a creature and strikes one of its images reads `hit`, with no damage after it. It read `miss` for a total that beat the AC, and its d6s were in no event.
- Fixture `mirror_image.jsonl`: Ilsa reads a scroll of Mirror Image, and a goblin's hits land on her images.

## Engine contract unchanged, the core pin with the spells of levels 0 to 2 (DAT-7 to DAT-11, 2026-12-25)
- No wire type changes. The core pin moves to fork `master` 6fb2cbf, which brings New trades' core #251, #257, #258 and #259: core has 119 of the SRD's 141 spells of levels 0 to 2, each on its classes' lists. The other 22 wait for rules core lacks (`tasks/new-trades/DAT-11.md`). It also brings core #260, monster spellcasting with the Cultist Fanatic (ENG-64), which no scene uses yet.
- Behaviour: a spell cast with a weapon in hand names it: True Strike is one option for each weapon, "True Strike (Longsword)". Option ids keep their shape.
- Behaviour: `break_ensnaring_vines`, an action every creature has, is offered only while the vines of Ensnaring Strike hold somebody in reach, the actor included, and is never listed as unavailable.
- Burning Hands from a level 1 slot deals 3d6, as the SRD says; core had 4d6. Fixtures re-recorded at their seeds: `area.jsonl` and `m4_party.jsonl` roll one die fewer, so the rolls after it move. In `m4_party.jsonl` Ilsa now sends all three of her Magic Missile's darts at the last goblin, which ends the fight on the same line, and Maren spends a Hit Point Die in the short rest too, so that her save to keep Concentration still fails. `level_up.jsonl` and `roster.jsonl` list the new spells among the choices.

## 1.0.0-dev.97, a scene's variants of who stands in it (API-98, 2026-12-25)
- New optional `SceneFile.stands`: one to three plain ids, DM only. Loading such a scene logs a d6 (`roll`, roller `world`, DM only) and the new event `scene_stands{variant, roll}` (DM only) right after `scene_loaded`. A scene without it loads as before and logs neither.
- Fixture `scene_stands.jsonl`: two different picks from one seed, and a player's `events` with neither the roll nor the variant.

## Engine contract unchanged, the core pin with the Bard, Druid, Monk and Rogue (CHR-24 to CHR-27, 2026-12-25)
- No wire type changes and no fixture changes. The core pin moves to fork `master` 70731ca, which brings New trades' core #245, #246, #248 and #249: four new classes, levels 1 to 4, with the College of Lore, the Circle of the Land, the Warrior of the Open Hand and the Thief. A pregen file may name any of the twelve SRD classes; no pregen, pack or hero template does yet for these four.
- Weapon Mastery takes only kinds of weapon the hero is proficient with, for every class.

## Relay behaviour, the session of a model call (AGT-198, 2026-12-25; engine contract unchanged)
- No wire type changes and no hash changes: a call's body stays opaque. Every body carries `prompt_cache_key`, one per agent's session, and the device sends its value as the headers `session-id` and `session_id` (protocol §10). A device that doesn't yet plays on as before, with fewer reads from the cache.

## 1.0.0-dev.96, the core pin with the old four's gaps (CHR-23, 2026-12-25)
- Doc only: `PregenSkillChoice.source` may name a class feature's effect, such as `nat20_core::effect.wizard.scholar`. A pregen file answers the Wizard's level 2 Scholar there; no field changes and no fixture changes.
- The core pin moves to fork `master` 1c8638b, which brings New trades' core #243.
  - A Cleric may take Thaumaturge for her Divine Order: one more cantrip, and Wisdom on Intelligence checks with Arcana or Religion.
  - Turn Undead is one more Magic action for a Channel Divinity use.
  - A Wizard regains spell slots at a Short Rest with Arcane Recovery, and gains Expertise at level 2 with Scholar.
  - Out of a fight, the Wizard is offered a Ritual in her book as a Ritual, whether or not she prepared it.
- `content.lock` moves to studio #24: Ilsa answers Scholar with Arcana, and the Wizard's template names the skills it prefers for a hero made at level 2 (`level_two_skills`).
- Behaviour: `level_up` labels a skill prompt that gives Expertise "Expertise"; it was "Skill Proficiency", as the prompt that trains a new skill still is.
- Fixtures re-recorded at their seeds, and no roll moved: Turn Undead joins a Cleric's options, unavailable lists and features; Ilsa's sheet gains Arcane Recovery, Scholar and Expertise in Arcana; and in `m4_party.jsonl` (line 51) her Short Rest brings back one spell slot.

## 1.0.0-dev.95: a weapon drawn or stowed with an attack (API-97, 2026-12-25)
- Behaviour (protocol §4.20): in a fight, `equip` and `unequip` of one weapon alone may go with an attack of the Attack action, one weapon per attack, when the turn's object interaction is spent. A hero who picks a sword up can take it in hand and strike with it in the same turn. Drawn before the attack, it holds the Action: `legal_actions` offers nothing else that costs it until the attack is made. No type, field or reason is added.
- New fixture `weapon_with_attack.jsonl` (scene `ground_yard`). `equip.jsonl` line 27 now tries to take off a cloak, which still needs the spent interaction, where it drew a sword that an attack now pays for.

## Engine contract unchanged, the core pin with weapon changes (2026-12-25)
- No wire type changes and no fixture changes. The core pin moves to fork `master` 04f43f6, which brings core #242: core counts the one weapon a hero may draw or stow with each attack of the Attack action. The table does not ask for it yet (API-97).

## Engine contract unchanged, the core pin with the Warlock (2026-12-25)
- No wire type changes and no fixture changes. The core pin moves to fork `master` baad5af, which brings New trades' core #239, #240 and #241. A Warlock regains Pact slots with Magical Cunning out of a fight. A Fiend Warlock gains temporary Hit Points when a foe near her drops, and has her patron's spells. She chooses Eldritch Invocations: one at level 1 and three by level 2, from nine, Pact of the Blade and Pact of the Tome among them. Pact of the Blade is one more Bonus Action in her offers, with a variant for each weapon; the Tome's cantrips and Rituals come through the level-up session's choices.

## Seat contract 1, what a thing has in it and its buttons (CON-117, 2026-12-25; engine contract unchanged)
- Additive (protocol §10): a sheet's `things` gain `state`, one line of what the thing has in it now (whether it serves its owner, how many more times it will work, whether the owner has learned the tool), and `moves: [{line, says}]`, the buttons its row offers out of a fight, each with the hero's words it sends as `text`. A thing neither worn nor in hand also carries `give`, the words that hand it to `{who}`. All three are left out when empty, so an older tape reads as before.
- Behaviour: the words of `item_used` follow what the thing is: a flask is thrown, a scroll read, a poison put on a blade, where every thing but a light was drunk. The engine's own `text` says "uses" for a thing that is not drunk or lit; no field changes and no fixture's text does.
- New fixture `contract/seat/things.jsonl` with its tape.

## Engine contract unchanged, the core pin with Metamagic (2026-12-25)
- No wire type changes and no fixture changes. The core pin moves to fork `master` 9749c80, which brings New trades' core #237 and #238. A level 2 Sorcerer chooses two of the ten Metamagic options. Each option she knows is one more action in her offers, with no cost. Careful and Heightened Spell's actions target creatures. While an option is chosen, a spell it can change costs its Sorcery Points more; with Quickened Spell, a Bonus Action instead of the Action.

## Seat contract 1, who is thinking and whose line lands (CON-119, 2026-12-25; engine contract unchanged)
- Additive (protocol §10): the seat wire's `busy` gains `who`, everyone the table waits on now (companions' handles, `dm` for the Narrator), and `lands`, the one whose words or deed the story is waiting for. Both are left out when empty, so an older tape reads as before.
- Behaviour: `on` names the one in `lands` when there is one, not simply the newest wait: a companion with the floor keeps the line while the others decide whether to raise a hand. In English the Narrator's line is "The Narrator is thinking", as the rest of the app names them.
- New fixture `contract/seat/thinking.jsonl` with its tape.

## 1.0.0-dev.94: attunement, charges and what is destroyed (API-94, 2026-12-25)
- Additive (protocol §4.21): command `attune{actor, item, end?}`, the DM's, held until the creature's next Short Rest; reasons `attunement_full` and `cannot_attune`; events `attuned` and `attunement_ended` for the owner and the DM.
- Additive: the sheet's `equipment` lines gain `attunement` (`needed`, `pending`, `attuned`) and `charges{left, max}`, for the owner and the DM, left out for an item with neither.
- Additive: the public event `item_destroyed{actor, item}`; roll kinds `last_charge` (public, the d20 for an item's last charge) and `item_recharge` (DM only, the dice an item rolls at dawn). Dawn comes at the end of `rest_night` and for the days before a roster's next contract or site.
- Additive (protocol §4.15): a saved character carries `attuned` and `charges_spent`, left out when empty; the roster's `format` stays 2.
- A fix, no wire type: casting from a wand no longer logs `item_used`, which said that the wand was given to its target. Only a thing used up logs it, as the protocol says. A slotless magic item (a Stone of Good Luck) now works for whoever carries it from the start, or was given it or looted it.
- New fixtures `attunement.jsonl` (scene `ground_yard`) and `item_charges.jsonl` (scenes `ground_yard` and `vale_town`). `equip.jsonl` gains `attunement` on its magic items and nothing else; `errors.jsonl` line 3 lists the new command. The seat wire carries the engine's events and the sheet, so its schema bundle, hash and the Swift types regenerate; the seat's own messages are unchanged.

## 1.0.0-dev.93: a check with a tool (API-93, 2026-12-25)
- Additive (protocol §4.3): both kinds of `request_check` take an optional `tool`, an item id. The roll uses the tool's own ability, adds the Proficiency Bonus once when the creature is proficient with the tool, and has Advantage when it is also proficient in the check's skill; its `label` names the tool. A tool the creature doesn't carry is `rejected`, `not_carried`; an item that is not a tool, or a tool on a saving throw, is a `bad_request`.
- Additive (protocol §4.2, §5): the sheet's `tools` lists the tools a creature is proficient with (`ToolLine{id, name}`), for its owner and the DM, left out when there are none.
- New fixture `tool_checks.jsonl` (scene `tool_yard`). Fixtures whose sheets now list `tools` gain that field and nothing else: `cast`, `cleric_combat`, `equip`, `escort`, `explore_actions`, `goods`, `grapple`, `ground_items`, `help_combat`, `level_up`, `m4_party`, `paladin`, `potion`, `pregens`, `rest`, `roster`, `sheet`. The seat wire carries the sheet, so its schema bundle, hash and the Swift types regenerate; the seat's own messages are unchanged.

## Engine contract unchanged, the core pin with Horde Breaker and the Hunter's Prey changed at a rest (2026-12-25)
- No wire type changes and no fixture changes. The core pin moves to fork `master` 0f31d9d, which brings New trades' core #235 (Horde Breaker) and #236 (the Hunter's Prey changed at a rest).

## 1.0.0-dev.92: wear and wield what you find (API-90, 2026-12-25)
- Additive (protocol §4.20): commands `equip{actor, item}` and `unequip{actor, item}`, the DM's; public events `item_equipped` and `item_unequipped`; reason `cannot_equip`. Out of a fight both are free. In a fight, on the actor's own turn, a weapon or a worn thing takes the turn's one object interaction, a Shield the Action, and armor is `wrong_mode`; a change renews the prompt.
- Additive: `EquipSlot` (pregen files and the roster) gains `headwear`, `cloak`, `gloves`, `boots`, `amulet`, `ring_1` and `ring_2`. A saved roster now names the slot of a worn cloak or ring, where it was saved as carried; an older roster reads as before.
- New fixture `equip.jsonl` (scene `ground_yard`); `errors.jsonl` line 3 lists the two new commands in its message. The seat wire carries the engine's events, so its schema bundle, hash and the Swift types regenerate; the seat's own messages are unchanged.

## Engine contract unchanged, the core pin with the narrated A5E items, the Ranger and the Sorcerer (2026-12-25)
- No wire type changes. The core pin moves to fork `master` 1d61b13, which brings Things' core #227 and #234 (75 A5E magic items the Narrator tells) and New trades' core #228 (the Ranger), #229 and #231 (the Sorcerer), #232 (an Expertise prompt at level up) and #233 (Druidic Warrior and Blessed Warrior). Values change: a Cleric's level 2 spell choice also offers Detect Poison and Disease, which came with the Ranger's list.
- Fixtures re-recorded for that option only: `level_up` (lines 10, 12, 14 and 15) and `roster` (line 5).

## 1.0.0-dev.91: a truce ends a fight (AGT-193, 2026-12-24)
- Additive (protocol §4.4): `EndCombatReason` gains `truce` and `CombatOverReason` gains `truce`. `end_combat{truce}` is accepted in any fight once a whole round has passed with no attack, saving throw or damage roll and no damage taken; nobody wins, the other side becomes `neutral`, and nobody moves. `EncounterView` gains `truce_available`, left out while false (DM view only, protocol §5). A scene file or `start_fight` that lists `truce` in `end_reasons` is refused, as `surrender` is.
- New fixture `truce.jsonl` (scene `truce_yard`). The seat wire carries the engine's state, so its schema bundle, hash and the Swift types regenerate; the seat's own messages are unchanged. Decision 0158.

## Engine contract unchanged, the core pin with Ritual casting (2026-12-25)
- No wire type changes. The core pin moves to fork `master` a49c5cf, which brings New trades' core #223: a spell with the Ritual tag that a caster has ready (Detect Magic, Speak with Animals, Unseen Servant) is also offered as a Ritual out of a fight, at its own level, with no slot or use. Values change: such a spell can have one more option in a caster's offers out of a fight, with a cost that spends no slot. In a fight nothing changes.

## Engine contract unchanged, the core pin with A5E gear and New trades' conditions (2026-12-25)
- No wire type changes. The core pin moves to fork `master` edc0fd8, which brings Things' core #218 (62 A5E gear items) and #221 (Curare and the advanced and potent poisons, the Stunned condition), and New trades' core #215 to #220 (Unconscious and Deafened, Invisible, Bardic Inspiration, Cutting Words and Deflect Attacks, Wild Shape, the narrated spells' named effects). Values change: an Unconscious creature is also Incapacitated and Prone, each logged as its own `condition_added`; an Incapacitated creature rolls Initiative with Disadvantage; a hit from within 5 feet on an Unconscious creature is a Critical Hit and costs two failed death saves; a new action `shake_awake` is listed (as `unavailable` once the Action is spent); a Cleric's level 2 spell choice lists Blindness/Deafness, and Lesser Restoration also ends Blinded and Deafened.
- Fixtures re-recorded at their seeds (`allies`, `carry`, `duel`, `help`, `level_up`, `m3_trail`, `m5_fights`, `merchant_death`, `own_move`, `potion`, `rest`, `roster`, `scene_deeds`, `site`, `turn_budget`), except: `cleric_combat.jsonl` moves to seed 235 (was 118), where Maren still acts first, heals Bren from 0 and every step stays legal, and `help_combat.jsonl`'s second and third sessions move to seed 6 (were 1 and 7), where Ana still goes first, fails and then stabilizes Bren, and Tactical Mind still turns a failed check into a success.
- Dina's digest (`nat20-devkit`) accepts a replay that logs more events than the run recorded, as long as every recorded event comes back in its order.

## Engine contract unchanged, the core pin with Spell Scrolls of levels 2 and 3 (2026-12-24)
- No wire type changes. The core pin moves to fork `master` d1fc607, which brings Things' core #197 (26 more adventuring gear items) and #198 (a plain ability check, the Spell Scrolls of levels 2 and 3, and their reading check). The engine's plain ability check, today only a Spell Scroll's reading check, is logged as a `roll` of the existing kind `ability_check`, labelled "an Intelligence check", against a DC whose `dc_source` is `rule` (10 plus the spell's level, a rule of the game as a death save's DC 10 is). No fixture changes: no fixture reads a scroll.

## Engine contract unchanged, the core pin with magic items (2026-12-24)
- No wire type changes. The core pin moves to fork `master` 5c208cd, which brings Things' core #193 (the magic-item seed, the +1 weapon, shield and ammunition, Adamantine and Mithral Armor), #194 (attunement), #195 (charges, the Pipes of Haunting) and #196 (casting a spell from an item: the Wand of Magic Missiles, the Circlet of Blasting, and Spell Scrolls for the cantrips and level 1 spells). No fixture changes. The table does not yet carry attunement, charges or their events (`AttunementChanged`, `ChargesSpent`, `ChargesRegained`, `LastChargeRolled`); that is API-94. An unknown engine event is dropped at the adapter as before.

## Engine contract unchanged, the core pin with Weapon Mastery and new gear (2026-12-24)
- No wire type changes: the core pin moves to fork `master` 7f2fd22, which brings New trades' core #186 (Light) and #189 (Weapon Mastery, applied by itself as SRD 5.2.1 has it) and Things' core #185 (tool checks), #187 (Heavy), #190, #191 and #192 (thrown and used gear, Antitoxin, Basic Poison, the Net). Values change: a weapon's mastery (Sap, Cleave and the others core has) now takes effect and is logged, so every fixture with a weapon hit re-records; a saving throw against Poisoned or Charmed now gets Dwarven Resilience's and Fey Ancestry's Advantage.
- Fixtures re-recorded at their seeds, except: `m3_trail.jsonl` moves to seed 88 (was 54), with every Milestone 3 feature still shown, and `nat20-duel`'s seeded trail test follows; `m5_fights.jsonl` moves to seed 176 (was 30), where both fights are won and the rats still arrive on round 3, and the yard fight no longer shows a move refused for lack of movement; `fight_terms.jsonl` keeps its steps, with a turn retargeted where Weapon Mastery changed who stands.

## Seat contract 1, what for and then where (CON-111, 2026-12-24; engine contract unchanged)
- Additive (protocol §10): the fight's move line opens the Go pick, purposes first, then places. `Choice` gains `pick` (`ChoicePick`: `title`, `back?`, `note?`), how the pick in `next` is headed, and `go` (`ChoiceGo`: `purpose`, `under?`, `reach?`, `reach_line?`); `options` gains `back` and `note`; `ChoiceAct` gains `disengage_move{to}`, a Disengage and then the walk, beside `dash_move`. A client that knows none of them still shows and answers the lines by `label` and `number`.
- Behaviour: a destination has one line, not a walk and a Dash; one too far for a Dash is named in `note`. The intent `back` returns to the pick above, not always to the turn's own list.
- New fixture `contract/seat/go.jsonl` with its tape.

## Seat contract 1, a place is named before its opening (2026-12-23; engine contract unchanged)
- Order only, no field changes (protocol §10): the `situation` that first names a scene's `place` comes just before the narration that opens it; it came after it, so a window could only guess which of the last paragraphs belonged to the new place, and hid the last words told on the way behind "Turn the page" (Stas's phone run). The app reads both orders (nat20-app).

## 1.0.0-dev.90: what a reaction costs, and a Paladin at the table (2026-12-23)
- Additive (protocol §3): `ReactionOption` gains `cost` (`ActionCost`), left out when the option spends no more than the reaction. Divine Smite is offered twice under one id, free once a day and with a slot; the cost tells them apart. Shield now carries its slot (`m4_party.jsonl`, `reactions.jsonl`). Spells in a reaction prompt come after the other options, the ones that spend no slot first; core lists them in no fixed order.
- Values change (protocol §4.2): the sheet's `spells` lists what a feat or a species gives, Magic Initiate's cantrips and spell. Healing with no dice (Lay On Hands) logs no empty `healing` roll, and its `healed` has no `source_roll`, as fixed damage has none. Lay On Hands lists its actor among the targets, and its variants are named after what they do ("5 Hit Points", "Cure poison"). "Paladin's Smite" keeps its apostrophe.
- New fixture `paladin.jsonl` (scene `paladin_camp`, the build `kit`); `cast.jsonl` cs-4 names the fifth build. The seat wire carries the engine's sheet and state, so its schema bundle and the Swift types regenerate; the seat's own messages are unchanged.

## Seat contract 1, the agent wire (2026-12-20; engine contract unchanged)
- New wire (CON-96, decision 0140, protocol §10): `RuntimeMessage` (`hello`, `tool_calls`, `turn_done`, `turn_failed`, `cancelled`) and `RefereeMessage` (`welcome`, `wake`, `tool_results`, `cancel`, `resumed`, `scene_reset`, `stale`), with `AgentToolCall`, `AgentToolResult`, `WakeKind`, `TurnFailure` and `CallRefusal`. `generated/nat20-seat.wires.json` gains `agent` (version 1 and its hash); the schema bundle carries the new messages. New fixture `contract/seat/agent/turn.jsonl`, replayed against the referee on a scripted Narrator. The seat and relay wires, their hashes and the generated Swift are unchanged: the device's agent runtime is a Rust crate (CON-98), so the app has no Swift types to read here.

## Seat contract 1, the hero's doodle on the book's page (2026-12-20; engine contract unchanged)
- Additive (CON-110, protocol §10, own-hero design §4.6, decision 0150): `BookPage` gains `doodle` (`SeatThemed {light, dark}`, art paths `heroes/<theme>/<species>-<he|she>-<trade>.webp`), left out until what the hero is, the trade and how the hero is spoken of are all written; "they" takes one of the two figures by the hero's name. The art route serves `heroes/<light|dark>/<file>.webp` from `portraits/heroes/` of the content root once a `book` page named it. `contract/seat/arrivals.jsonl` carries it from the trade's answer on (`halfling-she-wizard`). The seat wire's hash changes; a reader that does not know the field shows the page as before.

## Seat contract 1, a live game in Russian (2026-12-19; engine contract unchanged)
- Additive, admin only (CON-82, protocol §10): `TableSource::Adventure` gains `language` (`en` or `ru`, English when absent), as the replay and the arrivals book already take it. A Russian game's Narrator and AI players are told to write in Russian, with the pack's Russian names, and its seat speaks Russian: the table's title is the pack's `title_ru`, `hello` carries the Russian `language` and names, and the seat's lines use the pack's Russian words. `contract/seat/adventure.jsonl` opens a Russian table (its title «Тихая мельница») and shows `de` refused. The seat and relay wires and their hashes are unchanged; the schema bundle and the Swift admin types regenerate.

## 1.0.0-dev.89: picking an item up in a fight (2026-12-19)
- Additive (protocol §4.19, API-81): `ActionOption` gains `items` (`ItemCandidate {handle, item, name, distance_ft, in_range}`), left out when empty, so every older fixture is unchanged. Core's Pick Up is listed as the `pick_up` option while an item lies where the actor could reach it; `submit.targets` names the item by its handle. Its `action` names the item's handle and `item_picked_up` follows, as out of combat. New fixture `ground_fight.jsonl`. The seat and relay wires are unchanged: the seat sends its own choices, not the options.

## Engine contract unchanged, a monster's priced weapon stays on it too (2026-12-19)
- No wire type changes (protocol §4.19, Copilot on table #862): `drop` and `place_item` also refuse a weapon only one monster's stat block equips that carries a weight and a price, such as the Guard Captain's 2d10 Longsword (`guard_captain_longsword`), as `bad_request`. `ground_items.jsonl` gains gr-20.

## Engine contract unchanged, a creature's own weapons stay on it (2026-12-19)
- No wire type changes (protocol §4.19, Copilot on table #854): `drop` and `place_item` refuse a stat block's own weapon, a natural one such as a wolf's Bite or a monster's stat-block weapon, as `bad_request`; nothing of it lies on the ground. `ground_items.jsonl` gains gr-19.

## 1.0.0-dev.88: items on the ground (2026-12-19)
- Additive (protocol §4.19, core #161's world items): commands `drop{actor, item}` (result `{handle}`), `place_item{item, handle, at}` and `pick_up{actor, item}` (out of combat); events `item_dropped`, `item_placed` and `item_picked_up`, all public; `State` gains `ground_items` (`GroundItem` for the DM, `GroundItemObserved` with `distance_ft` for a player), left out when nothing lies on the ground, so every older fixture is unchanged. New fixture `ground_items.jsonl` (scene `ground_yard`); `errors.jsonl` c-3 lists the three new command names. The seat wire carries the engine's events and state, so its hash changes too; the goldens are stamped by `xtask gen` and the Swift types regenerate.

## Seat contract 1, the arrivals book takes own words on how the hero is spoken of (2026-12-19; engine contract unchanged)
- Behaviour, no type changed (CON-90, own-hero design §4.1, protocol §10): at the pronoun's question `options` now carries the own-words option under the rows, as the name's, the past's and the one thing's do. The clerk takes the book's word out of the words (on the model his `pronoun` turn; with no model, the one pronoun whose word stands in them); the page keeps the short word, the words go into the hero's own account. Words that name none are noted and he asks again. His pen word to any answer about the pronoun now stands in quotes, as his other lines do. `arrivals.jsonl` is unchanged: its visit takes the pronoun from a written name.

## Seat contract 1, the arrivals book's answers come as suggestions (2026-12-19; engine contract unchanged)
- Behaviour, no type changed (CON-90, own-hero design §4.1, decision 0147, protocol §10): at a `book` ask the answers to the clerk's question are no longer `options`. They come after the ask as `suggest{state: rows, rows}`, the message a scene's ask gets, and a row is answered with `text` carrying `suggestion{n, edited: false}`. On the model the rows are written by the clerk for this hero; the book's written answers are the rows with no model and whenever his turn falls back. `options` keeps what is no answer to the question: own words, "Someone less common.", the offers after a "but", the description's three, the strike and "Sign.". A window that reads only `options` at a `book` ask no longer sees the answers: the Fine Print app takes this up in the PR that pulls these goldens. `contract/seat/arrivals.jsonl` is re-recorded: the same visit, seven of its asks followed by `suggest`, and the rows answered as text with their number.
- The page goes again, unchanged, when the options sent with it are gone and rows are all there is (after "Someone less common."), so a `book` event always ends the options before it and a window never keeps an option the table no longer takes. `arrivals.jsonl` takes "Someone less common." once and shows the page, the ask and the thirteen rows that follow.
- The seat wire's hash stays; the schema bundle and the Swift types regenerate for their doc comments.

## Seat contract 1, the Mac's table launcher reads what it can open (2026-12-19; engine contract unchanged)
- Additive, admin only (CON-106, nat20-app `docs/table-launcher-design.md` §5, decision 0148, protocol §10): `GET /admin/adventures` (`AdventureList { adventures: [AdventureInfo { id, title, hero? }] }`), `GET /admin/heroes` (`HeroList { heroes: [HeroInfo { id, name, species, trade, level, written, face }] }`) and `GET /admin/heroes/{id}/face` (`image/jpeg`, or 404 `not_found`); `TableInfo` gains `hero?`, the hero an arrivals table saved. `xtask gen` now also writes `generated/Admin.generated.swift`, the `/admin` types for the launcher. The fixture `contract/seat/admin-lists.jsonl` is new. The seat and relay wires, their hashes and `Wire.generated.swift` are unchanged.

## Engine contract unchanged, the bestiary review's core fixes (2026-12-18)
- No wire type changes (core #164 to #172, Stas's 14 bestiary review findings): a 15-foot Cone is now 15 feet wide at its end, so Burning Hands and the dragonborn's cone breath catch fewer creatures in `m4_party.jsonl` (mp-25) and `m5_fights.jsonl` (mf-179, mf-193), re-recorded; a repeat save cites the stat block's DC as its first save does (`dc_source: stat_block`, the Chuul's Tentacles). The core pin moves to fork `master` 9d2803e.

## Seat contract 1, the player's choice of the Narrator's voice (2026-12-17; engine contract unchanged)
- Additive (AGT-184, protocol §10): `PageMessage` gains `voice { voice: NarratorVoice }` (`plain`|`fireside`|`appetite`|`defence`|`dare`), sent before each `resume` and on each change; nothing answers it. The seat wire's hash changes; the goldens are stamped by `xtask gen` and the Swift types regenerate. No engine fixture: no request or response of the engine wire changes; the seat's test `the_window_chooses_the_narrators_voice` shows the message.

## Seat contract 1, a made hero sits at a live game (2026-12-18; engine contract unchanged)
- Additive, admin only (CON-92, own-hero design §6.2, protocol §10): `TableSource::Adventure` gains `hero?: string`, a hero the arrivals book saved in the characters folder. The hero takes the phone's seat in the seat of the companion who shares the hero's trade, built from the hero's build at every scene load (`load_scene.cast`), with the hero's name and look; `nat20 new <adventure> --hero <id>`. A hero that is not saved, or one with `table`, `party` or `seat: ai`, is 422 `bad_adventure`; `adventure.jsonl` gains two.

## Seat contract 1, a level-up's suggested pick is marked (2026-12-18; engine contract unchanged)
- Additive (CON-88): `ChoiceAbout` gains `recommended?` (`true` only). The human's level-up list keeps its first line, the suggestion, and each option now also carries its `name` and `about.summary` apart from the label, with `about.recommended` on the engine's suggested picks, so the app's level-up page shows the name, the line on it and the suggested mark without parsing the label. No fixture holds a level-up list; a unit test in `choices.rs` covers it.
- The seat wire's hash changes; the goldens are stamped by `xtask gen` and the Swift types regenerate.

## Seat contract 1, the arrivals book says what it asks and what its offers are (2026-12-18; engine contract unchanged)
- Additive (CON-88, protocol §10): `ChoiceAct` gains `own_words {}` and `strike {observation}`, and `BookPage` gains `asking?`, the field he asks now, so the app marks that line of the form. In the arrivals book, the "Say it in my own words." option carries `own_words`, so the app draws a field in its place, and each "Strike: …" option at the reading carries `strike` with the line's place in the page's `observations`, so the app strikes the line the player touches. Picking either by number does what it did. `contract/seat/arrivals.jsonl` gains the nine options' `act`, and six more `book` events, each the page before it with `asking` set (re-recorded; every other line is the same but its `seq`).
- The seat wire's hash changes; the goldens are stamped by `xtask gen` and the Swift types regenerate.

## Engine contract unchanged, Escape names its grappler (2026-12-18)
- No wire type changes (ENG-71, core #160): the Escape option is now `single` with the creatures holding the actor as its targets, and a hero held by two breaks one hold per Escape, against that hold's DC. An Escape with no target still works when one creature holds the actor; with two or more it is refused `needs_target`. `grapple.jsonl` re-recorded (the option's targets, "bren uses Escape on crab."). The core pin moves to core #160's head (6d52ea8), which also carries core #159: Basilisk with Petrified, Giant Frog, Mule, Shrieker Fungus.

## Seat contract 1, the arrivals book's clerk on the model (2026-12-17; engine contract unchanged)
- Additive, admin only (CON-90 part 4, protocol §10): `TableSource::Arrivals` gains `clerk?: ArrivalsClerk` (`model`|`book`). Absent or `model`, the clerk plays on the model with `prompts/clerk.md` and the phone makes his calls, so the table's link carries `relay` and `calls` is on; `book` keeps the clerk with no model. The fixture `contract/seat/arrivals.jsonl` opens its table with `clerk: book`.

## Seat contract 1, the arrivals book (2026-12-17; engine contract unchanged)
- Additive (CON-90, own-hero design §4.1 to §4.6, protocol §10; Stas picked the seat writing the page's words, 2026-12-17): `TableSource::Arrivals { language? }` opens a visit to the arrivals book (`TableKind::Arrivals`); new `TableEvent::Book { book: BookPage }` (`fields[] {field, written?}`, `description[]`, `observations[] {text, struck}`, `closed`) and `HumanPrompt::Book {}`. The clerk's lines are `narration` from `clerk`, the answers `options`. New fixture `contract/seat/arrivals.jsonl`: one whole visit in English with Ann, an objection, a number off the list, own words, "No. Write: …", the reading and one strike.
- The seat wire's hash changes; the goldens are stamped by `xtask gen` and the Swift types regenerate.

## Seat contract 1, a live game names who sits (2026-12-16; engine contract unchanged)
- Additive, admin only (MAP-47, characters design §6.3, protocol §10): `TableSource::Adventure` gains `table?: TableSeats { party, human? }`: the characters by their `characters/<id>/` folder, in seat order, and whose seat is the human's, instead of the world's default table. `nat20 new` and `nat20-dev play` take `--table <human>,<ai>,…`. A table that names nobody, a character twice, a bad name, someone not in `characters/`, a human not at the table, a character the first scene doesn't stand from their own build, or one it stands left out is 422 `bad_adventure` before the table opens; `adventure.jsonl` gains two. The seat and relay wires, their hashes and the Swift types are unchanged.

## 1.0.0-dev.87, who sits in a scene's party seats (2026-12-14)
- Additive (CON-92, own-hero design §6.2, protocol §2): `load_scene.cast?: CastSeat[]` (`{handle, pregen}`) builds a party creature the scene file places from another pregen, at the same place and handle: a made hero takes the seat of the companion who shares the hero's trade. A made hero's build is `<id>/build.json` in the player's characters folder, found by its `id` with the companions' (MAP-47); two builds with one id are refused. New fixture `cast.jsonl` on `dark_cellar`: a hostile seat, a seat twice and a missing pregen refused, then Ilsa's build in Bren's seat.
- The seat wire's hash changes; the goldens are stamped by `xtask gen`.

## Engine contract unchanged, the companions' builds in `characters/` (2026-12-15)
- No wire type changes (MAP-47 part 1, characters design §6.1, protocol §2.1 and §2.2): the four pregens move word for word to `characters/<character>/build.json` (Bren, Torva, Maren, Ilsa), their `id`s unchanged, so no scene and no fixture changes; the engine finds a build by its `id` among the folders and refuses an id two builds share. `pregens/` goes; the hero templates move to `characters/templates/`. `NAT20_PREGENS_DIR` keeps its name and now names a characters folder.

## Engine contract unchanged, the goblin in our registry overlay (2026-12-14)
- No wire type changes (CHR-17, own-hero design §4.7, protocol §2.2): core loads `content/registries/` beside its own registries (core #158, `add_registry_overlay`), so a pregen or a template may name `nat20_demo::species.goblin`: Small, Darkvision 60 ft. and the Goblin Warrior's Nimble Escape (the Hide half words only). The core pin moves to core #158's head (559bc75), which also carries core's merged Dependabot updates.

## Engine contract unchanged, hero templates and the pregens' lights (2026-12-14)
- No wire type changes (CHR-16, own-hero design §4.9 and §5, protocol §2.2): `pregens/templates/` holds one template per trade and the species defaults they share; `nat20_api_server::template` composes them into a pregen file. The four pregens now carry their class packs' lights (Fighter and Barbarian 10 Torches and 2 flasks of Oil, Cleric a Lamp, Wizard a Lamp and 10 flasks of Oil), so 29 fixtures are re-recorded: only `legal_actions` options (`use/torch`, `use/lamp`), sheets' and rosters' `equipment`, and `unavailable` lists changed; no roll moved.

## 1.0.0-dev.86, a scene's light (2026-12-14)
- Additive (API-80, own-hero design §5 and §7 E11, protocol §2.1 and §5): new `Light` (`bright`|`dim`|`darkness`); `SceneFile.light?` sets core's ambient light when the scene loads; `State` (DM and player views) gains `light?`, left out while Bright, public. The seat's `Situation` gains `light?` from the human's own state; a text scene's header may carry `light` and `endings`, written into the generated scene JSON.
- New fixture `darkness.jsonl` on the test scene `dark_cellar` (light `darkness`): Bren's state shows the dark, Bren's longsword attack on a goblin he cannot see rolls with Disadvantage, and the goblin's scimitar on him with Advantage (Unseen Attackers both ways, goblins have Darkvision). Then the test scene `dark_cellar_torch`, the same cellar with a Torch in Bren's pack: he lights it (`use/torch`, its `item_used` now reads "lights a Torch", not "drinks") and his next attack rolls without Disadvantage.
- The seat wire's hash changes; the goldens are stamped by `xtask gen` and the Swift types regenerate.

## 1.0.0-dev.85, story XP from a scene's written ending (2026-12-14)
- Additive (API-79, own-hero design §6.3 and §7 E1, protocol §4.14): `SceneFile.endings[]` (`SceneEnding { id, xp, remember? }`); new DM command `end_scene{ending}` with result `end_scene{ending, state}`; new DM-only event `scene_ended{ending}`; `xp_awarded.reason?` with `XpReason::Story`; new `ErrorCode::UnknownEnding` and `RejectReason::EndingTaken`. Each party character in the scene gets the ending's XP in full; each ending once per session and never once its deed is remembered.
- New fixture `scene_endings.jsonl` on the test scene `story_quay`: a player viewer refused, an unknown ending, `off_the_island` (600 XP each, `can_level_up`), the same ending refused as taken, Bren's own view of his XP only, and `carried_out`. `errors.jsonl`'s list of commands gains `end_scene`.
- The seat wire's hash changes, since it carries the engine views; the goldens are stamped by `xtask gen`.

## Seat contract 1, the hero's things on the sheet and the search line (2026-12-14; engine contract unchanged)
- Additive (CON-58, nat20-app `docs/inventory-design.md` §4.2 and §4.3): `SeatSheet` gains `things?: SeatThing[]` (`id`, `name`, `quantity`, `group` `on_you`|`in_pack`, `kind` `potion`|`weapon`|`armour`|`shield`|`light`|`other`, `line?` what it is for in our own words in «ты», `from?` whom a looted thing was taken from) and `purse?`, the purse in words. `Situation` gains `search?: SeatSearch { line, says }`, sent out of a fight while a fallen hostile lies in the place and the human has neither searched it nor said the search words since the last fight began. A loot into the human's pack now reads «В мешке новое: …» / "New in your pack: …". The seat wire's hash changes; the goldens are stamped by `xtask gen` and the Swift types regenerate.

## Engine contract unchanged, monster DCs, drains and Multiattack parts (2026-12-14)
- No wire type changes (Codex review of the SRD bestiary, findings 8, 9, 34 to 36): `dc_source` now says `stat_block` for every monster's own DC, as protocol §5 already defined it, also where core builds the DC from an ability modifier as it builds a spell save DC (the Hell Hound's Fire Breath, a turn-start aura), and for an Escape from a grapple, whose DC a stat block states (it said `rule`). `recharge.jsonl` line 4 is re-recorded: the breath's save cites `stat_block`, not `spell_save_dc`.
- New log entries from core #157's events, in existing kinds: a Shadow's Strength drain logs its 1d4 as a public `damage` roll labelled `strength drained` (the drained creature as `target`; the score itself stays on the sheet), a decreased Hit Point maximum logs the Death Dog's 1d10 the same way (`hit point maximum decreased`) and then the owner's `hit_points` with the new `hp` and `hp_max`; a drain that kills logs `hit_points` at 0 before the fall. Healing a creature that can't regain Hit Points logs the roll and no `healed`.
- The core pin moves to core #157's head (c8c56b4).
- Recorded late from table #769 (Copilot): since core #156 each infernal-wound tick logs its 1d10 as a public `damage` roll labelled `hit points lost`, with an `rN` id, before the owner's `hit_points`; Burning's turn-start 1d4 now cites its own `damage` roll. Covered by the adapter tests `an_infernal_wound_and_a_fire_are_tended_and_the_loss_is_logged` and `a_burning_tick_logs_its_roll_and_the_damage_cites_it` (id, order, and the roll in Bren's view as public); no seeded fixture places a Bearded Devil yet.

## Engine contract unchanged, the recharge fixture (2026-12-14)
- New fixture `recharge.jsonl` on the test scene `hound_yard` (CON-71): a Hell Hound spends its Fire Breath (Recharge 5-6, a 15-foot Cone aimed at Bren), and at the start of its next turn the engine's `recharge` roll is in the DM's `events` and absent from Bren's `end_turn` and `events` over the same span; the breath, not back on that roll, is no longer among the hound's options. The adapter test on `blink_glade` stays.

## 1.0.0-dev.84, who laid a condition, and the recharge roll (2026-12-14)
- Additive (CON-71, design `docs/design/srd-bestiary-design.md` §7, protocol §5 and §6): `condition_added.by?: Handle`, the creature that laid a `grappled`, `frightened` or `charmed` condition (the grapple's holder, the source of the fear, the charmer), public as the event is; new `ConditionSource { condition, by }` and `condition_sources` on `CreatureFull`, `CreatureObserved` and `Sheet`, left out when empty, shown wherever that creature's conditions are, for the conditions shown there. New `RollKind::Recharge`: a monster's d6 for a spent Recharge X–Y action at its turn's start (core #138), with an `rN` id, `against` the DC X (`dc_source: "stat_block"`), DM only, as the world `table` roll is; the visibility scan counts one in any player view as a leak, and `by` alone no longer is (a deed's `by` sits beside its `deed`).
- New fixture `grapple.jsonl` on the test scene `crab_shore`: a Giant Crab's Claw grapples Bren (`condition_added` with `by`, `condition_sources` in the DM's and Bren's state and Bren's sheet), the Escape option with its two variants, a failed Acrobatics escape and a passed Athletics one, and `condition_removed`. The recharge roll has no fixture yet: the wire does not offer the Blink Dog's Teleport (its `actor` area has no wire shape), so an adapter test on the test scene `blink_glade` spends it and checks the DM-only roll right after the dog's `turn_start` (CON-71's Status).
- The seat wire's hash changes, since it carries the engine views; the goldens are stamped by `xtask gen`.

## 1.0.0-dev.83, a scene writes deeds when it loads (2026-12-13)
- Additive (decision 0138, protocol §5 Deeds): `SceneFile.on_load`, deed ids the world remembers right after the scene's `scene_loaded`, by the party carried in with `load_scene{party}`; each once, snake_case, never `scouted`, none twice (`bad_scene`). New fixture `scene_on_load.jsonl` on the test scene `deeds_home`: the first load logs `deed_remembered`, the second nothing.
- The Silent Mill: `s6_wrap_up` writes `wenna_saved`; `s5_mill_cellar`'s `cellar_fight` no longer does.

## Seat contract 1, a saved party at a live game (2026-12-12; engine contract unchanged)
- Additive, admin only (CON-55, protocol §10): `TableSource::Adventure` gains `party?: TableParty { roster, start? }` with `PartyStart` (`continue`, `new`, `again`): the game plays and saves the party of `rosters/<roster>.json` (API-45, API-51), as TS `--roster`, `--new-party` and `--replay-journey` did. `nat20 new` and `nat20-dev play` take `--roster <name> [--new-party | --replay-journey]`. A bad roster name, an unreadable or other-format party, one the engine refuses to start, one another game is playing in any table process of the checkout, or `again` with no journey is 422 `bad_adventure`, before the table opens. The seat and relay wires, their hashes and the Swift types are unchanged.
- `contract/seat/adventure.jsonl` gains a bad roster name and an `again` with nothing saved, both refused.

## Engine contract unchanged, the core pin on fresh upstream (2026-12-11)
- No wire type changes (CON-57): the core pin moves to core #97, our fork's `master` with upstream 9627e3a merged in. Values change: the Fighter's armor id is `nat20_core::item.chain_mail` ("Chain mail"), a creature already in reach moves 0 ft, monsters spawn with their stat block's actions (the Goblin Boss's Redirect Attack). Fixtures re-recorded: the sheets and rosters naming the armor, and `scene_deeds` and `site` for the 0 ft step. New fixture `redirect_attack.jsonl` (scene `redirect_yard`): the boss's Redirect Attack logs a `moved` for it and for the ally it swaps places with.

## Seat contract 1, live games from the terminal (2026-12-11; engine contract unchanged)
- Additive, admin only (CON-54 PR 5, design `docs/design/rust-table-design.md` §7.4, protocol §10): `TableSource::Adventure { adventure, seat? }` (a live game plays in English) opens a live game of `scenarios/<adventure>`, a living-world pack's campaign included; new `TableSeat` (`phone`, `ai`), `TableKind::Adventure` and `AdminErrorCode::BadAdventure` (422). `nat20 new <adventure> [--seat phone|ai]` sends it. The seat and relay wires, their hashes and the Swift types are unchanged.
- New fixture `contract/seat/adventure.jsonl`: an unknown adventure, a name that is no adventure's and an all-AI table on a server with no sign-in refused; the Mill opened for a phone (its link with `&relay=`), shown and stopped.

## Seat contract 1, the art route (2026-12-11; engine contract unchanged)
- Docs only (CON-49): the Rust table serves a seat's pictures at `GET /table/{id}/art/<path>` (protocol.md §10); `SeatPicture.art` names both routes. No type, value or hash changes.

## Seat contract 1, Swift generated (2026-12-10; engine contract unchanged)
- `xtask gen` also writes `generated/Wire.generated.swift` (CON-48): the app's types for the seat wire (`HostMessage`, `PageMessage` and every type they reach, engine views included; the relay's messages stay the app's own, since a call's body must pass byte for byte) all inside `public enum Wire` (so no generated name meets the app's or a framework's), with `Wire.version`, `Wire.hash`, `Wire.relayVersion`, `Wire.relayHash`. Tagged and unit enums carry `unknown(String)` for a tag or value the build does not know (Rule 2); payload structs are named `<Tag>Body`. Hashes and values unchanged.

## Seat contract 1, hashes from the contract crate (2026-12-10; engine contract unchanged)
- The seat and relay wires' hashes are made from `nat20-seat-contract` (CON-48): `cargo run -p xtask -- gen`, inside `npm run gen`, writes `generated/nat20-seat.wires.json` with each wire's version and the sha256 of its version and its schema (both directions), the `description` and `title` keywords taken out (never a field so named) and keys sorted, so a changed doc comment leaves it; Rust type names and declaration order are in it. It replaces the TS table's hashes of its own type declarations and `generated/nat20-seat.schema.sha256`. New hashes: seat `6f80a34a…`, relay `c06021f2…`; versions stay 1. The Rust server, the TS table and `game/test/goldens/wire.json` say the same pair; an app built against the old pair is refused until it pulls the goldens again.
- `npm run gen` also writes `packages/engine-client/src/generated/seat.ts`; `game/test/seat-types.ts` fails `tsc` when the TS table's `TableEvent`, `HumanPrompt` or `PlayerIntent` holds a key, a variant or a value the contract crate lacks, or the crate declares a kind the table never sends.
- The `export-seat-schema` binary is gone; `xtask gen` writes the schema bundle.

## Seat contract 1, typed bodies (2026-12-10; engine contract unchanged)
- `nat20-seat-contract` types what a seat `event` and an `ask` carry (CON-48): `TableEvent` (`narration`, `speech`, `intent`, `engine`, `options`, `reaction`, `question`, `info`, `situation`, `status`, `end`, `said`) and `HumanPrompt` (`combat_turn`, `reaction`, `explore`, `answer`, `pick`, `surrender`, `card`, `level_up`, `road`), each with an `unknown` catch-all a reader skips and nothing sends (Rule 2), with the data inside them (`Choice`, `ChoiceAct`, `SeatCard`, `SeatSheet`, `SeatRoad`, `SeatPositions`, `SeatPlace`, `SeatMap`, `Situation`, `Person`, …). The crate now depends on `nat20-api-contract` for the engine views inside an event. The values are the TS table's as they are (`game/src/table/types.ts`, `seat-data.ts`, `situation.ts`, `choices.ts`, `game/src/ui/people.ts`), checked by `tests/tapes.rs`: every event and message of the 7 golden tapes and the seat fixtures parses and gives back the same value. `WIRE_VERSION` and both hashes stay the TS table's until the generated types replace its own (CON-48 PR 2).
- A replayed tape skips an event the table cannot type (an older run's, or an unknown kind) instead of refusing the tape.
- Fixtures `contract/seat/replay.jsonl` and `replay-tape.jsonl`: the ask's prompt is `explore` (the invented `free` was never a prompt) and the echoed `said` carries its `intent`.

## Seat contract 1 (2026-12-07; engine contract unchanged at 1.0.0-dev.82)
- New crate `nat20-seat-contract` (CON-49, design `docs/design/rust-table-design.md` §5.1, §5.4; protocol §10): the seat wire (`HostMessage`, `PageMessage`, `PlayerIntent`), the relay wire (`DeviceMessage`, `TableMessage`) and the table server's `/admin` messages (`NewTable`, `TableOpened`, `TableList`, `TableStopped`, `AdminError`, `ServerFile`). The seat and relay messages are the TS zod schemas' (`game/src/seat-wire/messages.ts`, `game/src/relay-wire/messages.ts`) as they are; a seat event's and a prompt's body stay untyped JSON until CON-48. `WIRE_VERSION` and `RELAY_VERSION` stay 1 and both hashes stay the TS table's, now also written to `game/test/goldens/wire.json` (`relay`).
- `npm run gen` writes `generated/nat20-seat.schema.json` and `generated/nat20-seat.schema.sha256`; nothing sends that hash yet.
- New fixture `contract/seat/replay.jsonl` with its tape `replay-tape.jsonl`: admin refusals, a replayed table opened, the seat refused for a wrong token and for an `Origin`, `hello`, a resume, two refused intents, the answer that moves the tape on, the table ended and stopped.
- `TableSource::Replay` takes an optional `language` that the replay's `hello` names in place of the tape's own (the fixture opens its table in `ru`); `nat20 new --replay --lang` sends it.

## 1.0.0-dev.82 (2026-12-04)
- Additive (API-65, protocol §4.4 and §4.10, design `docs/design/text-scenes-design.md` §4, decision 0115): the DM names a fight's terms and a placed creature's person, so a scene that is text needs no authored encounter. `start_fight` gains four optional fields that hold what a scene file's encounter holds: `surprised` (`party` or `hostile`: that side rolls Initiative with Disadvantage), `surrender` (a `SurrenderCondition`), `end_reasons` and `on_end` (`EndRule`s). `place_creature` gains `npc`: the creature writes `killed_<npc>` when it dies, as a scene creature with `npc` does. New reject reason `person_dead`: `place_creature` with the `npc` of a person the world remembers dead places nothing.
- Additive: `EndWhen::Surrender.yielded` may be left out. A scene file must still name at least one creature (`bad_scene` as before); in a `start_fight` an empty list counts any surrender, and a `surrender` rule may stand in a fight with no surrender condition, where it never holds.
- Meaning: a `start_fight`'s `on_end` is read at a party win only when no hostile creature of the scene is left conscious, so a client can send a scene's rules with every fight in it. A fight with `on_end` takes no `end_reasons`. `start_fight` answers `bad_request` for `surprised: neutral`, for `on_end` together with `end_reasons`, and for terms a scene file's encounter would fail `bad_scene` on; it checks them before any creature turns hostile. A `start_fight` with none of the new fields behaves as before.
- New fixture `fight_terms.jsonl` with the bare test scene `terms_yard` (anchors and a party start, no creature): the refusals; a surprised wolf fought first, whose end writes nothing while the goblins stand; the goblins' fight ended by surrender (`yard_yielded`) after the named one dies (`killed_grak`); the dead person refused; on another seed the same fight fought out (`yard_to_the_end`) and a later fight under the same rules writing nothing; a fight that lists `fled` ended by flight. Other fixtures change by version only.

## 1.0.0-dev.81 (2026-12-04)
- Additive (MAP-40 PR 1, protocol §4.16 and §5, decision 0104): margin notes on the party's map. A world may hold `margin-notes.json` (`id`, `hand`, `sheet`, `drawing`, `show` or `when`, `over`, `check`, `en`, `ru`); `start_campaign` and a `new_session` with a `site` refuse one that breaks 0104's rules. New `NoteHand` (`stranger`, `company`), `MapSheet` (`area`, `region`), `MarginNoteDm` and `MarginNote`. The DM's `State` gains `notes`, every note with its trigger, `check`, `shows` and `struck`; a player's `State` gains `notes`, the notes that show with `id`, `hand`, `sheet`, `drawing`, `lines` and `struck` only. Worked out from discoveries and deeds, for a campaign and a site session alike; left out when empty, so every earlier fixture replays unchanged.
- New test world `test_notes` (the test vale's map and five notes) and fixture `margin_notes.jsonl`: a site session at the old tower shows the stranger's notes, a scene check writes `tracks_lost`, and its company line strikes the tower's note; the player's view drops every trigger and the lines that do not show.
- A site session now counts its own place as discovered in the world's memory, so `save_roster` carries it (`site.jsonl` lines 30 and 81) and the place's notes still show when the roster reopens at another site of the same map; `margin_notes.jsonl` saves at the old tower and reopens at the crossing inn. A stack may hold one drawing per hand.
- Shipped data: `worlds/wend/margin-notes.json`, the Dead Man's notes and drawings and the company's lines as Zoya wrote them and Vera read them (project files `worlds/wend/mapgen/notes/`), less `fire_ring`, cut until a Highsteads scene shows the ring (0104, content owed).

## 1.0.0-dev.80 (2026-11-21)
- Additive (API-63, protocol §4.16 and §5, Glass Table design §4.3): a people's record. `npcs.json` may record `peoples` (`id`, `name`, `name_ru`, `line`, `line_ru`), and a person may name the `people` they belong to; `start_campaign` refuses an unknown people, a people id that repeats or is not snake_case, and a name or line that is not one line. New `PeopleView{id, name, line}`: `WorldDm.peoples` lists every one and `NpcDm.people` says whose each person is; `WorldPlayer.peoples` lists the peoples of the persons in that character's `world.npcs` and `world.heard`, in the file's order, so a people is known only through one of its own.
- The test world records the carters and gives them Old Tobin. Fixtures that show the DM's `world.npcs`, or a player who has seen Tobin, change for the new fields only: `allies`, `draw_three`, `escort`, `mention`, `merchant_death`, `own_move`, `pass_time`, `place_npcs`, `rest_night`, `road_cards`, `roster`, `scene_deeds`, `scout`, `site` and `travel`. In `allies.jsonl` and `mention.jsonl` a player who has seen Tobin has `peoples`, and one who has not has none.
- Shipped data: *Wend* records the Corrins as `roadfolk` (the people `customs.json` names for `road_is_free`) with Zoya's line as Stas approved it (2026-11-21), and gives them Bel Corrin and Tam.

## 1.0.0-dev.79 (2026-11-17)
- Additive (ENG-49, protocol §4.13 and §4.17, design `docs/design/allies-in-fights-system-design.md` §5, decision 0086): `escort_settled` gains `purse` (`ArrivalPurse`: `owner`, `carried` or `shared`), whose purse paid; a log written before reads as `owner`.
- Meaning (rules M1 to M4): a fight that ends with the caravan's NPC owner dead puts `world.escort.death_card` on the table before any travel, rest or pay; with the owner dead a caravan card is decided as a Blade card and shows `target: blades`; the deck effect `share_purse` shares the purse out among the living Blades as `loot`, after which the destination pays nothing. `start_campaign` refuses a `death_card` that is not a `once` card reading `<owner>_dead` in its `if`, and a deck whose wagon fight can kill the owner with no card or choice reading `<owner>_dead` in its `if` (rule A9 for the owner).
- The test world's escort names `tobin_falls`, a night card at the Crossing Inn: bring Old Tobin's purse to the tower, or share it out. New fixture `merchant_death.jsonl`: seed 17's wagon fight kills Tobin; travel and the night wait for the card; carried in, the tower pays from the purse; shared out, one living Blade takes it all and the tower pays nothing. `allies.jsonl` shows the card after its fight; `escort.jsonl`, `draw_three.jsonl` and `scout.jsonl` show `purse: owner`.

## 1.0.0-dev.78 (2026-11-17)
- Meaning (ENG-48, protocol §3, §4.11 and §4.13, design `docs/design/allies-in-fights-system-design.md` §4): a card's fight with `wagon` takes whoever rides with the wagon as allies on the party's side (the team but each wagon's last animal, the company that rides now, the NPC owner unless `owner: false`), each playing `hold`; its monsters arrive at `from`. An ally never counts as a conscious party creature, so a fight is lost when the last Blade is down, and takes no XP. An ally's death or wound writes `<owner>_lost_a_horse`, `<id>_dead`, `<owner>_dead` or `<id>_hurt`, by the Blades; a dead team animal leaves `team`. A card may read `rides:<entry id>`. `start_campaign` reads `company.json` and refuses one with an entry whose death or wound no card reads in its `if` (rule A9).
- No shape changes, so `check-breaking` lists nothing: the deck's `wagon`, `from`, `owner` and `company.json` are world-crate formats.
- The test world gains a stray dog in `company.json` (it rides on `kept_the_fire`), a night choice `stand_with_the_dog` (a wagon fight led by the grey wolf) and two road choices reading `dog_hurt` and `dog_dead`; `tree_fire` is no longer offered once the fire was kept. New fixture `allies.jsonl`: an ally kills the grey wolf, the owner and a horse die, the dog comes out hurt; then the last Blade falls with every ally standing. `roster.jsonl` and `own_move.jsonl` re-record a saved card that now lists its offered choices.

## 1.0.0-dev.77 (2026-11-17)
- Additive (API-59, protocol §4.16 and §5, design `docs/design/allies-in-fights-system-design.md` §2, rules N4 to N7): who has seen whom. `DeedDm` gains `saw`; `NpcDm` gains `seen` (`NpcSeen{by, place}`) and `heard_by`; `NpcKnown` gains `last_seen` and `remembers` (lines by rule N6); `WorldPlayer` gains `heard` (`NpcHeard{id, name, names, heard}`). A player's `world.npcs` now holds the people that character has seen, not every person the party met: the same set in every shipped run, since an arrival is seen by the whole party.
- Breaking within dev (no shipped world file uses it): `NpcRemembers` is `{deed, you, company}`, not `{deed, line}`, and the world file's `remembers` entries are `{deed, you, company, you_ru, company_ru}`.
- The test world's Old Tobin remembers `chose_join` in both forms. Fixtures change by version and by the new fields where they show `world.npcs` or a saved roster.

## 1.0.0-dev.76 (2026-11-17)
- Additive (API-58, protocol §4.16 and §5, design `docs/design/allies-in-fights-system-design.md` §6): the roster of people. New DM-only command `mention{npcs}` (result `State`) and event `npc_named{npcs, placed}`: a named person with the party who is not yet in the scene stands in it from then on (rule N4); a fight places nobody. `NpcDm` gains `names`, `look`, `heard`, `remembers` (`NpcRemembers{deed, line}`) and `anchor`; `NpcKnown` gains `names` and `look`. `CardDm` and `OfferedCard` gain `cast` and `tells` (DM only). World files: an `npcs.json` entry takes `names`, `look`/`look_ru`, `heard`/`heard_ru`, `remembers`, and `place`/`anchor` become optional together; a deck card takes `cast` and `tells`, checked against the roster at `start_campaign`. Meaning: a card whose `cast` holds someone dead is never offered or drawn (rule A8).
- Narrowing for a client (the one line `check-breaking` lists): `NpcDm.place` and `NpcKnown.place` are optional, absent for someone who lives on no map place. Every shipped place NPC still has one.
- The test world's roster gains Old Tobin (the caravan's owner, no place) and Wren's `names`, `look` and `heard`. New fixture `mention.jsonl`: refusals, a person not with the party, the owner placed, a second mention, the player's view, a fight that a mention places nobody in. Fixtures that show the DM's `world.npcs` or a saved roster change for the new entries.

## 1.0.0-dev.75 (2026-11-15)
- Additive (ENG-44, decision 0075, protocol §4.15, design `docs/design/m13-system-design.md` §5): `new_session.site {map, place}` opens a world memory for a pack with no campaign. Its scene deeds are written there with day and contract, `save_roster` writes `world: {map, state: {memory}}` with no contract part (the memory's `left_at` is the site's place) and no `contract_start`, and `start_campaign` on the same map takes the memory up like a finished contract's, the trip starting from `left_at`. A roster with a contract under way on that map is `bad_roster`; an unknown map or place is `bad_request`, and so is `start_campaign` in a site session. A roster world may now have no contract part (the doc comments of `Roster.world` and `RosterWorld.state` say so). Roster format stays 2, and every roster saved before still reads. New fixture `site.jsonl`, on the test world, which gains two Crossing Inn arrival cards that read the test yard's deeds (design §4.2 rule 7). Other fixtures change by version only.

## 1.0.0-dev.74 (2026-11-15)
- Additive (API-57, protocol §4.13, design `docs/design/m13-system-design.md` §4): scene deeds. Scene files gain `Consequence::Remember{deed}` (under a check, never a hazard: the roller is `by`), `Encounter.on_end: [EndRule{when: surrender{yielded} | won, remember}]` (evaluated at the fight's `combat_over` with the party the winner; the first rule that holds writes; nothing when the party loses or a deed of that `on_end` is already remembered; `by` is the party-side participants) and `SceneCreature.npc`, which writes `killed_<npc>` when it dies. `load_scene` answers `bad_scene` for a deed id that is not snake_case or is `scouted`, `remember` on a hazard, an `on_end` naming a deed twice, a `surrender` rule on a fight with no surrender condition or counting a creature that cannot surrender, and an `npc` that is not snake_case or sits on a party creature. Meaning: `start_fight` is `bad_request` for a non-party participant of an authored encounter with an `on_end` not yet started in the scene, so that fight's end is remembered. No command, event, view or reason changes. New fixture `scene_deeds.jsonl` with the test scene `deeds_yard`; the `bad_scene` cases are unit tests in the server's `scene.rs`, since every scene the engine ships must load. Other fixtures change by version only.

## 1.0.0-dev.73 (2026-11-14)
- Meaning (API-62, decision 0081, protocol §4.13): `own_move` after a fall is accepted: the card takes another own move from a seat with a say and no word, and it replaces the spent one in both views. The engine counts no falls.
- Meaning (API-62): `own_move_taken` now means a move is among the card's choices (before: the card has or had one).
- Meaning (API-62): `bad_own_move` also covers a way that fell: a skill toward a success choice that was already rolled on this card, or that fell twice with no roll; its message names the skill and the choice.
- No shape changes, so `check-breaking` lists nothing. A roster saved after a fall on dev.72 loads with no ways kept, so that one way could be rolled once more (dev only). Fixture: `own_move.jsonl` re-records two cases (a second `own_move` after a fall; the roster saved after a fall) and gains the cases of the 0081 amendment §5. Other fixtures change by version only.

## 1.0.0-dev.72 (2026-11-14)
- Meaning (API-61, decision 0079, protocol §4.13): `own_move.failure` is optional: with none, a failed roll, a downed proposer or an engine error at the roll runs no choice and the card stays on the table unless the words left settle it (the words given for `own_move` are taken back, `own_move` is no longer offered, a second is refused `own_move_taken`); `own_move_ran.choice` is null then; for such a move `card_resolved` on `own_move` follows the roll and is logged only on a success. `CardDm.own_move.failure` and `own_move_set.failure` are left out when none; after a fall `own_move` stays in both views and leaves the card's choices. Three fields widen (`own_move.failure`, `OwnMoveDm.failure`, `own_move_set.failure` to optional; `own_move_ran.choice` to nullable); `check-breaking` lists none of them against main. A move that names a failure is unchanged, byte for byte. Fixture: `own_move.jsonl` gains the no-failure cases of design §1.2. Other fixtures change by version only.

## 1.0.0-dev.71 (2026-11-13)
- Meaning (API-60, protocol §4 "Who can fight", Stas 2026-11-13): `start_fight` takes a neutral participant and turns it hostile; before, a neutral was refused with `bad_request` ("X is neutral and takes no side in a fight."). It counts as hostile for the one-on-each-side rule. Additive: new event `turned_hostile{handles}` (public), logged before `combat_started`. A creature that had surrendered and turns hostile is no longer one `loot` may take from. Fixture: `start_fight.jsonl` places a neutral and fights it. Other fixtures change by version only.

## 1.0.0-dev.70 (2026-11-12)
- Meaning (ENG-21, core #81, protocol §4.1): a `move` to a point or an anchor where a creature stands now ends on the last free spot along its route, in combat and in explore mode, with `reached: false` and no anchor on its `moved`; before, the mover ended inside that creature's space (SRD 5.2.1, Moving Around Other Creatures). With no free spot on the way, nothing moves and the move is `rejected` with `no_path`.
- Additive: `MoveResult.taken` (left out when false) says the route got to where it was sent and stopped short because a creature stands there, so a client can tell it from a `partial` move the movement cut short first (no `taken`; refused `insufficient_resource` when it can't get anywhere); the table's stopped-short line names the reason.
- The core pin moves to core #81's head (1b3c9fb, fork `demo` aa636b0 plus ENG-21) until it merges: core's own Move now also ends on the last free spot when the movement left cuts it short. `m5_fights.jsonl` mf-62: Torva's move to (9.1, 38.7), where a creature stands, ends at (9.5, 38.0) after 24.2 feet with `reached: false` and `taken: true`, as do two other moves to a taken point. Other fixtures change by version only.

## 1.0.0-dev.69 (2026-11-11)
- Additive (API-56, protocol §4.13 and §5, decision 0068): the own move. New DM-only command `own_move{actor, text, ability, skill, dc, success, failure}` (result `State`) puts a seat's own words on the card on the table as the choice `own_move`, voted on like any choice. New reasons `own_move_taken` and `bad_own_move`. New events `card_own_move{actor, words, skill}` (public), `own_move_set{card, actor, ability, skill, dc, success, failure}` and `own_move_ran{card, choice, roll?}` (DM only). `world.card.own_move` is `OwnMoveDm{actor, ability, skill, dc, success, failure}` for the DM and `OwnMovePlayer{actor, ability, skill}` for a player, left out when there is none, and both views' `world.card.choices` list `own_move` last once proposed. A card decided on it rolls the proposer's check through core, or brings the failure with no roll when the proposer is down, and writes the deed `own_move_<card>`.
- New fixture `own_move.jsonl`: the server's refusals (`not_visible`, `no_card`, `bad_request` for an off-ladder DC, empty or too long words and words that name a DC, `not_implemented`, `unknown_choice`, `bad_own_move`, `no_say`, `own_move_taken`, `already_spoke`, `wrong_mode`), an own move that succeeds on a caravan card, and one whose proposer dies in a fight before the vote, so the failure comes without a roll. A player owner's own move, `waiting_for_advice`, a failure that breaks a custom and an unattended card are covered by the world crate's unit tests. `errors.jsonl`'s unknown-command message lists `own_move`. Other fixtures change by version only.
- The same fixture's last session: a roster saved with an own move on the card is read again on `start_campaign`, and one whose ability and skill are not a check is refused with `bad_roster` (the projection never meets an unchecked move).

## 1.0.0-dev.68 (2026-11-11)
- Meaning (ENG-42, protocol §4.13): `pick_card{fallback: true}` must name the first card in `world.offered`, the one the game loop's fallback takes; any other is refused with `card_not_offered`, so a session log's `came: engine_pick` is always the first card rolled. No wire type changes. Fixture: a new line in `draw_three.jsonl` before the fallback pick.
- Meaning (ENG-41, protocol §4.15): a contract taken up from a roster saved out on a road starts its trip from whichever end of that road is nearer the new start, and `trip_to_start.from` names that end; before, it always counted on to the end the caravan was heading for. No wire type changes; no fixture saves a party on a road, so none changes (`crates/nat20-world` tests show it).

## 1.0.0-dev.67 (2026-11-07)
- Meaning (ENG-35, protocol §4.13): a `travel` leg that ends at a place now meets its road card first and then the place's arrival card, drawn once the road card is decided and any fight it started is over. Before, an arrival card on the table kept the road card off the leg, and the leg that settled the contract drew no road card. The pay at the destination waits for both. No wire type changes. Fixtures: in `draw_three.jsonl` and `scout.jsonl` the leg that reaches the old tower now offers its road cards before the pay, so the travel back that drew them before is refused with `card_pending`, or dropped, and the pay comes with the card's `card_resolved`; the passed-over cards are no longer offered again on the way back, because after the pay a leg draws no card. `crates/nat20-api-server/tests/api.rs` shows the order with an attended road card before the pay, and with two unattended cards settled at once, road first.

## 1.0.0-dev.66 (2026-11-06)
- Additive (AGT-91, protocol §4.13): the card's record, DM only. A new event `card_shown{card, zone, when, reads?, forewarned?}` (`CardWhen`: `road`, `night`, `arrival`) before every `card_drawn`, so a run's session log names every card that went on the table, when it came, the remembered deeds it reads (`DeedDm` list) and the forewarned choice the scout opened. `OfferedCard.reads` carries the same deeds for each offered card. Neither is in any player view.
- The test world's night card `yard_wolves` gains a third choice under `if: cleared_the_tree`, so `escort.jsonl`'s night card reads the deed the road card wrote, and a new DM `events` line there shows `card_shown` with `reads`. `scout.jsonl` shows `forewarned`; `draw_three.jsonl` and `road_cards.jsonl` show `card_shown` in their DM events; the other world fixtures change only by the log numbers the new event moves.

## 1.0.0-dev.65 (2026-11-06)
- Additive (API-55, ENG-39, protocol §4.13): customs on card choices, DM only. `CardDm.choices` and `OfferedCard.choices` are now `CardChoiceDm{id, text, keeps?, breaks?}`, the ids of the world's customs a choice keeps or breaks; the wire shape only gains two optional fields. A player's `CardPlayer.choices` and `card_drawn.choices` stay `CardChoiceView{id, text}`.
- The test world gains `customs.json` with one custom, and its `broken_cart` choices keep and break it, so `draw_three.jsonl` and `scout.jsonl` show the tags in the DM's offered cards and the player views do not. Other fixtures change by version only.

## 1.0.0-dev.64 (2026-11-06)
- Breaking for saved rosters (API-51, protocol §4.15, decision 0063): roster format 2. `ROSTER_FORMAT` is 2 and `RosterWorld.state` is `{memory, contract}`, still opaque. A format 1 roster is refused with `bad_roster` and one plain line (start a new party); there is no converter. Migration: a party saved before this build starts over with `--new-party`.
- Additive: `Roster.contract_start` (`RosterStart{characters, world?}`), the party and world the contract started from, so a client can play the contract again from its start; and a public event `trip_to_start{from, days}` when a new contract takes up the world the last one left (ENG-37's one-line trip, now on the wire).
- Fixtures: `roster.jsonl` gains a format 1 roster refused and a replay from `contract_start`; `escort.jsonl` shows `trip_to_start` on the second contract; every saved roster moves to format 2 with `contract_start`. Other fixtures change by version only.

## 1.0.0-dev.63 (2026-11-06)
- Additive (API-54, protocol §4.13, decision 0063 Q4): scouting at the draw. New command `scout{actor}` (result `State`) makes a Hired Blade the scout who walks ahead; new public events `scout_ahead{actor}` and `scout_looked{actor, roll, saw}`; `world.scout` in `WorldDm` and `WorldPlayer`; a card's DM-only `scout` skill in `CardDm`, `OfferedCard` and the deck file. When a leg's card names a `scout` skill, the scout's Wisdom check against the road terrain's Search DC (SRD 5.2.1) comes before `card_drawn`, and a success offers the card's `if: "scouted"` choice for that draw. `no_say` and `card_pending` also cover `scout`.
- New fixture `scout.jsonl`: the scout's refusals, one scout roll that fails and one that succeeds with its forewarned choice, on the test world's hill road. The test world's `shepherd_boy` and `broken_cart` cards gain a `scout` skill and a forewarned choice, so `draw_three.jsonl`'s offered cards show it. `errors.jsonl`'s unknown-command message lists `scout`; the saved world state in `roster.jsonl` and `place_npcs.jsonl` keeps the road whose leg drew the card on the table (opaque, as before). Other fixtures change by version only.

## 1.0.0-dev.62 (2026-11-06)
- Additive (API-53, protocol §4.13, decision 0063, deck doc change 13): draw three, the DM picks. A draw rolls one d100 for each card it takes, up to three, without putting a card back; a pile of one goes on the table as before, a bigger one offers its cards. New DM-only command `pick_card{card, reason, fallback?}` (result `State`), new reason `card_not_offered`, new DM-only events `cards_offered{cards, rolls}` and `card_picked{card, came, reason?}` (`CardCame`: `dm_pick`, `engine_pick`, `soon`), `WorldDm.offered` (`OfferedCard`), and a card's DM-only `note` in `CardDm`, `OfferedCard` and the deck file. `travel`, `rest_night`, `pass_time` and `choose_card` wait while cards are offered.
- New fixture `draw_three.jsonl`: three cards offered on the tower trail (three rolls), the waits and refusals, the DM's pick with its reason, the two passed over offered again on the way back, and the engine's pick on a fallback. The test world's tower trail gains four cards under `unless: cleared_the_tree`, so no other fixture meets them; other fixtures change by version only.

## 1.0.0-dev.61 (2026-11-06)
- Additive (API-52, protocol §4.13, decision 0063): deeds on the wire, DM only. A new event `deed_remembered{deed, by, day, contract}` when the world remembers a deed (a road card's `remember`, or a card fight's named NPC killed), and `WorldDm.deeds` (`DeedDm`: `deed`, `by`, `day`, `contract`), every deed the world remembers. Neither is in any player view (visibility table). §4.13 also writes down what ENG-33 and ENG-36 already do: `if`/`unless`, the offered choices, the death deed.
- The test world's tree card remembers `cleared_the_tree` when the Blades drag it aside. `escort.jsonl` gains a DM `events` line that shows `deed_remembered` (by bren and maren), and its DM `get_state` and saved roster carry the deed; `place_npcs.jsonl` and `travel.jsonl` carry it in their DM world views. Other fixtures change by version only.

## 1.0.0-dev.60 (2026-11-06)
- Meaning only, no field changes (ENG-38, protocol §4.15, decision 0063 Q7): a scenario pack's own `deck/*.json` joins its world's road deck while the pack's contract runs, and a roster whose escort contract is under way is refused with `bad_roster` by `start_campaign` from another pack on the same map (one plain line: finish that journey first). Packs are told apart by `campaign.json`'s `id`; a roster saved before this names no pack and is taken up as before.
- No fixture changes: the fixtures play one pack. `tests/api.rs` `a_pack_brings_its_own_cards_and_keeps_its_contract` shows both sides on two copies of the test pack. Fixtures change by version only.

## 1.0.0-dev.59 (2026-11-06)
- Meaning only, no field changes (ENG-37, protocol §4.15, decision 0063): `start_campaign` on a roster whose escort contract is done keeps the world's memory instead of starting the world again. The clock goes on from the saved day (the campaign's start hour on the next day, plus the trip to its start place at 24 miles a day), and the discovered places, the road deck, the deeds and the place NPCs carry over; the caravan, its place and the escort come from `campaign.json`, and the advance is paid as before. The roster's shape is unchanged (`RosterWorld.state` stays opaque; roster format 2 is API-51).
- Meaning only (ENG-35, protocol §4.13, in the same Milestone 11 stack): road cards with `when: arrival` are drawn when a leg ends at their place, after its scene loads and before the pay; at the escort's destination `escort_settled` comes only once that card is decided and any fight it started is over. `tests/api.rs` `the_destination_s_arrival_card_is_decided_before_the_pay` shows it; the test world has no arrival card, so no fixture moves.
- `escort.jsonl`: the second contract, started from the saved roster at the Old Tower on day 2, now starts on day 5 at 8:00 in Vale Town (the day after, plus two days on the road) with the first contract's discard kept. Other fixtures, and the game's recorded session logs, change by version only.

## 1.0.0-dev.58 (2026-11-06)
- Additive (API-50, protocol §4.18, decision 0061): `pass_time{span}`, the DM's command to let time pass out of combat in a place, so a stop in a village takes time (decision 0060 F2). `span` is a new `TimeSpan` (`short_while`, `hour`, `watch`); the result carries `minutes` and the state. A new public event `time_passed{minutes, clock}`, and a new reject reason `night_falls` for a span that would reach midnight. The clock, core's time and the day's travel move as a card's `time_lost` moves them.
- New fixture `pass_time.jsonl`. `errors.jsonl`'s unknown-command message lists `pass_time`. Other fixtures change by version only.

## 1.0.0-dev.57 (2026-11-05)
- Meaning only, no field changes (API-43, protocol §4.13): the `travel` leg that settles the escort contract draws no road card. The draw came after `escort_settled`, so the card sat on the table at the journey's end and was never shown or resolved (Stas's Wend run 11-05, B2).
- No fixture changes: the test world's deck has no card on the tower trail, where the fixtures' contract settles. `tests/api.rs` `the_leg_that_ends_the_contract_draws_no_road_card` adds one to a copy of the deck and shows both sides: the first leg draws, the settling leg does not. Fixtures change by version only.

## 1.0.0-dev.56 (2026-11-05)
- Meaning only, no field changes (API-42, protocol §4.12): `rest_night` takes the Long Rest in the night's last 8 hours, not from the moment the night is called. A camp called in the afternoon or morning after a dawn wake used to find the 16-hour wait unfinished and leave everyone `not_rested`; now the hours before the last 8 pass first, and the party rests. Core's creature clocks also move on by the ten minutes between two scenes, so the 16 hours core counts keep step with the world's clock.
- `rest_night.jsonl` and `road_cards.jsonl`: a night that starts at dawn after a rested night now rests, with the `rest` event before `night`, and the seq and roll ids after it move by one. `place_npcs.jsonl` gains a camp called at 10:00 on day 2, in which both rest.

## 1.0.0-dev.55 (2026-11-04)
- Additive: travel plans on a player's world view (API-49, protocol §4.11). Each road out of the caravan's place, in `roads` or `unexplored`, carries an optional `reach` (`ReachView`: `pace`, `minutes`, `nights`, `arrives`). `WorldPlayer` carries an optional `trip` (`TripView`: `legs` of `TripLegView`, and `complete`) while an escort contract is under way and the NPC owner follows its route; the legs stop before the first undiscovered place. Both are worked out by `nat20-world` with the travel rule, on a copy of the world.
- Fixtures whose player `get_state` stands in a place gain `reach` on its roads, and `trip` under an escort; the rest change by version.

## 1.0.0-dev.54 (2026-11-03)
- Breaking (allowed before v1): `card_drawn`'s card words move from `text` to `card_text`. The event's own `text` and the variant's `text` were one JSON key, because `EventKind` is flattened into `Event`: the engine wrote the card's words over the rendered sentence, and no reader could parse a `card_drawn` line back into an `Event` (the game audit failed on the first one). The event's `text` is now the rendered sentence again ("A road card: … (choice / choice)").
  - Migration: read the card's words from `card_text`, or from the world view's `card`, as the game does.
- Fixtures with a `card_drawn` event change by that field and that sentence; the rest by version.

## 1.0.0-dev.53 (2026-11-03)
- Copilot review fixes on the Milestone 9 stack, meaning only: no field changes.
  - `travel` and `rest_night` while a level-up is open are `rejected`, `level_up_open` (§4.11, §4.12, §4.14), before the world or core changes; `LevelUpOpen`'s doc says so.
  - `save_roster` with a level-up still open saves that character at the level before it, without its picks; a party member not in the scene keeps the entry the roster was loaded with (§4.15). `start_campaign` on a roster whose escort is under way, with another party, is `bad_roster`.
  - `start_campaign` refuses a player owner who is not in the party, an unreadable deck directory, a road card outside a road's zone, and a place or road scene that doesn't read, all `bad_scene`, and leaves no campaign started (§4.11, §4.13).
  - `carries` (a scene file's, a world NPC's or `place_creature`'s) is refused with more than 100 of one item or more coin than a purse can hold; a placed creature's `name` may not hold control characters (§4.10). A world NPC named `world`, or with a name of more than one line, is `bad_scene`; one with no free spot is not placed that visit (§4.16).
  - A refused `load_scene` leaves the place NPCs as they were. A card's payment, gain and Exhaustion take every creature named who is not dead; checks and fights those who are up (§4.13). A wage larger than one ledger entry is paid in parts (§4.17).
  - The command table lists `help`, `give`, `steal`, `loot`, `place_creature` and `start_fight`; the lifecycle names `start_fight`; a placed creature named in the next `load_scene`'s `party` is carried (§4.10).
- Fixtures change only by version, and by the core pin's `engine_rev`.

## 1.0.0-dev.52 (2026-11-03)
- Review fixes on the Milestone 9 stack, meaning only: no field changes.
  - `steal` answers only the thief's own viewer and `dm` (protocol.md §4.9): its result carries the roll id and the outcome, which are theirs only (§5). Any other creature viewer gets `not_visible` and nothing is rolled. An amount of coin no ledger entry can carry is now `bad_request` before the roll, as `give` refuses it, and the target's passive Perception is the DC as core computes it, with no cap at 30.
  - `world` is reserved like `dm`: a scene creature, a carried participant or a `place_creature` handle named `world` is refused (`bad_scene`, `bad_request`), because the ledger posts entries for `world` to its account outside the table (decision 0057).
  - `give`, `steal` and `loot` take "within 5 feet" exactly, with 5 cm of slack as a melee reach has; the slack was half a foot.
  - A `load_scene` whose `party` leaves the open level-up's character behind is `rejected`, `level_up_open` (§4.14), so that prompt can always be answered.
  - Time a road card takes off the day's travel rounds up to the next budget unit, so short delays never cost less than one long one.
- `goods.jsonl` adds a steal sent by another creature's viewer (`not_visible`); `level_up.jsonl` adds a scene load that leaves Maren's open level-up behind (`rejected`); `place_creature.jsonl`'s handle refusals name `world`; `place_npcs.jsonl`'s saved world has spent one more budget unit.

## 1.0.0-dev.51 (2026-11-03)
- A finished contract starts over (API-45, Milestone 9; protocol.md §4.15). A roster whose saved world holds a done escort contract no longer takes up that world: `start_campaign` starts the campaign fresh from `campaign.json`, the characters carry over and the advance is paid again. A roster mid-contract still resumes where it was left, with no second advance. When the resumed caravan stands somewhere other than the scene loaded, `start_campaign` now loads that place's (or the road's) scene with the party and logs its `scene_loaded`. Meaning only: no field changes; `RosterWorld.map`'s doc says so.
- `escort.jsonl` goes on after the arrival: the party is saved, a new session from that roster starts at Vale Town on day 1 with a new contract and its advance. `roster.jsonl`'s campaign resume now loads the roster `save_roster` wrote (it carried a world saved before the escort and NPCs), so its `start_campaign` pays no second advance, and it loads `vale_road`, the scene the Crossing Inn plays in, where the caravan was left, with Wren placed (later `seq`s move).

## 1.0.0-dev.50 (2026-11-03)
- The escort contract (API-47, Milestone 9; protocol.md §4.17), additive. `campaign.json`'s world block takes an optional `escort` (`destination`, `wage_cp` default 200, `advance_days`, `purse_cp`); the NPC merchant pays each Blade from their own purse, one `wage` ledger entry each (holder `npc:<id>`): the advance at `start_campaign`, the rest on arriving at the destination for the days served (a night lived through, and the day of arrival). New optional `world.escort` in both views (`EscortView`: `merchant`, `destination`, `wage_cp`, `advance_days`, `blades: EscortBlade[]` with `handle`, `served`, `paid_cp`, `done`; the DM's `EscortDm` adds `purse_cp`). New event `escort_settled{destination}` (public).
- New fixture `escort.jsonl` (scene `vale_town`, test world `test_vale`, seed 1): the advance of 2 gp each, a night at the inn's camp, the wolves card, and the arrival at the Old Tower paying 2 gp each for two days served, with `escort_settled`.
- The test campaign now carries an escort to the Old Tower, so `start_campaign` in `travel`, `rest_night`, `road_cards`, `roster` and `place_npcs` logs the two advance `wage` entries (later `seq`s move) and every world view shows the contract.

## 1.0.0-dev.49 (2026-11-03)
- Place NPCs (API-48, Milestone 9; protocol.md §4.16), additive. A world's optional `npcs.json` names townsfolk by place; the engine places the living ones when the party arrives in their place's scene and writes them back (Hit Points, alive, coin, items) when another scene loads, so they are as the party left them on its return. New optional `WorldDm.npcs` (`NpcDm`: `id`, `name`, `place`, `monster`, `attitude`, `alive`, `met`, `hp?`, `notes?`) and `WorldPlayer.npcs` (`NpcKnown`: `id`, `name`, `place`, `alive`; met NPCs only). New enum `NpcAttitude`. The roster's opaque world state now carries the NPCs.
- New fixture `place_npcs.jsonl` (scene `vale_town`, test world `test_vale`, seed 1): Wren the innkeeper is not met in town, is placed when the caravan reaches the Crossing Inn, takes 1 gp from Bren, is gone from the road scene on the hill trail, and is back with 5 gp after a camp night and the way back; `save_roster` holds her coin.
- The test world `test_vale` now has `npcs.json`, so the DM's world view in `travel`, `rest_night`, `road_cards` and `roster` lists Wren, and arriving at the inn logs her `creature_placed` (later `seq`s move).

## 1.0.0-dev.48 (2026-11-03)
- The roster between game sessions (API-45, Milestone 9; protocol.md §4.15), additive. New command `save_roster` (DM) with result `{roster}`. New optional `new_session.roster`. New module `roster.rs`: `Roster{format, characters, world?}`, `RosterCharacter` (`handle`, `pregen`, `level`, `xp`, `choices`, `equipment`, `purse`, `exhaustion`, `malnutrition`, `days_without_food`), `RosterChoice{level, prompt_id, picks}`, `RosterWorld{map, state}` with the world state opaque, and `ROSTER_FORMAT` 1. New error code `bad_roster` (not retryable). `errors.jsonl` lists the new command.
- New fixture `roster.jsonl` (scene `level_up_yard`, seed 3; scene `vale_town`, test world `test_vale`, seed 1). Maren levels up and the party is saved (refused for a player viewer). A new session from that roster rebuilds Maren at level 3 with Hold Person, and Torva with 900 XP and a hand-set Exhaustion 2 (1 from malnutrition) wakes at 1. Three bad rosters: format 2, a missing pregen, a lost level-up answer (refused at `load_scene`). A campaign saved after a leg takes up its world, with the card still on the table.

## 1.0.0-dev.47 (2026-11-03)
- XP and level-ups (API-44, Milestone 9; protocol.md §4.14), additive. A fight the party wins splits the hostile creatures' XP evenly among its characters: new event `xp_awarded{actor, xp, total, can_level_up}` (owner and DM), after `combat_over`. New optional `Sheet.xp` (`Experience`: `points`, `next_level`, `can_level_up`). New commands `level_up{actor}` and `answer_level_up{actor, prompt_id, picks}`, results `{choice?, state}` with a `LevelUpChoice` (`prompt_id`, `actor`, `level`, `label`, `picks`, `options: LevelUpOption[]` with `id`, `name`, `summary?`, `recommended`). New `Awaiting::level_up{prompt_id, actor}`, new event `leveled_up{actor, level}` (public), new reject reasons `not_enough_xp`, `level_up_open`, `no_level_up`, `bad_picks`; `no_say` also covers a level-up not sent as the actor. New optional `PregenFile.recommended` (`PregenRecommendation`: `level`, `prompt_id`, `picks`). `errors.jsonl` lists the new commands.
- New fixture `level_up.jsonl` (scene `level_up_yard`, seed 3): Maren and Torva rout six Goblin Bosses and each gets 600 XP; a level-up refused before the XP, in a fight, as `dm` and while another is open; Maren's spell choice with summaries, a stale prompt, two bad answers and the recommended pick; Torva's skill choice; level 4 refused.
- Fixtures whose fights the party wins now log `xp_awarded` after `combat_over` (later `seq`s move), and every character sheet carries `xp`: `carry`, `cleric_combat`, `duel`, `encounter`, `explore_actions`, `fled`, `goods`, `help_combat`, `m3_trail`, `m4_party`, `m5_fights`, `potion`, `pregens`, `rest`, `sheet`.

## 1.0.0-dev.46 (2026-11-03)
- Road event deck (API-43, Milestone 9; protocol.md §4.13), additive. After every `travel` leg and every night in camp the engine draws a card from the world's deck (`worlds/<id>/deck/*.json`): a d100 world roll (new `RollKind::table`, roller `world`, DM only), then `card_drawn{target, text, choices}` (public). New command `choose_card{actor, choice}`: a Hired Blade's advice on a caravan card or vote on a Blade card (`card_advice`, public), or a player owner's call after every Blade advised. `card_resolved{choice, decided}` and the choice's effects follow: group checks through core, coin as `ledger` entries, `cargo_changed`, `time_lost`, exhaustion through core, and a fight with placed stat blocks.
- New optional `world.card` in both views (`CardDm` with the card id and zone; `CardPlayer` without), new `CardTarget`, `CardChoiceView`, `CardSaid`, `CardDecided`. New optional `start_campaign.human`: the human's creature breaks a tied Blade vote. New reject reasons `card_pending`, `no_card`, `no_say`, `already_spoke`, `waiting_for_advice`, `unknown_choice`. `errors.jsonl` lists the new command.
- New fixture `road_cards.jsonl` (scene `vale_town`, test world `test_vale` with a two-card test deck, seed 1). It covers `choose_card` with no card, a road card after a leg (the DM sees its roll, Maren does not), `rest_night` refused while it waits, Bren's view of the card, a word sent as `dm`, two Blades advising an NPC owner and the majority paying the farmer, a second word, an unknown choice, a night card whose tied Blade vote the human breaks into a group Perception check, and a second night card whose vote starts a fight with a wolf.
- The test world `test_vale` now has a deck, so `travel.jsonl` (tr-9a, tr-9b: the Blades clear the fallen tree) and `rest_night.jsonl` (rn-7a, rn-7b: they pay the farmer; rn-11a, rn-11b: they keep watch) answer the cards their legs and camp nights draw.

## 1.0.0-dev.45 (2026-11-03)
- New command `rest_night{actor, where: inn|camp}` (API-42, Milestone 9; protocol.md §4.12), additive. The caravan's driver ends the day: the party pays the inn (room and board, `ledger` reason `inn`) or eats the caravan's rations, each member's day ends through core's Malnutrition rules (ENG-29), those who can take a Long Rest take one through core (ENG-30: at least 1 Hit Point, 16 hours since the last), and the clock moves to dawn with a new day of travel. Result `rest_night{night, state}`.
- New event kind `night{night}` (public), new type `NightView`, new enum `Lodging`, new reject reason `no_inn`. New optional `inn_cp` on `PlaceDm` and `PlaceKnown`. `errors.jsonl` lists the new command.
- `Sheet.exhaustion` and the creature view's `exhaustion` now come from core (ENG-29); they were always 0.
- New fixture `rest_night.jsonl` (scene `vale_town`, test world `test_vale`, seed 1). It covers a night before a campaign, as `dm`, at an inn where there is none, a first night at the Crossing Inn, a second one too soon for a Long Rest, a third one Maren can't pay, a camp night, and a camp night with one ration for two. The test world's inn now costs 3 gp and the test caravan carries 3 rations, so `travel.jsonl` shows both.

## 1.0.0-dev.44 (2026-11-02)
- New commands `start_campaign{party}` and `travel{actor, to?, pace}` (API-41, Milestone 9; protocol.md §4.11), additive. `start_campaign` starts the living world from the pack's `campaign.json` world block and the world's `map.json` and `goods.json`; `travel` moves the caravan one leg along one road under the SRD 5.2.1 Travel Pace, Travel Terrain, Good Roads and Mounts and Cargo rules, moves the clock and core's time, and loads the scene the leg ends in with the party. Only the caravan's owner, or any party member when an NPC owns it, may travel, as itself; never `dm`.
- New optional `world` in both `State` views (`WorldDm`, `WorldPlayer`; protocol.md §5): clock, position, miles left today, places, roads, caravan. A player sees discovered places only, roads to undiscovered places without where they lead, and no deck zones, route or scene ids.
- New event kinds `traveled{leg}` and `place_discovered{place, name}` (public). New error code `no_campaign`; new reject reasons `not_driver`, `no_road`, `pace_too_fast`, `day_over`, `overloaded`. `errors.jsonl` lists the new commands.
- New fixture `travel.jsonl` (scene `vale_town`, test world `test_vale`, seed 1). It covers travel before a campaign, `start_campaign` as a player and twice, Bren's world view, `travel` as `dm`, an arrival at a good-road Fast pace, a pace too fast for the hills, Maren following the NPC owner's route until the day is spent, `day_over`, a road that doesn't lead back to town, and both views on the road.

## 1.0.0-dev.43 (2026-11-02)
- **Changed meaning:** `place_creature` no longer refuses a side the stat block's faction disagrees with (MON-11; protocol.md §4.10). The creature takes the side it is placed on, and the engine sets the attitude between it and each creature of the scene, both ways, to match. This lets a townsfolk NPC (Guard, Noble, Commoner, Guard Captain, core #70) fight the party. No type changes; the doc comment says so. Scene files are unchanged: their creatures still must agree with their sides.
- `place_creature.jsonl` pc-10 now places a Guard `hostile` (it used to show a wolf refused on the party side). `start_fight.jsonl` gains sf-3b, a Guard named "Town watchman" placed hostile, who fights beside the wolf in sf-7.

## 1.0.0-dev.42 (2026-11-02)
- New command `start_fight{participants}` (API-34, decision 0035; protocol.md §4.4), additive: the DM starts a fight among creatures present that no authored encounter fits. Each participant must be in the scene, conscious, on the party or the hostile side and listed once, with at least one creature on each side. Initiative is rolled as for an authored fight, with no surprise, no surrender and no early end. The fight shows in the DM's `encounters` as `fight_<n>`. Result `start_fight{state}`.
- New fixture `start_fight.jsonl` (scene `place_yard`, seed 1). It covers:
  - a placed wolf;
  - an unknown participant, one listed twice, and only one side;
  - a wolf fight that starts, a second fight while it runs, and `end_combat{fled}` refused;
  - Bren's state in the fight.
- `errors.jsonl` lists the new command.

## 1.0.0-dev.41 (2026-11-02)
- New command `place_creature{handle, monster, side, at, name?, carries?}` (API-33, decision 0035; protocol.md §4.10), additive: the DM places one monster the scene file doesn't list, on the nearest free spot within 10 feet of an anchor or a point. During a fight it joins with its own initiative. `carries` comes from the pack's `stat_blocks` list through the game's DM tool, never from the DM's words.
- New event kind `creature_placed{handle, monster}` (DM only), new error code `unknown_stat_block`, new reject reason `no_room`. `errors.jsonl` lists the new command.
- New fixture `place_creature.jsonl` (scene `place_yard`, seed 1). It covers:
  - a named wolf placed beside the goblin that stands on its anchor;
  - Bren's view of it;
  - a taken handle, `dm` as a handle, an unknown stat block, an unknown anchor, no ground, and a wolf on the party side;
  - a wolf placed during a fight, which rolls initiative;
  - Bren's events, without `creature_placed`.

## 1.0.0-dev.40 (2026-11-02)
- New commands `give`, `steal` and `loot` (ITM-6; protocol.md §4.9), additive. Out of combat and within 5 feet: `give` hands coin or one carried item to another creature; `steal` rolls Sleight of Hand against the target's passive Perception (core's `passive_score`, ENG-32) and moves the goods unseen on a success; `loot` takes every coin and pack item of a fallen or surrendered creature. Core moves the coin with change, all or nothing (ENG-28, core #68). Worn and wielded gear never changes hands.
- New event kinds `ledger` (`from`, `to`, `what`, `reason`, `roll_id?`) and `theft_noticed` (`thief`, `target`), additive. Every movement of coin or items is one `ledger` event and one entry in the session's journal (`nat20-ledger`). A theft entry and its roll are the thief's and the DM's only (§5).
- New sheet field `purse`: coins by kind and `total_cp`, owner and DM only. Every fixture that reads a sheet gains it, at the same seeds; nothing else changes (`cleric_combat`, `explore_actions`, `help_combat`, `m4_party`, `potion`, `pregens`, `rest`, `sheet`).
- New optional scene field `carries` on a creature: the coins and pack items it holds when placed, DM-only like the rest of the scene file. Monsters have no purse otherwise.
- New reject reasons `not_carried`, `insufficient_funds`, `not_fallen` and `nothing_carried`; new `dc_source` value `passive`. `errors.jsonl` lists the three new commands among the known ones.
- New fixture `goods.jsonl` (scene `goods_yard`, seed 1): gifts of coin and a potion, a purse too small, a gift from too far, four thefts that go unseen and one that is noticed, Bren's view without the thefts, a goblin that can't be looted while standing, its fall, the loot, and the empty body after.

## 1.0.0-dev.39 (2026-11-02)
- `Sheet.passive_perception` comes from core's `passive_score` (ENG-32, core #69) instead of the adapter's own sum, and now counts Advantage (+5) or Disadvantage (−5) on Perception checks, as SRD 5.2.1 says. No creature in the fixtures has either, so every fixture value stays; only the version line changes. Rule 5: the adapter no longer computes a rule.

## 1.0.0-dev.38 (2026-10-31)
- New optional field `summary` on `Option` (from `legal_actions`), additive (protocol.md §4.4 and the §5 visibility table): one to three plain sentences on what the option does, the rule's own short text from core's registry, the same for every viewer, never with a DC, odds or a computed number. Absent when the rule has none (monster attacks such as Nimble Escape). The human's action card and the AI players' option text read it from here, so the table keeps no copy of rule text (design "Option descriptions: one source in core", 2026-10-31).
- The core pin moves to core #64's head (a7c2ee7: fork `demo` plus `summary` on actions and spells, filled for every action and spell the four pregens take) until it merges.
- Every fixture that lists options gains `summary` on each option whose rule has one, at the same seeds; nothing else changes (`area`, `carry`, `cleric_combat`, `duel`, `encounter`, `explore_actions`, `fled`, `help_combat`, `m3_trail`, `m4_party`, `m5_fights`, `move_partial`, `potion`, `rest`, `session`, `turn_budget`). Nimble Escape in `cleric_combat` shows the field absent.
- The visibility job scans every summary the fixtures make the engine send: no DC, odds or target number.

## 1.0.0-dev.37 (2026-10-27)
- No wire change: the core pin moves to core #62's head (57fd39e: fork `demo` plus core #61, a Dash that stacks, ENG-26, and core #62, Dodge, ENG-19) until that stack merges. Dodge is a core action, so it is listed among the generic actions wherever a fixture shows the actions on offer. The fixtures that show them re-record at their seeds; each changed response differs only by the Dodge entry and the option numbers after it, and no roll or outcome changes. The game fixtures re-record for the same reason and for the engine rev.
- New optional field `partial` on `move` (API-35; protocol.md §4.1), additive: a route longer than the movement left is walked as far as it goes, to the last free spot along it, instead of being refused with `insufficient_resource`. Core already paths partially (`allow_partial`); the adapter used to pass `false`. In the live runs so far nearly every retry, and the one AI fallback, was this refusal (M7 spec §4.5).
- New field `reached` on the `move` result: whether the walk ends where the creature was sent. It is `false` only for a partial move cut short, so an agent knows not to attack yet. A partial move cut short names no anchor on its `moved`.
- Every fixture with a `move` result gains `"reached": true`, at the same seeds; nothing else changes (`dropped_action`, `explore`, `fled`, `m3_trail`, `m4_party`, `m5_fights`, `pack`, `reactions`, `turn_budget`).
- New fixture `move_partial.jsonl` (scene `fled_yard`, seed 1): Bren's move to a point 40 feet away is refused whole (pm-4); with `partial` he walks his 30 feet and `reached` is false (pm-5); the budget then shows no movement (pm-6); a second partial move, with no movement left, is refused with `insufficient_resource` (pm-7).

## 1.0.0-dev.36 (2026-10-27)
- New optional field `EncounterView.surrendering` (DM state only): the creatures `end_combat{surrender}` would make `neutral` now, the surrender condition's creatures still conscious, in the condition's order. Left out unless `surrender_available` (protocol.md §4.4, §5). The table needs it to offer the human the surrender of exactly those creatures (AGT-30): a participant the condition doesn't name, such as the yard's wolf, fights on and must not be in the offer. It is a hidden key in the leak scan.
- `encounter.jsonl` en-20 and `m3_trail.jsonl` t-27 show it: `goblin_2` is the only goblin still standing when the condition holds.

## 1.0.0-dev.35 (2026-10-27)
- **Changed meaning:** an Opportunity Attack interrupts a move, it doesn't end it (ENG-22, core #59; protocol.md §3, §4.1, §4.4). SRD 5.2.1 has the mover carry on once the reaction is resolved. A `move`, or a walk the engine makes for a `submit`, used to stop where it provoked whether the reactor took the attack or not, and the walk-first option was dropped (`action_dropped`). In the Milestone 6 exit run all 10 windows were one party member against another, and 7 walk-first actions were lost. Now the mover pauses where it provoked, and once the reaction is resolved it walks on to its goal and takes the option it carried. Leaving a further creature's reach on the way opens that creature's own window. Each creature gets one chance per move. A mover the attack drops walks no further. The walk on is logged as its own `moved` in the response that resolves the reaction, after the reaction's entries. When a scripted creature settles the reaction inside the same command, the walk is logged as one `moved` (the session merges the two halves). `provoked` names every creature the move gave a window during the command, in prompt order, including one a scripted creature settled inside it, and `moved_ft` is the distance covered by the time of the response. A move to an anchor names it on the `moved` that arrives, also when that is the walk on. `action_dropped` now means the attack dropped the walker, or the option couldn't be taken where the walk ended. No type changes; the doc comments on `move`, `moved_ft` and `action_dropped` say so.
- A walk no longer stops for a creature that can't see the mover. Core's stop check skips line of sight, so such a walk used to end short with nobody provoked and no window (two walks in the exit run, found by replay). Now no window opens there and the walk goes on.
- The core pin moves to core #59's head (d00786a, fork `demo` 8942a1c plus ENG-22) until it merges.
- New fixture `walk_on.jsonl` (scene `reaction_yard`, seed 23): Bren swings at `goblin_b` 30 feet away. His walk leaves Torva's reach first, and her window opens although she is his ally (wo-7). She declines, and he walks on to the edge of `goblin_a`'s reach (wo-8). `goblin_a` takes the attack and misses, then Bren walks on and swings at `goblin_b` (wo-9). It ends with Ilsa's `events` view.
- `dropped_action.jsonl` now shows the other cause of `action_dropped`. Torva moves 20 feet first, and `goblin_a` declines its window (dr-5, dr-6). Her Greataxe on `goblin_b` then walks her as far as her movement goes and is dropped short of reach (dr-7).
- `reactions.jsonl` loses `goblin_a`'s second `move`: after Torva's attack and Bren's decline, it walks on by itself (re-7). Every later request id and prompt id moves down by one; the rolls are the same.
- `m4_party.jsonl` is re-driven at the same seed 5. Walks now go on past ally windows, so the party stands in other places, and Maren blesses Torva and Ilsa, since Bren isn't a valid Bless target from where she stands. Every exit-run beat still shows: Shield (mp-8), Burning Hands on four monsters (mp-26), Healing Word in the fight (mp-36), a short rest with Hit Dice, a Potion of Healing and Cure Wounds out of combat, and Guidance walking Maren to Bren (mp-45). The rotten stair costs her Concentration on a failed save (mp-47). `m4_party.rs` passes unchanged.
- `m5_fights.jsonl` moves to seed 30 (from 24), recorded with a new policy driver, since the old request list no longer fits the fight. At seed 24 the new driver's party loses the yard fight. The party wins the yard on round 12 and the cellar on round 11, and the rats arrive on round 3. `m5_fights.rs` passes unchanged.
- `explore.jsonl` (mv-18), `m3_trail.jsonl` (t-67 to t-73) and `turn_budget.jsonl` (tb-8 to tb-19) re-record at their seeds: a move that provoked a scripted monster now walks on to its goal. In `m3_trail` `goblin_4` walks on into reach and swings its Scimitar instead of shooting. The game fixtures `m5_yard` (the party still wins, on round 10) and `m3_trail` (version line only) re-record too.

## 1.0.0-dev.34 (2026-10-27)
- New optional field `budget` on the `legal_actions` result, additive (API-38; protocol.md §3, §4.4, §4.8 and the §5 visibility table). In a fight it says what the actor has left of its turn: `action`, `bonus_action` and `reaction` uses left (Action Surge adds one action, a spent one is 0), `movement_ft` (whole feet left, rounded down) and `speed_ft` (this turn's movement, Dash included). Explore mode has no turn and no `budget`. Owner and DM only, like the options. In the Russian exit run of 2026-10-27 the human could not see that Dash had spent his action and left 4 feet of movement, and the DM's `move` was refused twice for the same reason; the human's turn panel, the DM's and the AI players' option text now print it.
- New fixture `turn_budget.jsonl` (scene `duel`, seed 1): no `budget` in explore mode (tb-3); a full budget at Bren's first prompt (tb-5); Dash spends the action and doubles the turn's movement to 60 feet (tb-7); a move that provokes the goblin's Opportunity Attack stops after 5.6 feet, leaving 54 (tb-9), and a second move leaves 29 (tb-11); Second Wind spends the Bonus Action (tb-13); Action Surge gives an action back (tb-15); the next turn starts full again (tb-17); another creature's viewer is refused (tb-18), the DM gets the listing with its `budget` (tb-19).
- Changed meaning (allowed before v1): `legal_actions{actor}` from a creature viewer other than `actor` now answers `not_visible`, as `get_sheet` does; it used to return the actor's options and `unavailable` reasons to anyone. `budget` is therefore absent only in explore mode, never as a hidden field (Rule 3). The game's callers are unaffected: the human's seat and each AI player list their own options, and the DM lists as `dm`. Closes API-39.
- Every fixture with a combat `legal_actions` gains its `budget`, at the same seeds; nothing else changes. `duel.jsonl`, `m3_trail.jsonl`, `m4_party.jsonl`, `m5_fights.jsonl` and nine others (`area`, `carry`, `cleric_combat`, `dropped_action`, `encounter`, `fled`, `help_combat`, `potion`, `rest`).

## 1.0.0-dev.33 (2026-10-24)
- **Changed meaning:** a move that provokes an Opportunity Attack inside another creature's space no longer ends there (ENG-18, core #56; protocol.md §3 and §4.1). SRD 5.2.1 (Moving Around Other Creatures) lets a creature move through another's space but not end its move there. The mover still waits where it provoked while the reaction is open, so the attack is made in reach. Once the reaction is resolved, it walks on along its route to the first free spot, short of the goal, and stops. That walk is logged as its own `moved` in the response that resolves the reaction (`react`, or the command whose scripted reactions resolve it), after the reaction's entries, and its movement is spent; a `move` whose scripted reaction resolves inside it counts the walk on in `moved_ft`. A walk the engine makes for an option (API-32) that provokes inside another creature's space has its walk so far logged in the response that opens the reaction, which names it as its `trigger.event_seq`. A creature the attack drops walks no further. A move that provokes on a free spot is unchanged.
- The core pin moves to core #56's head (1ac0a59, fork `demo` d7df872 plus ENG-18) until it merges. Only `m4_party.jsonl` changes, at the same seed 5. Torva's move at mp-28 provoked inside Ilsa's space and no Opportunity Attack was offered; it now walks on, 12.6 feet. Bren's move at mp-32 provokes Maren, and her decline logs his walk on (mp-33). At mp-45 his move provokes Ilsa, so a new request, mp-46, has her decline, and every later request id and prompt id moves up by one. Maren's Guidance after the rest now reaches Bren and is cast (mp-60), where it used to be dropped because he stood inside Torva's space. Her failed Concentration save at mp-61 is now for Guidance. The fight, the rest, the healing and the audit hold, and `m4_party.rs` checks the walk before Guidance in place of the dropped action. `dropped_action.jsonl` still covers `action_dropped`. Every other fixture replays unchanged.

## 1.0.0-dev.32 (2026-10-24)
- **Changed meaning:** `moved` is also logged for a walk the engine makes on its own for an option (API-32, API-25, Milestone 6 spec C3; protocol.md §4.1, §4.4, §4.7). A `submit` on a target out of reach walks the actor first, and a scripted monster walks to the creature it attacks; neither walk was logged, so a player saw a wolf bite from across the yard, and an Opportunity Attack the walk provoked named some other entry as its `trigger.event_seq` (an older `moved` of the walker, or the `action_dropped`). Now the session logs `moved{from, to}` once the walker stops, right before the `action` it walked for (in the same response, even while a reaction to that `action` is pending), or before the `action_dropped` when it didn't get to take it, and a reaction the walk provokes names that `moved`. No type changes; the `moved` doc comment says so.
- Re-recorded at the same seeds. No roll or outcome changes: only the new `moved` entries, and the `seq` and `log_head` values after them. `dropped_action.jsonl`: Torva's walk is logged (seq 13) before the `action_dropped`, and `goblin_a`'s reaction prompt names it (dr-6). `pack.jsonl`: `wolf_b` walks up to Bren before its Bite (pk-6). `explore_actions.jsonl`: Maren's walk to Bren out of combat (ex-5). `m4_party.jsonl`: `wolf_1`'s approach (mp-7, before the Bite that Ilsa's Shield prompt answers, which its `trigger.event_seq` names) and Maren's walk before her dropped Guidance (mp-59). `m3_trail.jsonl`: three monster approaches. `m5_fights.jsonl`: nine. The game fixture `m5_yard` gains the three wolves' approaches; `m3_trail`'s game session log changes only in its version line.

## 1.0.0-dev.31 (2026-10-23)
- New event kind `action_dropped{actor, option_id, name, targets}` (public), additive (API-31, Milestone 6 spec C2). A `submit` whose target is out of reach or sight walks the actor first; when the walk provokes an Opportunity Attack it stops there (§4.1) and core drops the option it carried, and an option can also fail where the walk ends. The submit was accepted and nothing was logged, so a player was told its attack happened when it didn't. Now the session logs `action_dropped` in place of the `action`; nothing the option costs is spent, the movement is, and in a fight the actor's action prompt comes back once any reaction is resolved. protocol.md §4.4 drops the known gap. A random probe of the Milestone 5 yard (about 120 seeded fights, client options on out-of-reach targets) dropped 7 such actions silently before this change.
- New fixture `dropped_action.jsonl` (test scene `reaction_yard`, seed 23): Torva, beside `goblin_a`, swings her Greataxe at `goblin_b` 25 feet away. The walk leaves `goblin_a`'s reach and stops after about 4 feet; the response logs `torva moves but doesn't get to use Greataxe attack.` and the DM's reaction prompt for `goblin_a`, whose `trigger.event_seq` is that entry (dr-6). The DM declines (dr-7), Torva's prompt comes back with her Action unspent, and she attacks `goblin_a` (dr-9, dr-10). It ends with Ilsa's `events` view.
- `m4_party.jsonl` is re-recorded at the same seed: Maren's out-of-combat Guidance on Bren (mp-59) walked her next to him and was dropped without a word; it now logs `action_dropped`, and every later `seq` and `log_head` moves up by one. So the Concentration save Maren fails at mp-60 is for Bless, not Guidance, as the entries already showed. No other fixture changes.

## 1.0.0-dev.30 (2026-10-21)
- **Changed meaning:** a reaction prompt's `trigger.event_seq` names the event the reaction answers, not the log head when the prompt opened (ENG-1, Milestone 4 spec §4.3 and §7 step 11; protocol.md §3). For an Opportunity Attack it is the mover's `moved`; for a reaction to an attack (Shield, Reckless Attack) it is the attacker's `action`, since core offers Shield on the attack roll but the roll is logged only after the reaction resolves, against the final AC. The spec named the attack `roll`; logging it before the reaction would show a hit that Shield then turns into a miss. Every recorded fixture already had the two equal, so none changes.
- New fixture `reactions.jsonl` (new test scene `reaction_yard`, seed 23, the DM driving both goblins): `goblin_a` walks out of Torva's reach and Torva takes the Opportunity Attack (re-4, re-5; `event_seq` 11 is the `moved`) and declines the Reckless Attack that follows (re-6; `event_seq` 12 is his own `action`); its next leg leaves Bren's reach and Bren declines (re-7, re-8); `goblin_b`'s Scimitar would hit Ilsa's AC 11 with 11, she casts Shield (re-13, re-14; `event_seq` 23 is the goblin's `action`) and the roll is logged as 11 vs AC 16, a miss. The fixture ends with the DM's `events` view.
- No wire change: the core pin moves to core #52's head (a206929: 9823766 plus core #51, the Dragonborn Breath Weapon, and core #52, an event sequence across core's two logs), until that stack merges into demo. The session now puts the encounter log and the global log into one order by core's sequence number before logging a batch (API-16, Milestone 4 spec §7 step 13); no recorded fixture had a batch that wrote to both logs, so none changes order.
- Ilsa gains `dragonborn/breath_weapon/red/cone` (15-foot cone) and `dragonborn/breath_weapon/red/line` (30-foot line, 5 feet wide), area options aimed like Burning Hands, each costing the Action and one of two uses a long rest (CHR-9, spec D6). Their saves carry `dc_source: rule` (8 + Constitution modifier + Proficiency Bonus, spec §4.3). `pregens.jsonl` gains them in her sheet's features and the `dragonborn.breath_weapon` resource; `area.jsonl` and `m5_fights.jsonl` list them in her options, and `area.jsonl` gains ar-17 to ar-22: her line catches only the lookout, whose Dexterity save of 13 beats DC 12 for half of 1d10 fire, shown to the DM as a `Successful Save` modifier. Breath Weapon costs the whole Action rather than replacing one attack, the same until a character has Extra Attack, and stays at two uses because species traits apply at level 1 only.
- **Changed meaning:** a natural 20 on a Death Saving Throw restores 1 Hit Point (SRD 5.2.1, Death Saving Throws) instead of counting as two successes, and the creature takes the turn it woke on (core #53, pin 935d516). The session logs `healed` (amount 1, no `source_roll`, since the death save is not a healing roll), the owner's `hit_points` and `life_state` `conscious`, in that order. `m5_fights.jsonl` changes from mf-520, where Torva rolls the natural 20 (Copilot on table #79): she wakes at 1 Hit Point and gives Bren her Potion of Healing; the run still ends with the party winning both fights.
- No wire change: Milestone 4's exit run (API-29, spec §7 step 14 and §9). New fixture `m4_party.jsonl` (new test scene `m4_party_yard`, seed 2): each pregen reads its own sheet (Bren AC 19 HP 20, Torva 13/23, Maren 18/17, Ilsa 11/14); in the fight against three Goblin Warriors and a Wolf, Maren casts Bless, Ilsa casts Shield against a Shortbow (mp-11, mp-29) and Burning Hands on all four monsters (mp-25), and Maren's Healing Word brings Ilsa back up (mp-57); after a short rest Torva drinks a Potion of Healing (mp-67) and Maren casts Cure Wounds on Ilsa out of combat (mp-70); then Maren concentrates on Guidance and the scene's `rotten_stair` check hurts her, so she fails a Concentration save (mp-71, mp-72). It ends with the DM's `events` view. New test `crates/nat20-duel/tests/m4_party.rs` checks the four sheets' AC and HP against spec §3, every beat above, and audits the log with `require_all`.
- No wire change: two fixes to the scripted monster policy (MON-6, MON-8; Copilot on table #77 and #78). A creature whose Speed is 0 (Paralyzed, for one) stays Prone when a fight ends or a scene loads (SRD 5.2.1, Prone). A retreating monster (Nimble Escape when Bloodied) now moves away from every hostile creature, not only the one it fought, and stops only on a point outside every hostile creature's reach; it tries a full, three-quarter and half move straight away and 45 degrees either side, and stays put if none qualifies. `pack.jsonl` is re-recorded at the same seed 18 with the same beats (the goblin retreats to (-31.8, 13.4)). `m5_fights.jsonl` moves to seed 27 (was 7, where the party now loses the cellar fight): the party wins the yard fight on round 9 and the cellar fight on round 8, with the two Giant Rats arriving on round 3.
- No wire change: the core pin moves to fork `demo` d9c6b37, which adds core #54 (ENG-12): a walk into range of a target now ends on a free spot, never in another creature's space, and a walker with no free spot ahead stays where it is. Three fixtures are re-recorded. `m3_trail.jsonl` keeps seed 54 and every Milestone 3 feature. `m4_party.jsonl` moves to seed 5 (was 2, where Maren now keeps Concentration), with every beat of the exit run still shown. `m5_fights.jsonl` moves to seed 24 (was 27, where the cellar fight now ends before the Giant Rats arrive): the party wins the yard fight on round 9 and the cellar fight on round 13, the rats arrive on round 3, and no two conscious creatures share a spot in any `get_state`. Every other fixture replays unchanged.

## 1.0.0-dev.29 (2026-10-20)
- **Changed meaning:** `conditions` and `condition_added`/`condition_removed` now carry `prone` (MON-8, API-20, Milestone 5 spec §4 and §7 step 7; protocol.md status). Core applies Prone (a Wolf's Bite on a Medium or smaller target) and stands the creature at the start of its turn for half its Speed. When a fight ends, every conscious creature still Prone stands, and `condition_removed{prone}` follows `combat_over`. No type changes: `prone` was already a `Condition`. Rolls' `advantage_sources` (DM view only) now name `nat20_core::effect.condition.prone` and `nat20_core::effect.monster.pack_tactics`.
- New fixture `monsters.jsonl` (new test scene `prone_yard`). Seed 60, the DM driving every monster: `wolf_a`'s Bite on Bren has Advantage from Pack Tactics in the DM's `advantage_sources`, while Bren's own `events` view of the same roll has none, and the hit knocks him Prone (mo-6, mo-7). `goblin_a`'s Scimitar on Prone Bren rolls with Advantage and adds its 1d4 (mo-9). `wolf_b` bites Maren with a straight roll, crits, and knocks her Prone (mo-11). `goblin_b`'s Shortbow on Prone Bren from 30 feet rolls with Disadvantage (mo-13). Maren stands as her turn starts, Dashes, and a 50 ft move is refused with 45 ft left (mo-14 to mo-16). Bren stands as his turn starts and a 20 ft move is refused with 15 ft left (mo-17, mo-18). `wolf_a` knocks Bren Prone again, and `end_combat{scenario}` logs `combat_over` before `condition_removed{prone}` (mo-20, mo-21).
- No wire change: the scripted monster policy (MON-6, spec §7 step 8) picks targets and takes Nimble Escape in the server. New fixture `pack.jsonl` (new test scene `pack_yard`, seed 18): `wolf_b`'s first Bite goes to Bren, whom `wolf_a` engages, not to the nearer Maren (pk-6); with Bren Prone and Maren beside it, `wolf_a` bites Bren (pk-8); Bren drops the goblin to 5 of 10 Hit Points (pk-9), and on its turn it takes Nimble Escape, moves away and shoots (pk-10). Scripted monsters now choose differently, so `duel.jsonl` (seed 1, same story), `m3_trail.jsonl` (seed 54, was 5, so the trail still reaches the cellar with every Milestone 3 feature; `nat20-duel`'s seeded trail test follows) and `rest.jsonl` (seed 21, was 16, rebuilt by a driver that steps to the goblin when Nimble Escape takes it out of reach) are re-recorded.
- No wire change: Milestone 5's exit run (MON-9, spec §7 step 10 and §9). New fixture `m5_fights.jsonl` (seed 7, scenes `m5_s3_yard` and `m5_s5_cellar`): the four pregens beat four Goblin Warriors and three Wolves, take a short rest, then beat the Goblin Boss, three Warriors, two Wolves and the two Giant Rats that arrive on round 3, every monster run by the scripted policy; it ends with the DM's `events` view of the whole session. New test `crates/nat20-duel/tests/m5_fights.rs` audits that log with `require_all`: every roll, monster rolls included, is cited and adds up. No goblin attacks with Advantage at this seed, so the run has no 1d4 rider die; `monsters.jsonl` (mo-9) records and replays one. `m5_s5_cellar` gives each pregen its own `party_start` anchor, since extra party members share the last one. The run also shows ENG-12 and API-31 still open: from yard round 8, Bren and `wolf_2` share a point, Bren's Longsword lists the Wolf 4 feet away as out of reach, and the fight drags to round 24.
- `fled.jsonl` gains a second session (fl-12 to fl-27, seed 1): with `goblin_a` dead, `end_combat{fled}` sends only `goblin_b` away, and the dead goblin stays in the DM's `get_state`.

## 1.0.0-dev.28 (2026-10-20)
- **Changed meaning:** `SceneCreature.monster` names a stat block in the core registry's `monsters/` (MON-1, Milestone 5 spec D1, D10 and §7 step 4). A short id such as `goblin_warrior` means `nat20_core::monster.goblin_warrior`, so every scene file stays valid; a namespaced id (`nat20_demo::monster.<name>`) is new and passes through. The server's own `data/monsters/` is gone. Core checks every block when its registry loads, so a scene can now only fail with an unknown or malformed id (`bad_scene`, "Stat block <id>: there is no such stat block.").
- The core pin moves to core #50's head (9823766: demo e9ade31 plus core #45 monster registry kind, #46 the four SRD 5.2.1 stat blocks, #47 Advantage and Disadvantage cancel, #48 Prone, #49 unarmoured AC and #50 monster traits), until that stack merges into demo. The Goblin Warrior now has CR 1/4 (XP 50), a real Shield, the extra 1d4 on an attack roll with Advantage and Nimble Escape. Two fixtures moved: `cleric_combat.jsonl` cc-33 (the goblin's DM `legal_actions` adds `monster/nimble_escape`, a Bonus Action) and `sheet.jsonl` line 4 (the goblin's sheet lists its Shield and Stealth +6 with Expertise, as the SRD block has). No roll id or value moved in any fixture: XP 50 was already in place from core #44.
- New stat-block guard (spec §9): a server test spawns the Goblin Warrior, Goblin Boss, Wolf and Giant Rat from core's registry and compares AC, Hit Points, Speed, ability scores, CR, XP, Proficiency Bonus, to-hit and damage dice with a numbers-only SRD 5.2.1 excerpt in `crates/nat20-api-server/tests/data/` (CC-BY-4.0, `ATTRIBUTION.md` beside it). No wire change.

## 1.0.0-dev.27 (2026-10-20)
- `end_combat{fled}` is served (API-9, Milestone 5 spec D7, D11 and §7 step 9; protocol.md §4.4 and §6). Accepted only when the running encounter lists `fled` in `end_reasons`, else `rejected` with `condition_not_met`. The conscious participants not on the party's side leave the scene; those at 0 Hit Points stay; the party wins. **Changed meaning:** it answered `not_implemented` before, so `encounter.jsonl`'s `end_combat{fled}` now answers `condition_not_met` (its encounter lists only `scenario`).
- New public event `fled{handles}`, logged before `combat_over{reason: fled}`. Additive: a new event kind.
- New fixture `fled.jsonl` (new test scene `fled_yard`, seed 5): refused where the encounter doesn't list `fled` (DM and player messages), accepted where it does; both goblins run and are gone from the DM and player states. The scene has no non-participant: `load_scene` refuses a neutral creature hostile to the party (`bad_scene`, the fight could never end), so "a creature outside the fight stays" is covered by protocol text only.

## 1.0.0-dev.26 (2026-10-20)
- Area targeting (API-10, Milestone 4 spec §4.2, §4.3 and §7 step 10; protocol.md status, §4 and §7). `Targeting` gains `area`. `ActionOption` gains optional `area{shape, size_ft, from_self, aims}` (`OptionArea`, `AreaShape`, `AreaAim`): each aim at another living creature or an anchor, with the creatures it would catch. **Breaking before v1:** a new enum value on `Targeting`, which is not on Rule 2's additive list (spec §4.2 allows it before v1).
- `submit` gains optional `aim` (`Aim`: `creature`, `anchor` or `point`). The `point` field is served for area options and means `aim: {kind: point}`. **Changed meaning:** `point` answered `not_implemented` before; the `not_implemented.jsonl` case for it is removed.
- New `RejectReason::area_empty`: an aim that catches no creature, refused so nothing is spent. Additive.
- An area option's `action` entry lists the creatures the area caught in `targets`.
- The Wizard pregen `wizard_l2` (Ilsa, a red Dragonborn Soldier, AC 11, 14 HP) joins the `party` scene, and `pregens.jsonl` gains her sheet. New fixture `area.jsonl` (scene `area_field`): the area previews; `area_empty` out of combat and in it; `out_of_range` for Acid Splash aimed 200 feet away; `wrong_mode` for a cone that would catch a goblin out of combat; `bad_request` for an aim on Fire Bolt; Burning Hands aimed at an ally catching him and the goblin behind him; Thunderwave aimed with `point`.

## 1.0.0-dev.25 (2026-10-20)
- Conditions are filled (API-20, Milestone 4 spec §4.2, §4.3 and §7 step 12; protocol.md status, §4.2, §5 and §6). `conditions` in state and on the sheet carries what core models: `unconscious` for a creature at 0 Hit Points that isn't dead, and `incapacitated`, `paralyzed` and `poisoned` from their effects. Other players see every condition except `invisible`. **Changed meaning:** `conditions` was always empty before.
- `condition_added` / `condition_removed` start being logged, public, right after the entry that explains them (Unconscious after `life_state`). Before, they were in the contract but never logged.
- New `EffectLine{id, name, source}`. `CreatureFull` (owner and DM) gains `effects` and an optional `concentration`, and `Sheet` gains `effects`. These list a creature's lasting effects: Bless, Guidance, Shield of Faith, Guiding Bolt's Advantage, a Help's Advantage, Action Surge, Rage and Dash. Additive: new response fields.
- New events `effect_started{target, effect, name, source}` and `effect_ended{target, effect, name}`, for the DM and the target's owner. Placement is in protocol.md §6. Additive: new event kinds. The spec had `effect_ended{target, effect}` without `name`; `name` lets the text read "Maren is no longer under Bless."
- Every fixture is re-recorded. The changes are the new entries above, the new `effects` field (empty unless an effect is up), and the `seq`, roll id and `next` cursor shifts they cause. A per-line check strips the new kinds and fields, normalises seq and roll ids, and finds every other value equal.

## 1.0.0-dev.24 (2026-10-20)
- Potions of Healing (ITM-4, Milestone 4 spec §4.2, §4.3 and §7 step 9; protocol.md §4.4, §5, §6 and §7). `legal_actions` offers `use/<item>` for a carried item that is used up, named after the item. `ActionOption` gains optional `item{id, remaining}` (`OptionItem`), present only on item options. A potion costs a Bonus Action and targets one creature within 5 feet, the actor included, in a fight and out of one. Additive: a new optional field.
- New public event `item_used{actor, item, target}`, logged right after the `action` that used the item and before its healing roll. Additive: a new event kind.
- New `RejectReason` `no_item_left`: a `use/<item>` submit after the last one is gone. Additive: a new error reason. protocol.md §7 now also lists `not_proficient`, which dev.15 added to the type but not to the table.
- The core pin moves to core #43's head (7e715dd, Potion of Healing as a consumable item). Every pregen now carries one Potion of Healing (spec §3). So every fixture that lists a pregen's options gains `use/potion_of_healing` (or an `unavailable` entry for it once the Bonus Action is spent), and every sheet gains a `potion_of_healing` equipment line. These are the only changes in `carry`, `cleric_combat`, `duel`, `encounter`, `explore_actions`, `help_combat`, `m3_trail`, `pregens`, `rest`, `session` and `sheet`; no roll changes.
- New fixture `potion.jsonl` (new test scene `potion_camp`, seed 1). A fall drops Bren to 0 Hit Points. Out of combat, Maren gives him her potion (`item_used`; he regains 9 and is conscious). A second try answers `no_item_left`, and her sheet no longer lists a potion. In the fight, Bren drinks his own as a Bonus Action and regains 7. His options no longer list the potion, and he still attacks with his action.

## 1.0.0-dev.23 (2026-10-20)
- **Changed meaning:** `load_scene` after the first passes ten minutes for the creatures of the scene being left (API-28, Milestone 4 spec D9 and §7 step 8, second slice; protocol.md §2). Effects that last until someone's next turn, and spells of ten minutes or less (Bless, Guidance, Shield of Faith), end on the way. Before, only one turn passed, so only effects lasting until a next turn ended.
- **Changed meaning:** `concentration_ended{reason: expired}` is now logged (ENG-13, with core #22 pinned): in a fight right after the caster's `turn_start` when the spell runs out there, between scenes right before `scene_loaded`. No type changes: `expired` was already a reason. The spec also named an `effect_ended` event; v1 has none, so an effect without Concentration still ends without an entry.
- `explore_actions.jsonl` goes on after the fight: the party moves on to scene `m3_s2_road`, Bless ends (`concentration_ended` `expired`, before `scene_loaded`), and Maren's sheet no longer shows Concentration. No other fixture changes.

## 1.0.0-dev.22 (2026-10-19)
- **Changed meaning:** `legal_actions` and `submit` are served in explore mode (API-28, Milestone 4 spec D7 and §7 step 8, first slice; protocol.md §4.8). In explore mode, `legal_actions` lists the options a creature could take on a turn of its own, with an empty `prompt_id` and `can_end_turn: false`; before, it answered `wrong_mode`. A `submit` without a `prompt_id` takes one option as such a turn: the actor's next turn starts first, as for `help`. A `submit` that carries a `prompt_id` in explore mode still answers `wrong_mode`, so late combat decisions stay harmless. So does an explore `submit` aimed at an enemy, since a fight starts only with `start_combat`. That is a deviation from the spec, which had explore mode ignore the id.
- `submit.prompt_id` is optional: required in combat (a missing one is `bad_request`), left out in explore mode. A request field that was required becomes optional, so every request that was valid still is. `check-breaking` lists it as a type change, so it gets this line. `errors.jsonl`'s malformed `submit` now leaves out `option_id` instead of `prompt_id`.
- New fixture `explore_actions.jsonl` (new test scene `cleric_camp`, seed 4). A low fall hurts Bren. Out of combat, Maren's `legal_actions` has no prompt id. She casts Cure Wounds on Bren, then Guidance (Survival) on him, then Bless on both of them, each as a turn of her own. Bren's Survival check to read tracks adds Guidance's d4. Bless replaces Guidance (`concentration_ended` `replaced`). An unknown option answers `unknown_option`; an explore submit with a prompt id, and Sacred Flame at the goblin, answer `wrong_mode`. Maren's sheet shows Bless and two spent slots. In the fight that follows, Bless adds its d4 to Bren's first attack. `session.jsonl` re-records its explore `legal_actions` line.

## 1.0.0-dev.21 (2026-10-19)
- New public events `concentration_started{actor, spell}` and `concentration_ended{actor, spell, reason}` with `ConcentrationEndReason` `replaced|failed_save|incapacitated|expired|ended` (API-27, Milestone 4 spec §4.3 and §7 step 7, last slice; protocol.md §6). Core logs only that concentration was lost; the server reads the reason from the same batch: a failed Concentration save, then 0 Hit Points, then a caster now holding a different spell (`replaced`), else `ended`. Additive: new event kinds, which clients ignore if unknown.
- `Sheet` gains optional `concentration{spell}` (`SheetConcentration`): the spell the creature concentrates on now (protocol.md §4.2). Additive; absent when there is none, so no recorded sheet changes.
- A Concentration save's label reads "a Constitution saving throw to keep Concentration" (it read "a concentration saving throw"). No recorded label changes before this version.
- `cleric_combat.jsonl` logs `concentration_started` for Bless and adds a second session (new test scene `cleric_duel`, seed 1): Maren casts Bless on herself, her sheet shows `concentration`, a goblin hits her for 7, she fails the DC 10 Constitution save (1d20 4 + Bless 1d4 2 + 2 = 8), Bless ends with `failed_save`, her sheet no longer shows it, her own view of Sacred Flame's save has no DC or `dc_source`, and casting Bless while holding Shield of Faith ends Shield of Faith with `replaced`.

## 1.0.0-dev.20 (2026-10-19)
- **Breaking (allowed before v1; Rule 2):** spell options are `cast/<spell>/<level>`, or `cast/<spell>` for a cantrip, named after the spell (API-27, Milestone 4 spec §4.3 and §7 step 7, second slice; protocol.md §4.4). They used to be core's raw action ids. `ActionOption` gains optional `spell{id, level, concentration}` (`OptionSpell`), present only on spell options. Additive apart from the ids.
- **Changed meaning:** `unavailable` entries carry the option id the option would have if offered (`melee_attack/longsword`, not `melee_attack`) and its display name ("Longsword attack"). `duel`, `m3_trail`, `carry` and `rest` are re-recorded for it, with no other change.
- `DcSource` gains `spell_save_dc`: a save against a caster's spell save DC, such as Sacred Flame's. **Changed meaning:** `stat_block` now means a monster's own DC only (it used to say "or spell"), and a Concentration save's DC is `rule`. Additive variant; clients that ignore unknown values keep working.
- Save labels read "a Dexterity saving throw" (they read "a ability( dexterity) saving throw" for a spell's save). No recorded label changes.
- New fixture `cleric_combat.jsonl` (new test scene `cleric_brawl`, seed 118): Bren falls before the fight; Maren's Healing Word lifts him, Sacred Flame's Dexterity save shows `dc_source: "spell_save_dc"` in the DM view, Guiding Bolt hits and Bren's next attack on that goblin has Advantage, Bless adds a d4 to Bren's attack, Divine Spark heals him, and Maren's sheet shows her spent slots and Channel Divinity. The goblins pass their turns.
- Fixtures with a session start now read `$CONTRACT_VERSION` in its text too (dev.19's re-record wrote the literal version into `carry`, `encounter` and `rest`).

## 1.0.0-dev.19 (2026-10-19)
- Sheets gain `spellcasting` and `spells` (API-27, Milestone 4 spec §4.2 and §7 step 7, first slice; protocol.md §4.2 and §5). `spellcasting` is one `SpellcastingLine{class, ability, save_dc, attack_bonus}` per class with the Spellcasting feature. `spells` is one `SpellLine{id, name, level, prepared, concentration}` per spell the creature can cast or prepare: cantrips first, then by level and name. Both are empty for non-casters. Additive: new response fields, owner and DM only, like the rest of the sheet.
- `ResourcePool` gains optional `short_rest_regain` (API-30): how many expended uses a Short Rest gives back when `recharge` is `long_rest`. It is 1 for Second Wind, Rage and Channel Divinity (core #15 and core #16, pinned by table #51). Additive.
- New `pregens/cleric_l2.json`: Maren, a Human Soldier Cleric with Divine Order: Protector (decisions D3 to D5). Skillful: Persuasion. Versatile: Skilled with History, Perception and Religion. Class skills Insight and Medicine. Chain Mail, Mace and Shield. AC 18, 17 Hit Points, spell save DC 12, spell attack +4, 3 level 1 slots, Channel Divinity 2. Cantrips Guidance, Sacred Flame and Spare the Dying; prepared Bless, Cure Wounds, Guiding Bolt, Healing Word and Shield of Faith. Her spells are ordinary `choices` answers (`choice.cantrips`, then `choice.spells` once per level), so the pregen format needs no spell field.
- Display names keep short joining words lowercase after the first word ("Shield of Faith", "Spare the Dying"). No recorded name changes.
- `pregens.jsonl` adds Maren to the `party` scene, reads her sheet, and shows another player's `get_sheet` answering `not_visible`. Every fixture that reads a sheet is re-recorded for the two new fields and Second Wind's `short_rest_regain`.

## 1.0.0-dev.18 (2026-10-18)
- Pregen files gain optional `skill_choices` (CHR-4, Milestone 4 spec §7 step 4; protocol.md §2.2): each entry answers one skill prompt that a species, subspecies, background or feat asks (Human Skillful, the Skilled feat), keyed by that registry id in `source`, with the skills picked. `skills` stays the class's own picks. A skill prompt with no matching entry, or an entry no prompt used, refuses the scene with `bad_scene`. Additive: no wire type changes; `hello` reports the new schema hash.
- **Changed content:** `pregens/fighter_l2.json` is now the demo Fighter (decision D2): Bren is a Human Soldier (Skillful: Insight; Versatile: Skilled with Medicine, Persuasion, Survival; Savage Attacker from Soldier), class skills Acrobatics and Perception so nothing repeats Soldier's Athletics, Fighting Style: Defense, Chain Mail, Longsword and Shield: AC 19, 20 Hit Points. The Flail and Javelins are gone. New `pregens/barbarian_l2.json`: Torva, a Human Soldier Barbarian (Skillful: Survival; Skilled: Insight, Medicine, Stealth) with a Greataxe, AC 13 from Unarmored Defense, 23 Hit Points.
- New fixture `pregens.jsonl` (new test scene `party`): both sheets show the spec's AC and Hit Points. Every fixture with Bren is re-recorded: his AC, skills, items and Savage Attacker change the numbers. To keep each story, `carry.jsonl` now uses seed 41 (was 9), `encounter.jsonl`'s second session seed 5 (was 4), `m3_trail.jsonl` seed 5 (was 4), and the not-proficient Help in `help.jsonl` and `help_combat.jsonl` asks for Arcana instead of Medicine, which Bren now has.

## 1.0.0-dev.17 (2026-10-18)
- New pregen file format (API-26, Milestone 4 spec §4.1 and §7 step 1, decision D1; protocol.md §2.2): contract module `pregen.rs`, root `PregenFile`, exported as a third schema `generated/nat20-pregen.schema.json` with TS types in the engine client's `pregen` namespace. `hello.schema_sha256` now covers the wire, scene and pregen schemas, in that order. A scene's `pregen` id names `pregens/<id>.json` at the repository root; the engine builds the character through core's level-up path, answering each prompt from the file (species, background, class, ability scores, `choices` by prompt id, skills), takes the gold option of every starting equipment prompt, then gives the file's `equipment` and `money`. An optional `_comment` string is allowed on the file and on each section; any other unknown key is refused. A file that is missing, invalid, or leaves a prompt unanswered refuses the scene with `bad_scene`, naming the pregen and the problem. Additive: no wire type changes.
- `pregens/fighter_l2.json` is Bren as before (Dragonborn Fighter, Defense, Chain Mail and Longsword, AC 17, 20 Hit Points), so every fixture is unchanged; `hello` reports the new schema hash, which fixtures read as `$SCHEMA_SHA256`.

## 1.0.0-dev.16 (2026-10-18)
- Help in combat (CHK-4, API-14, Milestone 3 spec §7 step 10, second slice; protocol.md §4.7). `legal_actions` offers core's Help as options: `help/assist_ability_check`, with a `variant` per skill the helper is proficient in (`help/athletics`, ...), `help/assist_attack_roll` against a hostile within 5 feet of the helper, and `help/stabilize` for a creature at 0 Hit Points within 5 feet. Docs only, no wire type change.
- `submit.variant` is served: an option with `variants` needs one of them (`rejected` with `needs_variant`), a variant the option does not list answers `unknown_option`, and a `variant` on an option without variants answers `bad_request`. It used to answer `not_implemented`; only `submit.point` still does, with the message "Targeting a point".
- **Changed meaning:** `legal_actions` targets now include creatures at 0 Hit Points that are not dead (only dead creatures are left out), since Help can stabilize them and an attack may target them. The scripted monsters still attack only creatures that are up.
- A dying creature's turn in a fight is its death save: the engine rolls it at the start of the turn (`death_save`, `dc_source: "rule"`) and ends the turn. Docs only.
- New fixture `help_combat.jsonl` (new test scene `help_brawl`): with seed 4 Bren's options list Help with his three skills, a submit without a variant is refused as `needs_variant`, `help/medicine` as `unknown_option`, and `help/athletics` is taken; with seed 1 Bren falls before the fight, fails two death saves, and Ana stabilizes him on her second try, declining Tactical Mind after the first; with seed 7 Ana takes Tactical Mind after a failed Medicine check, and 1d20 (3) + 1d10 (7) = 10 makes Bren Stable (core #7 and core #8, pinned by table #35). `not_implemented.jsonl` carries the new message.

## 1.0.0-dev.15 (2026-10-18)
- New command `help{actor, help}`, explore mode only (CHK-4, Milestone 3 spec §7 step 10, first slice; protocol.md §4.7). `HelpSpec::assist_check{ally, skill}` gives the ally Advantage on their next check with the skill; `HelpSpec::stabilize{target}` makes a DC 10 Wisdom (Medicine) check to make a creature at 0 Hit Points Stable. The engine runs core's Help action (U6, core #7, pinned by table #35). Result `help{}`; the `action` event, the Medicine roll and any `life_state` are in `events`. In combat it answers `wrong_mode`; Help as a combat option comes next.
- Additive: `RejectReason::not_proficient`; `DcSource::rule`.
- **Changed meaning:** a death save's roll now carries `dc_source: "rule"` instead of none, so every check and save names where its DC came from. Engine skill checks, the Medicine check of a stabilize, carry `rule` too and read "a Wisdom (Medicine) check" like the table's own checks.
- `request_check` now spends a pending Help: the check goes through core's event handling. A reaction it would offer out of combat (Tactical Mind) is declined (CHK-6). Docs only, no wire type change.
- New fixture `help.jsonl` (seed 3, new test scene `help_yard`): Bren helps Ana's Athletics, her next Athletics check rolls 2d20 and names the Help in `advantage_sources`, the one after rolls 1d20; a Medicine assist is refused as `not_proficient`; Bren falls to 0 Hit Points; Ana fails one stabilize (her own player view) and succeeds the next, and a third is refused since Bren is Stable. `errors.jsonl` lists `help` among the commands.

## 1.0.0-dev.14 (2026-10-18)
- Round spawns and `spawn` during a fight are served (API-8, Milestone 3 spec §7 step 9, second slice; protocol.md §4.6). Creatures placed during a fight join it through core U7 (core #6, pinned by table #33): each rolls initiative, logged after `spawned`, and acts at its place in the order. A round spawn is placed when a fight in the scene reaches its round, unless its `unless` holds then; a cancelled one is not placed later, in any fight of the scene. A spawn keeps a pending prompt's id and a pending reaction's trigger. `spawn` during a fight used to answer `not_implemented`. Docs only, no wire type change: `Spawn` (the command), `SpawnWhen::Round` and `spawned` now say this.
- Fixture `spawn.jsonl` (seeds 2, 1 and 6): the DM's reserve now joins the cellar fight with its initiative roll while Bren's action prompt keeps its id, and is then refused as already spawned; with seed 1 the rats arrive at round 3 and roll initiative; with seed 6 Bren is Bloodied by round 3, so the rats never come.

## 1.0.0-dev.13 (2026-10-18)
- `spawn` is served for spawns declared `when: dm`, in explore mode (API-8, Milestone 3 spec §7 step 9, first slice; protocol.md §4.6). Flag spawns are placed by the engine when a fight starts in the scene while their flag is set, and join that fight. A spawn is placed at most once per scene. `spawn` during a fight answers `not_implemented`, and round spawns are not placed yet; both wait for core U7.
- Additive: `RejectReason::automatic` (a flag or round spawn named in `spawn`) and `RejectReason::already_spawned`; `State::Dm.spawns` (`SpawnView`: id, `when`, `placed`), never in a player view. `unknown_spawn` now carries the scene's spawn ids in `hint.known_ids`, for the DM only. `spawned` is documented as DM only.
- Docs only: `Spawn` (the command) and `SpawnWhen::Flag` say when the creatures arrive and which fight they join.
- New fixture `spawn.jsonl` (seed 2): Bren fails the interrogation, so `boss_warned` is set; `spawn` is refused for an unknown id (with the DM's and a player's error) and for both automatic spawns; the cellar fight starts with `goblin_3` arriving into it; the DM's reserve is refused mid-fight with `not_implemented`, then placed after the fight, then refused as already spawned. Every fixture with a DM state now shows `spawns`. `not_implemented.jsonl` swaps its `spawn` line for a `submit` with a `point`. The visibility scan also refuses `spawns` in any player view.

## 1.0.0-dev.12 (2026-10-18)
- Surprise is served (API-12, Milestone 3 spec §7 step 8; protocol.md §4.4). When an encounter's surprise flag is set, `start_combat` starts the fight, and every participant on the rule's `surprised` side rolls initiative with Disadvantage (core #5, pinned by table #30). It used to answer `not_implemented`. The DM's `initiative` rolls name the reason in `advantage_sources`. Docs only, no wire type change: `StartCombat` now says this.
- A player viewer no longer gets a generic `start_combat` refusal message, since a surprise is no longer refused.
- Fixture `encounter.jsonl`: the surprised yard fight now starts, with both goblins rolling initiative on 2d20 keeping the lower. `en-6p` is now Bren's `events` read of the same start, so it shows the player view of those rolls.

## 1.0.0-dev.11 (2026-10-17)
- `short_rest` is served (API-3, ENG-4, Milestone 3 spec §7 step 6; protocol.md §4.5). It works in explore mode only (`wrong_mode` in combat) and needs every participant at 1 Hit Point or more (`rejected`/`condition_prevents`). Each participant spends its declared Hit Point Dice, largest first, and each die logs a `healing` roll, `healed` and `hit_points`; then short-rest resources recharge and `rest` is logged. A count above the dice left answers `rejected`/`insufficient_resource`. A refused rest changes nothing. Docs only, no wire type change: `ShortRest`, `HitDiceSpend`, `CommandResult::ShortRest`, `Sheet.hit_dice`, `RejectReason::insufficient_resource` and `rest` now say this.
- `Sheet.hit_dice` is filled from the engine's Hit Point Dice pool (core #3, pinned by table #28).
- Fixture `rest.jsonl` (seed 7): a rest refused in combat, the duel won with Action Surge spent, five refused rests, then one Hit Point Die spent and Action Surge recharged, shown on the sheet before and after. `sheet.jsonl` now shows Bren's Hit Point Dice; `not_implemented.jsonl` loses its `short_rest` line.

## 1.0.0-dev.10 (2026-10-17)
- Encounters are served (API-9, API-22, Milestone 3 spec §7 step 7; protocol.md §4.4). `end_combat` ends a running fight early: `surrender` only while the encounter's surrender condition holds (decision D5), `scenario` only when the encounter lists it in `end_reasons`. A surrender turns the encounter's still-conscious surrendering creatures `neutral`, and they and the winners stop being enemies in the engine; they stay in the scene. A condition never holds while none of its creatures is in the scene, and an absent leader is not down. A player viewer's refusal messages, the surprise refusal included, don't name the encounter or its rules. `fled` answers `not_implemented` (MON-6), and so does an encounter whose surprise flag is set (U5, API-12).
- **Breaking:** `start_combat{participants, surprised}` becomes `start_combat{encounter_id}` (decision D4): participants, surprise, surrender and early ends come from the scene file. Migration: declare the fight under `encounters` in the scene file and pass its id; `duel.json` declares encounter `duel`.
- Additive: `ErrorCode::unknown_encounter` (with the scene's encounter ids in `hint.known_ids`, DM only) and `ErrorCode::surrender_not_available` (not retryable); `RejectReason::condition_not_met` for `end_combat{scenario}` on an encounter that does not allow it.
- Additive: event `surrendered{handles}`, public; `combat_over.reason` now also reads `surrender` or `scenario`.
- Additive: `State::Dm.encounters` (`EncounterView`: id, `running`, `surrender_available`), never in a player view.
- Fixture `encounter.jsonl` (seeds 3 and 4): a surprise refused (and the same refusal as a player sees it), the refused early ends, a surrender once one goblin is down, the surrendered goblin carried into the next scene, and a scenario end. Every fixture with a DM state now shows `encounters`; `not_implemented.jsonl` loses its `surprised` line; `session.jsonl` asks for an unknown encounter instead of a lone or unknown participant. The visibility scan also refuses `encounters` and `surrender_available` in any player view.

## 1.0.0-dev.9 (2026-10-17)
- `request_check` is served in explore mode (API-2, CHK-1, CHK-2, CHK-5, Milestone 3 spec §7 step 5; protocol.md §4.3). Scenario checks roll the scene's skill check or saving throw against its DC and run its consequences: flags, hazards (a saving throw for the same creature) and damage. Each scenario check is rolled at most once per scene. Ladder checks take a skill and a DC of 5, 10, 15, 20, 25 or 30. In combat, and for a ladder check without a skill or with another ability than the skill's, it answers `not_implemented`.
- **Breaking:** `request_check.advantage` and the `AdvantageGrant` type are removed (decision D2): Advantage comes only from what the engine tracks. Migration: drop the field; a reason the DM would have given becomes Help once CHK-4 lands.
- **Breaking:** the `group_check` command and `CommandResult::GroupCheck` are removed (decision D1; SRD 5.2.1 has no group check). Migration: the DM picks one creature and calls `request_check`.
- Additive: events `flag_set{flag}` and `hazard_triggered{hazard_id, actor}`, both DM only; `check_resolved` is now documented as DM only, since `check_id` is scenario data.
- Additive: `RollView::Full.advantage_sources`, the reasons behind a roll's Advantage or Disadvantage, omitted when empty and never in the `player` view.
- Additive: `RejectReason::already_attempted`; `ErrorHint.known_ids` is also filled with the scene's check ids after `unknown_check`, for the DM only.
- Additive: `State::Dm.flags` (session flags, sorted) and `State::Dm.checks` (`CheckView`: id, test, DC, whether it was rolled in this scene).
- Scene files: damage dice must use a die the engine rolls (d4, d6, d8, d10, d12, d20, d100); others answer `bad_scene`.
- Fixtures `checks.jsonl` and `hazard.jsonl`; every fixture with a DM state now shows `flags` and `checks`; `not_implemented.jsonl` loses its `request_check` and `group_check` lines. The visibility scan also refuses `flags`, `checks`, `known_ids`, `advantage_sources` and the scenario event kinds in any player view.

## 1.0.0-dev.8 (2026-10-17)
- Docs only, no wire type change: `get_sheet` is served (API-19, Milestone 3 spec §7 step 4). The owner and the DM get the `Sheet`; any other creature viewer gets `not_visible`; an unknown actor gets `unknown_creature`. It is read-only: it rolls nothing, logs nothing, and leaves the seeded dice where they were (protocol.md §4.2).
- `Sheet` field docs now say what the engine fills in: bonuses are the flat part the engine adds to the d20 (dice such as Bless left out); `skills` are alphabetical; `resources` leave out per-turn action economy and use ids like `fighter.second_wind`; `features` lists feats, then actions and lasting effects that class, species and background grant; `hit_dice` stays empty until the engine has a Hit Point Dice pool (ENG-4); `conditions` and `exhaustion` stay empty and 0 as in state.
- Fixture `sheet.jsonl`; `not_implemented.jsonl` loses its `get_sheet` line.

## 1.0.0-dev.7 (2026-10-17)
- `move` is served (API-7, MAP-1, Milestone 3 spec §7 step 3): to an anchor, a point, or within 5 ft of a creature. Free in explore mode; in combat it needs the action prompt, the whole route must fit in the movement left, and an opportunity attack stops the mover (protocol.md §4.1). Each move logs a public `moved` event.
- Additive: `State::Dm.anchors` (`AnchorView`: id, name, position) and `State::Player.anchors` (`AnchorObserved`: the same plus `distance_ft` from the viewer).
- Additive: `RejectReason::no_path`; `ErrorHint.known_ids`, filled with the scene's anchor ids after `unknown_anchor` for the DM only.
- Fixture `explore.jsonl`; every fixture with a state now shows `anchors`. `not_implemented.jsonl` loses its `move` line.

## 1.0.0-dev.6 (2026-10-17)
- Docs only, no wire type change: `load_scene{party}` is served (API-5, Milestone 3 spec §7 step 2). The session keeps one engine across scenes; carried creatures keep HP, resources and conditions and are placed at `party_start` (the last anchor takes any extra); every other creature of the previous scene leaves (protocol.md §2). New refusals: `bad_request` for a party listed twice, a party given to a scene with no `party_start`, or no party for a scene that places no creature of its own; `unknown_creature` for a handle not in the current scene; `bad_scene` for a handle both carried and defined by the scene. Fixture `carry.jsonl`.
- Behaviour change, breaking while pre-release: `load_scene` during a fight answers `wrong_mode` instead of abandoning the fight, so every `combat_started` has its `combat_over`. Migration: end the fight first (a side down, or `end_combat` once API-9 serves it).
- Scene flags are not served yet: nothing can set one until checks land (step 5), so they come with that step.
- Test scene `m3_s3_yard`: the woodpile and mill door anchors moved next to the gate, since nobody can `move` yet.

## 1.0.0-dev.5 (2026-10-17)
- The scene file joins the contract (API-21, Milestone 3 spec §4.1): module `scene.rs` with `SceneFile`, `Anchor`, `SceneCreature`, `Control`, `Placement`, `ScenarioCheck`, `CheckTest`, `Hazard`, `HazardSave`, `Consequence`, `Encounter`, `Surprise`, `SurrenderCondition`, `SurrenderTrigger`, `Spawn`, `SpawnWhen`, `SpawnUnless`; its own schema `generated/nat20-scene.schema.json` and TS module (`scene` namespace in the engine client). No wire type changes.
- `hello.schema_sha256` now covers the wire schema followed by the scene schema (protocol.md §8).
- Scene files, breaking for scene authors (nothing on the wire): a creature's `position` becomes `at: {kind:"anchor", anchor} | {kind:"point", point}`. The engine now checks a scene's cross-references and answers `bad_scene` on a broken one (protocol.md §2.1). Migration: `duel.json` moved to `at`; fixture `scene.jsonl` loads the `m3_trail` test scenes.
- Docs only: `PointFt.y_ft` is north-south and `z_ft` is up, as documented; the engine now places and reports them that way (it used to pass `y_ft` to the core's vertical axis).

## 1.0.0-dev.4 (2026-10-17)
- Docs only, no wire change: `new_session.seed` is honoured (API-11, core upstream item U2). An explicit seed no longer answers `not_implemented`; an omitted seed is picked by the engine and logged, and is no longer `0`. `0` is now an ordinary seed, not "unseeded". The same seed and request stream replay byte-identical responses (protocol.md §2, fixture `duel.jsonl`, the Milestone 1 duel replayed with seed 1).

## 1.0.0-dev.3 (2026-10-16)
- Error code `bad_scene`: the scene file, or a pregen or stat block it names, is missing or invalid (CON-3, the server port).
- Docs only: `awaiting: combat_over` is reported until a command changes the session (`load_scene`, `start_combat`, or an explore command that acts); read-only and rejected commands keep reporting it. `end_combat`, `legal_actions`, `submit`, `react` and `end_turn` answer `wrong_mode` outside combat, before any prompt check (protocol.md §2, §3). Error responses carry the events a refused command still logged (§1).
- Docs only: in the `full` roll view, `against` is required for attack, save, death save and check rolls, and `dc_source` for every DC but a death save's (protocol.md §6). Enforced by the engine's tests, since a per-kind requirement can't be expressed on the shared `RollView` without reshaping it.

## 1.0.0-dev.2 (2026-10-16)
- All v1 commands from the review draft (CON-2): `new_session`, `load_scene`, `get_state`, `get_sheet`, `legal_actions`, `submit`, `react`, `end_turn`, `move`, `request_check`, `group_check`, `short_rest`, `start_combat`, `end_combat`, `spawn`, `events`, each with a typed result.
- Views: `State` (`dm` or `player`), `CreatureFull`, `CreatureObserved` (no HP or AC field), `Sheet`, `ActionOption`, `Awaiting` with `prompt_id`.
- Events: `Event` with `seq`, `visibility` and 19 kinds; `RollView` (`full` for the DM, `player` for players); `hit_points` replaces `hp_after`.
- Errors: `not_implemented` code and `hint` (`legal_option_ids`, `awaiting`).
- Envelope, breaking while pre-release: `viewer` is required on every request; `Response` always carries `events`, `awaiting` and `log_head`.
- Lifecycle: combat that ends by itself (a side is down) returns the scene to explore mode. `awaiting: combat_over` is reported until the next command and needs no `end_combat` (protocol.md §2).
- Deviations from the review draft are listed at the top of `contract/protocol.md`.

## 1.0.0-dev.1 (2026-10-16)
- Envelope: `Request { v, id, cmd }`, `Response { v, id, ok, result, error }`; `result` is tagged by the same `cmd` as the request.
- Command `hello` returning `protocol`, `version`, `engine_rev`, `schema_sha256`.
- Error model: `ErrorCode` (15 codes) and `RejectReason` (10 reasons) from the v1 draft.
- Request ids are idempotent: a repeated id returns the stored response (last 256 ids).
