# Scene 3: the mill yard

**Read aloud.** The mill gate stands open on a cobbled yard: a woodpile, a kennel with its chain run out and no dog on it, a stone trough, and the great wheel hanging still in its race, dripping. The mill door is ajar. Wenna came up this lane two days ago to run that wheel, and nobody in Wendford has seen her since. Then what you took for a heap of sacks by the kennel gets up: a wolf, hackles raised, head low, and two more behind it. On top of the woodpile two goblins come up onto their knees, and one shouts; from the mill doorway, two more answer.

If `party_ambushes` is set, replace everything from "Then what you took" with: "By the kennel lies what looks like a heap of grey sacks. Nobody has seen you yet. A goblin on the woodpile is picking its green teeth with a knife."

If this scene follows `s5_mill_cellar`, read this instead of all of the above: Daylight, and the smell of wet wood. The fight below carried up through the boards, and the yard's band has turned to the mill door: three wolves up by the kennel, two goblins crouched behind the woodpile with arrows on the string, two more either side of the door. The sluice gate hangs above the still wheel. Wenna pulls at your sleeve toward it: "I dropped it. It has to go up, or the wheel stays dead and the village thinks I am too."

**What the characters can notice**

- Goblins at the woodpile and the mill door, wolves at the kennel. Green-stained teeth: the Nettle Tooth band.
- The woodpile is stacked higher than a man, and its top is trampled flat.
- The stone trough is waist-high and full of water: a body can crouch behind it.
- The sluice gate above the wheel is down, let down neatly, its chain hooked, nothing broken. That is why the wheel is still: someone who knew the mill stopped it.
- No sign of Wenna in the yard.

**Who is here**

- Four goblin warriors (`goblin_warrior`): two at the woodpile (`woodpile`), two at the mill door (`mill_door`).
- Three wolves (`wolf`) at the kennel (`kennel`).

**Running it**

- **The fight asks:** the archers on the woodpile, or the wolves at your throat?
- **If the party falls:** the Nettle Tooth keep the mill, its grain and Wenna, and Wendford goes on listening for a wheel that does not turn.
- Start `yard_fight` as soon as anyone attacks, or as soon as the goblins see the party. If `party_ambushes` is set (the scouting on the road succeeded), start it when the party acts: the goblins and wolves are the surprised side. The party is never the surprised side. With the ambush, say its cause aloud on the party's first strike: the goblin on the woodpile is still watching the lane.
- The goblins yell to each other in Goblin and shoot from the woodpile. The wolves don't wait for an order: they come in low, from both sides. Nobody runs.
- The fight can end by surrender when at most one of the yard's goblins and wolves still stands. Only a goblin gives up: the last one can throw down its bow and its knife, flatten itself on the cobbles with its hands open, and beg in a few broken words the party understands. End the fight by surrender only if the party accepts it, and only then is that goblin Snitt (`snitt`); a goblin killed after begging stays nameless. A wolf never gives up: never offer a wolf's surrender, and if the last one standing is a wolf, the fight goes on to the end.
- Before the cellar, a spared goblin can answer here. Use Snitt's one interrogation across both rooms (`prose/npcs/snitt.md`). If he asks to talk inside and the party agrees, `remember` the question and where he owes them an answer.
- The chain is within reach. When someone raises the gate, the wheel starts. `remember` who did it and when. The village already noticed the silence. Water on the blades alone tells nobody who pulled the chain.
- The scene ends when the fight is over with the party standing and the party goes in through the mill door after Wenna, on to `s4_captured_goblin`. A goblin that surrendered and was spared comes with them as their prisoner; one let go or killed is simply gone.
- **After the cellar.** Out of combat, `move` the party to the mill door (`mill_door`) if they came up the stair, or to the wheel (`mill_wheel`) if they came round by the race: then they are behind the band. Start the fight as soon as the party is in the yard. The engine decides surprise from `party_ambushes`; if it gives it, tell it as the band watching the door for them while they came round the other way. Nothing in the fight can hurt Wenna; she gets the sluice up when the fight ends with the party standing.
- **If the party falls** (after the cellar): the Nettle Tooth take Wenna back down to the quern, and the mill stays theirs.
- After the cellar, the scene ends when the fight is over with the party standing, on to `s6_wrap_up`, not `s4_captured_goblin`, and the wheel turns as they go. A goblin that surrendered and was spared is the party's to tie up, bring or let go; one killed is simply gone.
- The scene ends when the whole party is down: no next scene; tell the loss line, and the quest ends.
