---
place: mill_yard
title: The mill yard
beat: fight
target_minutes: 25
later: [snitt]
on_end:
  - when: surrender
    remember: snitt_yielded
  - when: won
    remember: yard_to_the_end
---

# Scene 3: the mill yard

**Read aloud.** The mill gate stands open on a cobbled yard: a woodpile, an empty kennel with its chain run out, a stone trough, and the great wheel hanging still in its race, dripping. The mill door is ajar. Then a wolf by the kennel lifts its head.

If `party_ambushes` is set, end it instead with: "Nobody has seen you yet. A goblin on the woodpile is picking its green teeth with a knife."

**What the characters can notice**

- Goblins at the woodpile and the mill door, wolves at the kennel. Green-stained teeth: the Nettle Tooth band.
- The sluice gate above the wheel is down. That is why the wheel is still.
- No sign of Wenna in the yard.

**Who is here**

- Four goblin warriors (`goblin_warrior`): two at the woodpile (`woodpile`), two at the mill door (`mill_door`).
- Three wolves (`wolf`) at the kennel (`kennel`).

**Running it**

- Start one fight with all of them and the whole party, as soon as anyone attacks or as soon as the goblins see the party. If `party_ambushes` is set (the scouting on the road succeeded), start it when the party acts, with the goblins and wolves surprised. The party is never the surprised side.
- The goblins yell to each other in Goblin, shoot from the woodpile and send the wolves in. They don't run.
- The fight can end by surrender when at most one of the yard's goblins and wolves still stands: name all of them in the fight's surrender. Only a goblin gives up: the last one can throw down its blade and beg in broken Common. End the fight by surrender only if the party accepts it, and only then is that goblin Snitt (`snitt`); a goblin killed after begging stays nameless. A wolf never gives up: never offer a wolf's surrender, and if the last one standing is a wolf, the fight goes on to the end.
- Before the cellar, a spared goblin can answer here: Snitt's one interrogation runs across both rooms (`prose/npcs/snitt.md`). Raising the sluice gate starts the wheel again, which the village will hear.
- The scene ends when the fight is over with the party standing and the party goes in through the mill door, on to `s4_captured_goblin`. A goblin that surrendered comes with them as their prisoner.
