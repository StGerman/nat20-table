# Scene 1: the village green

**Read aloud.** Wendford's green is quiet for a market morning. Women at the well stop talking as you pass. Under the old oak a stout man in a good brown coat waits for you, and beside him a big man on a crutch, flour worked into his knuckles for good. Upriver, where you would expect to hear a mill wheel, there is nothing. It has been nothing for two days, and the girl who went up to run that wheel has not come down.

**What the characters can notice**

- The stout man is the reeve, Osric Hale, and he does the talking. The man on the crutch is the miller, Bertil Pell; he keeps looking up the lane toward the mill.
- The women at the well have gone quiet to listen. One says, not quite to you, that the mill is cursed, and nobody has gone up since the wheel stopped.
- Bertil starts to speak twice, and twice the reeve talks over him. Whenever money comes up, the reeve talks over Bertil, whoever was asked.
- A girl sits on the well bench with a slate on her knee, chalking something and wiping it out. Nobody introduces her; asked, she is Nell, the reeve's niece.
- The mill lane leaves the green past the oak. The mill is a mile upriver.

**Who is here**

- Osric Hale, the reeve (`osric_hale`), under the old oak (`old_oak`).
- Bertil Pell, the miller (`bertil_pell`), beside him on his crutch.

**Running it**

- Answer the speaker before a companion changes the subject. Someone who claims the goblins as their own may get a direct question from Bertil about bringing Wenna back. Follow any check result. `remember` the claim, who heard it and who believed it separately. Nobody learns a secret from a failed bluff.
- Osric asks the party to find Wenna and offers twenty gold pieces from the common chest, paid when she is home. He names the sum and adds, "It is not my money. That is why I count it twice." Then he watches their faces. The measure is the green's, not his: one of the women at the well says to her bucket, "My man cuts hay a hundred days for twenty gold, and the reeve pays it for a walk up the lane." He answers plain questions plainly: when the wheel stopped, who Wenna is, the way to the mill.
- Asked why the pay is so high, or what the hurry is, Osric: "Two days the wheel has stood. I can tell you what each of them cost." He does not say whose coin; that stays for `reeve_insight` or Bertil.
- Reading the reeve (`reeve_insight`): on a success, that character sees he is worried about more than the girl: his eyes go to Bertil when he names the pay. The engine sets `knows_miller_debt`. After that success, or with Bertil taken aside where the reeve cannot talk over him, Bertil admits when asked straight that the reeve paid for his new millstone and the mill must run to pay it back. Heard without the roll, remember it: the party knows of the loan. Asked when it falls due: "By harvest. Every coin of it is notched on my stick," from Osric if he is there; from Bertil, "By harvest. Every coin of it is notched on his stick." No other date and no other terms.
- Asked what the stick is, Osric: "A notch is cut once, and paper can be written over." Only when asked; never offer it.
- Pressing the reeve for more (`reeve_persuasion`): on a success, Osric admits that Abel the shepherd saw small clawed footprints and big dog tracks on the mill lane two days ago, and that he kept it to himself. `remember` it.
- Haggling over the pay (`reeve_bargain`, `reeve_bargain_chest`): the haggle is the human's to make, in their own words; never raise it for them. An AI player who asks for more gets a promise to see, with no roll. At a table with no human, any character may haggle. An ask above twenty and below forty rolls `reeve_bargain`: on a success Osric agrees to thirty, and no more, and the engine sets `pay_thirty`. An ask for forty or more rolls `reeve_bargain_chest`: on a success he gives up the whole chest, forty, and the engine sets `pay_forty`. On a failure he holds at twenty. The first bargain rolled is his last word: roll no second one, whoever asks. After a success, `remember` who won it, so Scene 6 pays the right hand.
- Bertil broke his leg falling from the wheel housing last week, which is why Wenna ran the mill alone. Asked what Wenna would do first: "Check the sluice, then the stones," his eyes on the lane. He describes the building only when someone asks about it: the yard with its woodpile and old kennel (his dogs died last winter), the storeroom inside the door, the cellar under the stones, the back door onto the millrace: "The race runs under the alders right to it."
- If the party won't take the job, Bertil picks up his crutch and starts up the lane alone.
- The scene ends when the party sets off up the lane, on to `s2_mill_road`, knowing what the reeve let slip or not, with or without an agreement. If Osric distrusts the speaker he can address a companion. Don't hold up a departure for the offer. Before leaving, `remember` who agreed to what, whether the offer was declined or whether pay never came up.
