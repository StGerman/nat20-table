# 0182. A place goes out as plain solids, and the app draws them

- **Status:** Proposed
- **Date:** 2027-01-01
- **Decided by:** Claude, under the design Stas started on 2027-01-01 ("Who's where", app #191 and #195); the shape of the data is for him to overrule

## Context

"Who's where" becomes a place seen from the side, in all fifteen places before v1. The spike on Stas's iPhone (CON-158) picked our own small Metal renderer over RealityKit: 120 frames a second, open in 0.03 s, 45 MB. What the spike drew was typed into its code. The app needs each place as data, and the seat wire carries only painted plans.

The engine and the tokens are measured in feet in the place's own frame, and the 42 props of the place records already have an outline and a height.

## Options

### A. Plain solids in feet, with painted skins (chosen)
Four shapes (house, line, box, board), one baked picture of the ground, skins by name.
- Pro: a solid and a token are measured alike, so nobody stands in a wall, and the load can check it with no picture at all.
- Pro: written by us as text, read in a diff; a place costs its data and a few shared pictures.
- Pro: the same solids can give the engine its walls later.
- Con: nothing round or organic but by a cut-out; a new shape is a change of the wire and of the app.

### B. A finished 3D file per place (USDZ or glTF)
- Pro: any shape.
- Con: our renderer would have to read the format; the load can't check where things stand; each place is made by hand in a 3D editor.

### C. The model ships inside the app, the wire names the place
- Pro: no new wire, nothing sent.
- Con: a new quest's place waits for an app release, and the writers' place records and the app's would drift apart, as the painted plans did (the yard's wheel lies about 20 ft south of its record).

### How it is sent: in the place (chosen), or as a file the app fetches
In the place it is typed, checked by the wire's hash and read by both sides' tests. It costs about 4 KB on each `situation`, which is 2 to 8 KB today. A file fetched by its path would be sent once, with its own version and no place in the schema.

## Decision

A, sent in `SeatPlace.model`. The anchors a solid stands for stay in the record: the wire says only what is seen. Beside it goes `SeatPlace.hour`, since the light needs more than day or night, and `daylight` keeps its meaning for the picture and the plan. A scene may state its hour for a run with no world clock, such as *The Silent Mill*.

## Consequences

- A place record reads an optional `model`, and then needs no painted plans. The load refuses a solid that leaves the frame, stands on another anchor's point (a door may lie up to 2 ft inside its wall) or names an anchor that is not there.
- A world's skins are listed once, in `places/skins/skins.json`, and shared by its places.
- The seat wire's hash changes, so the app, the menu app and the table move together (rows CON-159 to CON-161, MAP-100 to MAP-104).
- No rule reads the model: nothing says a wall stops a blow until the engine knows it.

## Revisit when

- A place needs a shape the four can't say, and a cut-out won't do.
- A page opens or resumes slowly and the model's share of the `situation` events is why: then it becomes a file fetched once.
- The engine gets walls: it should read these solids and not a second set.

## Sources

- nat20-app `docs/who-is-where-design.md` §5, §7; app #191, app #195.
- Task `tasks/whos-where-model/CON-158.md` for the spike's numbers.
