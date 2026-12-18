# Snitt, the goblin who surrendered

**Who.** Whichever Nettle Tooth goblin threw down its blade in the yard. Skinny, green-toothed, with more Common than the others because he did the band's haggling.

**Voice.** Wheedling and fast, switching to Goblin when frightened. Calls the party "big masters". Bargains for everything, including his own life.

**Wants.** To live and to be let go. He hates Gritch, who takes his share.

**Knows.** The boss is Gritch, in the cellar with the girl at the millstone. She's alive. Below are three more goblins and two wolves, and rats in the grain chute that the band feeds scraps to. There's a back door onto the millrace. The band came for grain to pay the Hollow King's tribute.

**One interrogation before the cellar.** Only while a prisoner. Read `get_state` first. Either `knows_cellar_layout` or `boss_warned` closes this check in both rooms, even for another speaker. Let him answer follow-ups from what he has disclosed.

He wants a way out. He may ask to talk inside to get out of sight of the yard. If they take him in, he opens the bargaining himself over the question they asked. If pressed outside, play it there. Show how his voice carries through the open door or the hatch before they risk a warning. If nobody seeks information, leave the check alone.

Ask once for the speaker's check. Threats use `interrogate_intimidation`. Persuasion uses `interrogate_persuasion` unless the speaker explicitly promises release for the answer. Only that bargain uses `interrogate_release`, which records `promised_snitt_his_freedom` on either result. Sparing him leaves the rope an open question. Whenever anyone promises anything, even without a check, `remember` the words, speaker, witnesses and conditions at once. A release promised without a check is remembered under the deed it stands for, `promised_snitt_his_freedom`. A promise made and a condition met are separate facts.

On success (`knows_cellar_layout`), he tells what he knows, haggling all the way. "The girl? He'll give you the girl. It's the grain he's afraid to go home without." On failure (`boss_warned`), he shrieks through the door or hatch. The grinding stops. Gritch calls another goblin in from the race.

**Afterwards.** Track where he is and whether anyone actually bound or freed him. Only a witness or someone told can hold the speaker to a promise.

**Scenes.** 3 (as a goblin in the yard) and 4.
