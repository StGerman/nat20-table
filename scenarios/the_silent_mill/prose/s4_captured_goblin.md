# Scene 4: the captured goblin

**Read aloud.** Inside the mill door is a long storeroom, dim and white with dust. Sacks are slit open and grain is trodden into the boards. Flour barrels stand by a cold hearth. Near it is a hatch in the floor, bolted from below, and at the far end a stair goes down into the dark. From below comes a slow grinding, stone on stone, and a girl's voice saying something sharp.

If the party has a prisoner, add: "At the sound from below, your goblin digs in its heels at the sill."

**What the characters can notice**

- The grinding is a hand quern, not the great stones: someone below is being made to work.
- A post by the hearth, with a coil of rope on it.
- Goblin bedding of sacking and straw: more goblins have slept here than were in the yard.
- The hatch is close by the post, and the grinding comes up through its boards plainly.

**Who is here**

- Snitt (`snitt`), if the party brought him from the yard: their prisoner, hands bound.

**Running it**

- If the party has a prisoner, run the interrogation with Snitt (`prose/npcs/snitt.md`). Threatening him is `interrogate_intimidation`; bargaining or promising mercy is `interrogate_persuasion`. Ask for one check, by the character doing the talking.
- On a success the engine sets `knows_cellar_layout`: Snitt gives up the boss's name, Gritch, that the girl is alive and tied at the millstone, how many are below, and that there is a back door to the millrace and rats in the grain chute. And, as the band's haggler: "The girl? He'll give you the girl. It's the grain he's afraid to go home without."
- A success on `interrogate_persuasion` is Snitt talked round with a promise to let him go: the engine writes `promised_snitt_his_freedom`. Whatever the party does with him after, the promise was made.
- On a failure the engine sets `boss_warned`: Snitt shrieks a warning through the hatch before anyone can stop him, and the grinding stops. Gritch calls in a fourth goblin from the millrace, and it waits at the back door in Scene 5.
- Without a prisoner, the party searches the storeroom and finds the bedding, the hatch and the stair; nobody is warned.
- Anyone who calls down the stair or through the hatch is heard: Wenna shouts back, and the grinding stops. Remember that the cellar is warned.
- If the party holds the top of the stair and waits, the wolves come up it, one at a time: go on to `s5_mill_cellar` and start its fight with the party on the stair.
- Offer a short rest here. The grinding below goes on; Gritch doesn't come up.
- The scene ends when the party goes down the stair, on to `s5_mill_cellar`, knowing what waits below or with the cellar warned. Snitt stays where the party leaves him.
