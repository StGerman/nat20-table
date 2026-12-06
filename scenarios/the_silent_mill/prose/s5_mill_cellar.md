# Scene 5: the mill cellar

**Read aloud.** The stairs come down into a low stone cellar lit by a single lantern. Grain bins line the walls, and at the far end an old millstone lies flat on a stone plinth. A girl in a flour-white apron is tied to it by the wrists, a hand quern at her knees; she jerks at the rope when she sees you. Beside her, a goblin in a dented iron cap and a cloak of patched sheepskins steps back behind the millstone, one hand on his blade, and grins with green teeth. Two goblins with bows stand either side of the stone, and a third by a low door in the far wall; two wolves on the floor in front of the stone come up onto their feet. "Ah," he says. "The village sends heroes. Good. Heroes carry money."

**What the characters can notice**

- The boss is Gritch. Two wolves crouch on the floor in front of the millstone, two goblins with bows stand either side of it, and another waits by the back door to the millrace.
- Wenna is tied, frightened and furious. She screams a warning when she sees something coming at the party.
- The grain bins are chest-high and solid oak: something to put between you and a bow.
- The stair is narrow: one at a time on it, and whoever holds its foot holds the way down.
- A wooden grain chute comes down from the floor above; something in it is scratching. If no rats come, it keeps scratching and stays shut: nothing in it can be reached.

**Who is here**

- Gritch (`gritch`, a `goblin_boss`) beside the millstone (`millstone`).
- Three goblin warriors (`goblin_warrior`): one on each side of the millstone, one at the back door (`back_door`).
- Two wolves (`wolf`) in front of the millstone.
- Wenna Thorne (`wenna_thorne`), tied to the millstone; not a creature in the engine.
- If `boss_warned` is set, a fourth goblin warrior waits at the back door too (`extra_warrior`); the engine places it when the fight starts.
- When the fight reaches its third round, two giant rats (`giant_rat`) pour out of the grain chute (`grain_chute`), unless a party member is already Bloodied or down by then (`chute_rats`); the engine decides and places them.

**Running it**

- **The fight asks:** Gritch at the stone, or the teeth between you and the girl?
- **If the party falls:** Gritch keeps Wenna at the quern, and Wendford's grain goes up to the hills in goblin sacks.
- If Snitt talked (`knows_cellar_layout`), the party knows Gritch's name, the back door and the rats in the chute before they see them. If `boss_warned` is set, the grinding has stopped, and Gritch is already facing the stairs.
- Start `cellar_fight` when the party reaches the foot of the stairs, or at once if anyone attacks from them. Nobody is surprised. If the party talks from the stair, Gritch answers once; at a second stall the bows come up, and the fight starts with the party on the stair.
- Gritch taunts and gives orders in Goblin; the engine moves the wolves and picks whom they bite: once it has, tell it as his orders, and a wolf that comes up a held stair as one he sent. Gritch fights to the end. So do his goblins. Nothing here surrenders or flees.
- Nothing in the fight can hurt Wenna. A character beside her can cut her rope with their action; freed, she drops behind the stone and shouts what she sees. Otherwise they untie her when the fight ends with the party standing.
- Wenna will not leave with the sluice down: if it is still down, she goes for the race herself, rope burns and all, unless someone gets there first.
- The scene ends when the fight is over with the party standing and the party leaves with Wenna, on to `s6_wrap_up`. She tells them on the way that she dropped the sluice gate herself, and that she heard Gritch talk of tribute for "the Hollow King".
- The scene ends when the whole party is down: no next scene; tell the loss line, and the quest ends.
