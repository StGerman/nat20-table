# 0119. The human makes their own hero and plays a prologue to the Mill

- **Status:** Proposed
- **Date:** 2026-12-10
- **Decided by:** Stas, in the thread, 2026-12-10 17:29Z to 22:22Z; on merge. He asked in the thread "Design character creation and a prologue to level 3", 2026-12-10 17:01Z: «А давай подумаем над созданием персонажа и онбордингом-обучением, что-то типа кампейна до мельницы, где мы прокачаем героя до третьего уровня.»

## Context

Character creation is out of scope (demo scope §5, living-world scope §4). Level-up 2 → 3, long rests and the roster have been in since Milestone 9; core has level 3 for the four classes, one subclass each. Core has four working classes, Human and Dragonborn, and one working background (Soldier). SRD 5.2.1 puts level 2 at 300 XP and level 3 at 900; the engine awards XP only for fights, and a party of four would need about 72 Goblin Warriors to reach level 3. Design: `docs/design/creation-and-prologue-design.md`.

## Options

### A. Keep pregens; no creation, no prologue
- Pro: nothing to build; the Mill stays tuned for level 2.
- Con: the human never owns a hero; a first-timer meets four strangers and the rules at once in Scene 1.

### B. Full SRD creation (species, background, class, scores, skills, gear)
- Pro: the D&D a veteran expects.
- Con: fails Vera at the first number; most species and three backgrounds need fork work touching out-of-scope rules (vision, stealth).

### C. Six plain questions in a clerk's arrivals book, then a three-stop prologue from Saltmouth Firth to Wendford green, level 1 to 2, with story XP (recommended)
- Pro: the player owns the hero in six answers, each with a pencilled-in pick (thirteen species lines, four trades, twelve origins, or own words); what the hero is good at is the player's boast, granted and priced by the clerk, the rest the class template's; the hero starts alone and meets the company by the roles it lacks, so the Mill always gets a balanced four at the level it was written for; fits 0116 (`characters/<id>/`).
- Con: three core PRs (seven species, two feats) and four species of our own built from SRD stat blocks (goblin, kobold, hobgoblin, satyr), exceptions to "SRD is the world" that Stas asked for, three of them stronger than the SRD's nine; one contract change (story XP on a quest's end); content for three stops, a lore clause and lines in the Mill; vision comes into scope as its own core and contract work (light, Darkvision, Blinded), Stealth stays out; the table side waits for the Rust cutover (0118).

## Decision

C, on Stas's answers in the thread on 2026-12-10 (17:29Z to 18:33Z): the nine SRD species and a batch of origins; the hero alone first and companions by the missing role, the one who shares the hero's trade having left this autumn; story XP at a quest's end; level 1 to 2 in the prologue and level 3 at the Mill's end; vision into scope, with Darkness by the SRD as written (18:19Z); the goblin kept as our own species from SRD pieces, and the kobold, the hobgoblin and the satyr added the same way as peoples whose "where from" is a hook like the Hollow King (18:33Z); the company writes its own paper, for every contract (18:09Z); the newcomer's sleeve stays bare; the hot origins stay; Alert and Magic Initiate; every new player plays the prologue unless they choose the ready-made hero; silhouettes before portraits. Accepted on merge. Round 7 (19:12Z): the kobolds bow to every dragonborn; the satyrs' country is "Behind the Door"; the kobolds' caves and night crews; two bible rules on peoples' origins and creature kinds; the clerk looks up once; no made people and no risen one for now; the hero's description is written by the clerk and the face drawn by the tower's boy, the drawing itself being a task of its own on the image model of the OpenAI subscription. The last four questions went to him as decision cards (19:19Z to 19:21Z): all three remaining hooks are in; the three peoples' traits stand as the SRD words them; the clerk's book shows five species lines and a fold for the other eight; the face and description are the bearer's description and the boy's drawing. Zoya's read of the description step raised a gate between Saltmouth's old quay and the town, where the watchman holds up the drawn sheets; he took it on a card (19:40Z). Round 8 (19:50Z, 19:54Z): he rejected the fixed class template; the player says what the hero is good at and the clerk grants it to the letter and writes its price under it, "like a deal with the devil" (design §4.6), within the choices SRD 5.2.1 leaves open (the Standard Array's placement, the background's bonus, two skills) and as loose ends in the story. On a card (19:59Z) he kept the prices to the SRD's open choices: no flaw of our own with an effect in the rules. In round 9 (20:03Z) he answered that in words: one line may be struck after the reading, the player may object freely and the clerk answers harsher, and the clerk is a trickster in character, with Anansi as his reference in the design and in his prompt (card, 21:34Z), though never his name in the world and never with a web, which is the Arachas cult's sign (design §4.7). Lev then read the mechanic on his ask (20:04Z) and found that most of the prices never reach the player before level 3 and that one route pays nothing; the design's §8 holds his five questions on cards (one price per boast or two, what the strike undoes, what arguing costs, how the hobgoblin and the satyr are held down, loose ends with no reader). In round 10 (20:48Z, 20:50Z) he withdrew all of that: creation is a funny game of "Yes, but" about how the hero looks, smells, sounds and is written down, not a table of prices and not "boasting"; the hobgoblin and the satyr stay as the SRD words them with nothing held down; the "buts" land in the Description of the bearer, which the Narrator already reads (design §4.8). At 21:50Z he took fourteen lines (eight of the thread's, six from his own session with another model), widened the clerk's knowledge to all of Wend, and gave the clerk, by name and alone, leave to add anything to the map and the lore. By 22:15Z he had set the clerk's English word for a claim ("Just as you say.", not "Granted"), cut every explanation of the rules and the pencil from the clerk's mouth, given him fingerless black gloves in place of the rubber finger-stall, and struck the scar and the goose, which leaves thirteen lines. Open with him: whether a "but" may move the hero's best score. At 22:22Z he asked for the design as final rules in place of the round-by-round log; the section numbers cited in this paragraph are those of the design before that rewrite (commit `d3fa7a9`), and the rules in force are the design's §4 with its §9 for what is open or not yet his word.

## Consequences

If C: a new scope doc brings creation and level 1 → 2 into scope, the demo scope stays frozen; rows E1 to E17 of design §7, priced by Yan; the lore gains "until this autumn"; 0116 q8 (how a stranger joins the Undersigned) is answered by the prologue.

## Revisit when

Players ask for species or backgrounds core lacks, or image generation at the table makes a made hero's face possible.

## Sources

Design `docs/design/creation-and-prologue-design.md`; Vera and Zoya pages quoted in the PR.
