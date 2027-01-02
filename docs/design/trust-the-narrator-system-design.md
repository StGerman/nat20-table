# Trust the Narrator: system design

- **Status:** In force. Stas asked for it together with the build, in the project thread on 2027-01-02, Jerusalem ("Можешь переходить к /system-design и имплементации").
- **What it builds:** the rules R1 to R9, I1 to I5, F1 to F8 and B1 to B4 of [`trust-the-narrator-design.md`](trust-the-narrator-design.md), accepted the same night with decision [0182](../decisions/0182-the-narrator-decides-and-the-engine-keeps-the-facts.md). Where the two disagree, that one wins.
- **Read against:** main 9e55f2b0, core 7d2b7974.

## 1. Requirements

- The Narrator decides, the engine keeps what is true (decision 0182). Each new freedom is one call, and each call is checked against the engine's own record and never against the Narrator's word.
- One game is one process with one human, so there is no load to plan for. What counts is the time of a wake: nothing here adds a model call, except the one question to the human in F5.
- A caravan (a session with a campaign) plays as today, to the byte of its fixtures.
- An exact save replays the engine's log, so every new thing the engine does comes from a logged request and its seed. A scene save carries what a new session can't know.
- Nothing new reaches a player's view.

## 2. Who owns what

```
Narrator's tools          nat20-table: may this be called now? does the human agree?
   |  load_scene, carry_scene, request_check, stand_down, end_combat, place_creature
   v
session.rs                scenes as left, who came along, deeds, spent rolls
   |
   v
adapter/game              creatures, the fight, the roll
   |
   v
nat20_core                rules: an action spent on a check, the encounter budget
```

- **Core** gains two rules of the SRD and nothing of ours.
- **The engine server** refuses what is not true: a fact that is not there, a creature over the budget, a second try.
- **The table** holds what is about the people playing: who is asked, and in which order a pack's scenes may come.

## 3. A scene as it was left (R2, R3, R8)

### 3.1 The record

```rust
/// A scene as the party left it. DM only.
struct LeftScene {
    scene_id: String,
    creatures: Vec<LeftCreature>, // everyone who stayed, the dead too
    ground: Vec<LeftItem>,        // item, handle, point
    checks: Vec<String>,          // rolled
    fights: Vec<String>,          // fought
    spawns: Vec<String>,          // placed
}
struct LeftCreature {
    placed: SceneCreature,        // as a scene file says it: side, place, bound, npc
    hp: Option<u32>, injury: Option<Injury>,
    life: LeftLife,               // up, knocked out, down, dead
    equipment: Vec<PregenItem>, coins: Coins, // all it has now, in place of its block's
    yielded: bool,
    xp_paid: u32,                 // Experience Points it has already given
    character: Option<RosterCharacter>, // for one built from a pregen
}
```

The session keeps one per scene id and overwrites it each time the party leaves. A load of a scene with a record takes the place, the checks, the fights and the endings from the file and everything that can change from the record. `load_scene`'s result says `again: true`: only the table needs it, and an event would change the seat wire. Which variant of `stands` the scene has is not rolled again, and the table remembers it (AGT-220).

### 3.2 Why written down and not kept alive

| | Written down | Left standing in the engine, off the map |
| --- | --- | --- |
| Keeps | what the record lists | everything |
| A scene save | carries the same record | needs the record anyway |
| Cost | each new kind of state must be added | every rule that looks at all creatures (blows of opportunity, areas, walking around somebody) must learn who is not here |

Written down. What it loses are effects that outlast ten minutes on somebody left behind. Ten minutes pass on the way, and nothing at level 1 to 3 that we have lasts longer except a tie, an injury and an illness, which are in the record. A test lists the effects of a full scene before and after, so a new one that is lost is seen.

### 3.3 Who is where

- Who went with the party is not in the record of the scene they left, and is in the record of the one where they stayed.
- A person two scenes place (Osric on the green and on the green after) stands in both, with the same wounds, as the pack's text has it. If one record has that person tied, given up or down, the others leave them out. The dead are left out by their deed, as today.
- A person the Narrator brings from another scene (R4) goes home when the party leaves, unless they are tied, down or dead there. So nothing has to remember that they are away. `place_creature` refuses a person whose record says dead or tied.
- A night heals the people in the records as it heals those the session remembers by name (API-126).

### 3.4 Who came along (R8)

- A scene file gains `on_load_with`: the person who must have come for its `on_load` to be written. A creature gains `with`, the same for its being placed.
- Who came is who the load's `party` names, or `resume.came_to` in a session that goes on from a scene save.
- Only one scene uses it today, the Mill's last. Its file changes in MAP-105's lock PR, so nobody is saved by going home without her from that day on, and not from the rewrite.

### 3.5 The save

`save_roster` answers with `scenes` and `came_to` beside the roster, and the scene save keeps them as it is given them; `resume` takes both back. Both are optional, so a save of today opens, with no scene to come back to. `SCENE_FORMAT` stays.

## 4. The road and the end (R1, R4 to R7, R9)

- `played_refusal` goes: in a pack with a campaign the Narrator has no `load_scene` at all. The scene being played is refused, since the engine would start the visit over.
- `carry_scene{scene_id}` adds that scene's checks and endings to the one being played, under their own ids. Of two with one id the scene's own stays: the Mill's yard and its captured goblin share three checks, the same question asked once. The engine refuses a scene already played or carried. The table marks it played and sends the Narrator to the scene's page, which its prompt already holds, and hands over the parts a page leaves out, who is in each of its variants.
- `end_adventure{reason: finished | turned_down}`. Before the last scene, `finished` is refused once with "ask whether they are done here"; it is taken once the human has written something after that. A table nobody sits at plays to its last scene, as before (AGT-195).
- **Before a pack another one follows** (`then`), a load of its last scene is refused with the names of the scenes neither played nor carried. Both ways out are in the refusal.
- **Somebody left by mistake.** When the scene being loaded names a person in `on_load_with` who is here, alive and free, and the call does not list them, the table asks once: do they come, or do they stay? Today the next scene would place them all the same, so the slip never showed.

## 5. A check in a fight (I1 to I5)

- **Core:** `systems::d20::check_as_action(engine, entity, dc)`: it spends the action of the creature whose turn it is, and refuses when there is none. The Influence, Search and Study actions of the SRD are this.
- **`request_check`** is served in a fight for the creature whose prompt is open, with every kind of check. The open prompt is issued again with what is left of the turn.
- **The DC of `influence`** is worked out in the adapter and logged for the DM as `dc_source: rule`, since a source of its own would change the seat wire. Players see what they see of any check.
- **Attitude** is core's between the two: Hostile, Neutral (`Indifferent`) or Friendly.
- **`because`** is a field of `request_check` beside the check, so a scenario check may use a roll too. It is checked against three records: the session's rolls (a successful check of this scene, not spent), the scene's creatures, and the fight's numbers on their feet. A refusal says which of them does not hold. The name of the fact goes into `advantage_sources`.
- **Spent and failed** are kept per scene, so a scene come back to still knows that the foe was not moved.
- **The turn.** An AI player has `call_to{foe, words}` in a fight, once a turn, which hands its turn to the Narrator as the human's words do now (`say_to` is already a field of its decision). The Narrator rolls, or answers by what the foe wants, and gives the turn back. If no check was rolled, the action is still there.

## 6. One by one out of a fight (F1 to F8)

| The call | In the engine |
| --- | --- |
| `stand_down{yield}` | the foes become `neutral` and leave the fight (core's `remove_participant`); `surrendered` names them; they are captives as now |
| `stand_down{run}` | the foe is marked, and the DM's view names it. On its next turn the engine plays it, whoever's control it is under: away from its nearest enemy as far as its Speed goes, Dash, and on, through core's own walk, so blows of opportunity are core's. On its feet and clear of everybody at the end of that turn, it leaves, and `fled` names it. Held or hemmed in, it stays and tries again |
| `end_combat{truce, why}` | as the truce of today, without the quiet round |

- The fight ends by itself when no foe is left in it: with `surrender` if any of the last gave up, else with `fled`.
- **XP** is counted once, at the end, from a list the fight keeps of who left and how. F8's shares are today's.
- **Deeds** read the same list: `surrender` if one named in the rule gave up, `ran` if one got away, `agreed` after a truce with a reason, `won` only when the list is empty. The first rule that holds writes, as today, so a file decides what matters most by its order.
- **The human's word** (F5) is asked by the table before the call reaches the engine, by the question that exists for a surrender. The Narrator says when they asked for it themselves, and the table knows a check of their own character's; neither is asked again. Their yes in words goes back to the Narrator, who makes the same call again.
- A creature that runs has no way out on the map: our maps have no doors out. It goes wherever takes it farthest from its nearest enemy. What the table sees is a token that goes for the edge and is gone.
- `why` stays in the log of requests: an event that carried it would change the seat wire, and no player may read it anyway.

## 7. Who may appear (B1 to B4)

- **Core:** the SRD's XP Budget per Character as a rule of the registry (`rules.json`), beside the levels' table.
- **The cap** counts foes on their feet, and refuses by adding the new one's XP to theirs. The refusal's message names the highest Challenge Rating and the XP that still fit. Only a creature the pack doesn't name is measured: the table says so with `capped`, since the engine doesn't read the pack. A neutral one is held to the Challenge Rating alone, so that a hall full of foes still has room for a servant.
- **`bestiary`** is a read of the registry, without our own stories' creatures, asked once per session by the table and put into the Narrator's tool as a list with Challenge Ratings. That is about 153 short names. It sits in the part of the prompt that never changes, so it is cached.
- **A made-up person** is an id the table makes from the name, kept in the story's part of the save with the name's forms. "People" reads the pack's people and then these, once the human has heard the name. One who stands here already is named with `becomes`, in the table alone.

## 8. What can go wrong, and what then

| Fault | Then |
| --- | --- |
| A record doesn't fit its scene file any more (the pack changed between two days) | The scene loads from the file, and the result has no `again`. The story goes on |
| A creature's place is taken or off the ground | The nearest free space, as for a party |
| The foe that runs has no way | It stays, and its turn ends like any other. The Narrator hears it |
| The Narrator names a fact that is not there | Refused with what does hold; a retry like the others |
| The last foe gives up during the human's turn | The prompt closes as it does when the last foe falls |

What is watched in a run: Dina already reads `surrendered`, `fled` and who is in a scene. `why` and `because` go into her digest.

## 9. Order

As in the design, §10. Each row is one PR, and a contract change is merged alone.

| | PR | Needs |
| --- | --- | --- |
| a | AGT-219, then MAP-105 (studio) and its lock | |
| b | API-128: §3 | |
| c | API-129, AGT-220: §4 | b |
| d | ENG-111 and ENG-112 in core, and one pin for both | |
| e | API-130, AGT-221: §5 | d |
| f | API-131, AGT-222, MAP-106: §6 | |
| g | API-132, AGT-223: §7 | d |
| h | MAP-107, AGT-224, the exit rows | all |

## 10. When to look again

- **Parties above level 4.** Effects of eight hours on somebody left behind begin to matter: add them to the record then (§3.2).
- **The world run** ("design B"). Records by scene id are not places in a world; it will want them by place, with time.
- **More than one human.** F5 asks one person.
