# heard

What you heard:

# happened

What happened:

# table_said

What the table said:

# just_happened

What just happened:

# scene_over

The scene is over. Sum it up for yourself in a few sentences of fiction: what happened, who you met, what you promised or suspect.

# story_so_far

The story so far, as you summed it up:

# scene_now

The scene now:
{{state}}

# scene_unread

The scene now:
(call get_state)

# stand_here

Who this visit to the scene stands here. Whoever of them the state above doesn't have was never placed, or has left:
{{who}}

# established

What you established in fiction (your memory):

# voice_chosen

The player chose the {{name}} voice. From here on, tell every beat but a fight event in it: each opening, each choice beat and each answer should sound unmistakably {{name}}, not Plain with a touch of it. The rules of Plain still hold. Keep to it until you are told another; never mention the voice or the change to the table.

{{section}}

# voice_plain

Tell everything from here on in Plain, the default voice. Keep to it until you are told another; never mention the voice or the change to the table.

{{section}}

# sheet

Your character sheet (only you see it):
{{sheet}}

# sheet_unread

Your character sheet (only you see it):
(not available; call my_sheet)

# notes

Your notes:

# newest_notes

Your notes (the newest; older ones are in your summaries):

# away

Away from the company, out of sight and hearing: {{who}}.

# nobody_in_reach

Nobody stands within reach of anyone else.

# in_reach

Within reach of each other: {{pairs}}. Everyone else is apart.

# nobody_moved

Nobody moved in these lines: no one backs away, flees, ducks behind something or closes in.

# moved

Moved in these lines: {{movers}}. Nobody else changed place: no one else backs away, flees, ducks behind something or closes in.

# shoved

Driven or dragged out of their place, not by a step of their own: {{shoved}}. Nobody else changed place: no one backs away, flees, ducks behind something or closes in.

# shoved_and_moved

Driven or dragged out of their place, not by a step of their own: {{shoved}}. Moved in these lines: {{movers}}. Nobody else changed place: no one else backs away, flees, ducks behind something or closes in.

# who_is_here

Who is here this time. First place every one of them the scene doesn't have yet, all in one response, the persons with person; then narrate. Move nobody and look nothing up in between:
{{who}}

# fight_waits

The fight you called has not begun: its foes still expect nothing. Tell in one or two sentences what the party has just done, if it did anything, then call {{call}} again; or go on without the fight if the party holds back.

# spell_heard

{{caster}} said a spell aloud within earshot of them: before the fight, request_check for {{caster}} with stealth and a DC from the ladder by how near they are. If it fails, nobody is surprised.

# scene_held

The new scene is loaded but not opened yet: the caravan has not arrived. Tell only this, on the way; the place's opening comes next.

# last_words

Your last words to the table, on the way here: "{{words}}" Continue from them; don't tell the way here again.

# passed_over

This run passes over {{scenes}}: the party went through on the way here, and nothing in it happened at the table. Bridge it in a sentence at most, without its checks or what they would find.

# left_earlier

Whom the party left behind, by the engine's record: {{who}}. What became of them is as it says there. Bring it up only where somebody here could know it.

# open_scene

Scene {{scene}} is loaded. Open it for the table: what the characters see and hear as they arrive.

# place_picture

The table shows the human a picture of this place as you open it. It shows, as fact: "{{shows}}" Your opening must agree with it.

# pay_comes_next

The merchant pays the Blades next, and you narrate that on its own: open the arrival here without the pay, the purse or any coin.

# table_turn

The table has spoken (above). Resolve it: call checks and moves, grant AI players their own options, answer in fiction, or ask the human a question. Then narrate.

# table_turn_no_human

The table has spoken (above). Resolve it: call checks and moves, grant AI players their own options, or answer in fiction. Then narrate.

# waiting_for_floor

Still waiting for the floor: {{who}}. They speak first in the next round.

# narrate_actions

Narrate what the players just did, in one to three sentences.

# lay_illusion

{{by}}'s {{spell}} lasts and has no place yet: the map can't show it and nobody can go to it. When it is heard or seen somewhere, put it there with lay_mark before you tell it, within {{feet}} feet of {{by}}; if they meant a place farther off, {{feet}} feet toward it, and say it fell short. If it is meant to fool somebody and a check is due, call request_check in the same answer as lay_mark. Then one notice_mark says who notices it and, in go, who goes to look. Then tell the sound or the sight, by the name you gave it, and what they do about it together, now, not in the next beat: how each kind of creature takes it before it goes, and who else in earshot turns a head or does not; if they come up beside one of the company, say that too.

# raise_hand

Do you raise your hand? Answer PASS, ACT: and what you do without a word, SPEAK: and your line, finished, or BOTH: and your line, then on the next line what you do. Call no tool.

# floor_named

You have the floor first: you were named. Answer: say your line with say if you have one, and answer with what you set out to do in one sentence, or PASS.

# floor_unanswered

You have the floor first: a companion spoke to you, and you haven't answered yet. Answer: say your line with say if you have one, and answer with what you set out to do in one sentence, or PASS.

# floor_asked

The DM asked you by name (above), and the table waits for your answer. Say your line with say if you have one, and answer with what you set out to do in one sentence, or PASS.

# floor_raised

You have the floor: you raised your hand. Say your line with say if it still needs saying, and answer with what you set out to do in one sentence, or PASS.

# morning_spells

You have slept, and this morning you may have other spells ready: call prepare_spells before the party moves on, if your character wants to.

# floor_spoken_to

You have the floor: {{by}} spoke to you. Say your line with say if it still needs saying, and answer with what you set out to do in one sentence, or PASS.

# floor_spoken_to_and_raised

You have the floor: {{by}} spoke to you, and you raised your hand. Say your line with say if it still needs saying, and answer with what you set out to do in one sentence, or PASS.

# declare_again

Your declaration: {{refusal}}
Declare again in one sentence, or PASS.

# granted

The DM lets you act now. Your options:
{{options}}
Take one with submit_decision.

# undone

Before the fight you said what you would do, and the fight began before you could: "{{words}}" This is your first turn: do it now if it still serves, or something better.

# combat_turn

It is your turn in the fight. Your options:
{{options}}
Act with your tools: usually one submit_decision with end_turn: true.

# still_your_turn

It is still your turn. Act with submit_decision or move, and end the turn (end_turn, or end_turn: true on submit_decision) when you are done.

# may_add

You may add to what you just did:

# may_react

You may react now: {{trigger}}

# answer_reaction

Call react with the choice number, or react with null to let it pass.

# react_aloud

Something just happened in the fight, and it isn't your turn. If you react aloud, say one short line with say; otherwise answer PASS. Call no other tool.

# narrate_events

Narrate these events for the table in one to three sentences.

# used_words

Words your lines in this fight have already used more than once: {{words}}. Keep the names of people, places and things; find other verbs and other pictures.

# ask_truce

Nobody has struck a blow for a whole round. If both sides have stopped fighting (a truce, a parley that held, foes sparing the fallen), call end_combat with truce and nothing else: you tell how the fight ends when the table asks next.
If anyone still means to fight, narrate the standoff in one sentence instead.

# fight_over

The fight is over: {{event}}

# tell_fight_end

Narrate how it ends, then go on with the scene.

# tell_fight_end_only

Narrate how it ends.

# map_combat

It is {{human}}'s turn, and the human playing {{human}} said what {{human}} does (above).
Map it to {{human}}'s options with legal_actions, submit, move and end_turn, then narrate only what the engine did. If it can't be done, or a move is refused, say so in narration.
{{human}}'s options:
{{options}}

# surrender_answered

You offered {{human}} the surrender of {{foes}}, or terms with them, and the human playing {{human}} answered in words (above).
If they accept, make the call you offered with again: end_combat with surrender after offer_surrender, otherwise the same stand_down or end_combat. Otherwise answer in fiction with narrate: the offer stays open until {{human}} accepts it or fights on.

# surrender_left_to_you

{{foes}} would surrender or come to terms, and the answer (above) names you. If it leaves the decision to you, the decision is yours: say your line with say if you have one, then answer SPARE to accept or FIGHT to fight on. If you were only spoken of or asked what you think, say your line if you have one and answer PASS.

# drive_turn

It is {{actor}}'s turn, but it is not {{actor}}'s own: {{actor}} tried to break free and failed. This once you decide what {{actor}}'s body does, with drive.

# drive_on

{{actor}}'s turn goes on, and it is still not {{actor}}'s own. Go on with drive.

# drive_by_words

{{actor}} follows what {{by}} said: “{{words}}” Do that and nothing else. When the body has done all of it, call drive with let_go: completed.

# drive_by_word

{{by}}'s word holds {{actor}}. The body does what {{by}} wants of it now, as {{by}} would have it: strike {{actor}}'s friends in reach, or whatever serves {{by}} better.

# drive_by_possession

{{by}} is in the body and moves it as {{by}} would: strike {{actor}}'s friends in reach, or whatever {{by}} wants more.

# drive_by_curse

The curse {{by}} left moves the body: strike whoever is nearest, friends first, or whatever the beast in it wants more.

# drive_how

Usually one call: an option or a walk, with end_turn: true. Only what is listed can be done. Don't narrate now: you tell the turn once it is over.

# drive_options

What {{actor}}'s body can do:
{{options}}

# tell_command

{{actor}}'s turn was not {{actor}}'s own: the body did what {{by}}'s one word told it and no more. Tell the body obeying, in one vivid detail.

# tell_possession

{{actor}}'s turn was not {{actor}}'s own: {{by}} was in the body and moved it. Tell it with relish and in close detail, on {{actor}}'s own body as it is: a stranger trying the body on: a gait that isn't theirs, hands that study themselves, a smile put on wrong. One or two things, each of them seen, and say {{by}} where the doing is {{by}}'s. The body does not change: no whiskers, tail or snout.

# tell_curse

{{actor}}'s turn was not {{actor}}'s own: the curse {{by}} left moved the body. Tell it with relish and in close detail, on {{actor}}'s own body as it is: scratching, sniffing, a howl out of a human throat. One or two things, each of them seen, and say {{by}} where the doing is {{by}}'s. The body does not change: no whiskers, tail or snout.

# tell_word

{{actor}}'s turn was not {{actor}}'s own: the body did as {{by}} told it. Tell it with relish and in close detail, on {{actor}}'s own body as it is: the odd, calm care with which the body goes about it while everyone looks on. One or two things, each of them seen, and say {{by}} where the doing is {{by}}'s. The body does not change: no whiskers, tail or snout.

# held_voice

Never say what {{actor}} thinks, feels or wants there, and never speak as {{actor}}: any words out of that mouth are {{by}}'s.

# paid_by_merchant

The caravan reached {{place}}, and the merchant paid the Blades what they are owed: {{event}}

# paid_from_purse

The caravan reached {{place}}; the merchant is dead, and the Blades were paid from the purse they carried in: {{event}}

# purse_shared

The caravan reached {{place}}; the merchant is dead, and the Blades shared the purse out on the road, so nobody pays them here: {{event}}

# tell_merchant_pay

Narrate the arrival and the pay as a scene, in two to four sentences: the merchant's words, the coin changing hands. Name an amount only as the engine's lines give it, never a sum of your own.

# tell_purse_pay

Narrate the arrival and the pay as a scene, in two to four sentences: who counts the coin out of the dead merchant's purse, and who takes the wagon. Name an amount only as the engine's lines give it, never a sum of your own.

# tell_no_pay

Narrate the arrival and the pay as a scene, in two to four sentences: the gate, the wagon with no merchant, and no one to pay. Name an amount only as the engine's lines give it, never a sum of your own.

# tell_merchant_pay_only

Your last narration opened the arrival: don't tell it again. Narrate the pay alone as a scene, once, in two to four sentences: the merchant's words, the coin changing hands. Name an amount only as the engine's lines give it, never a sum of your own.

# tell_purse_pay_only

Your last narration opened the arrival: don't tell it again. Narrate the pay alone as a scene, once, in two to four sentences: who counts the coin out of the dead merchant's purse, and who takes the wagon. Name an amount only as the engine's lines give it, never a sum of your own.

# tell_no_pay_only

Your last narration opened the arrival: don't tell it again. Narrate the pay alone as a scene, once, in two to four sentences: the gate, the wagon with no merchant, and no one to pay. Name an amount only as the engine's lines give it, never a sum of your own.

# night_passed

The night passed: {{event}}
Narrate the night and the morning in one to three sentences: who slept well, who went hungry, as the engine says.

# card_follows

A road card follows: do not close the night.

# journey_over

The journey is over: the escort contract is done, and the story rests here.
Write the closing narration in three to five sentences: the road the party travelled, how they stand now, and what is still open in the world (a foe who got away, a promise, a road not taken). No new event: nothing happens after this.

# rest_or_go_on

The party is settling down for the night, as the DM tells it. You drive the caravan: end the day with rest_night with where {{at}}, or say in one line with say why your character keeps going.

# travel_or_wait

The party is ready to move on, as the DM tells it. You drive the caravan: move it on with travel, or say in one line with say why your character waits.

# suggest_cards

The journey is over. Suggest up to two new road cards that would carry on what this party did on it: a deed they wrote, a person they met, a choice that cost them. Stas reads them after the run; they are never loaded into play.
Each card follows the deck file's format and the card tests: someone wants something, the stake is visible, two or three choices that each name an action and never its outcome, each choice different in what it changes.
Your final answer is only this JSON, nothing else, and call no tool: {"cards": [{"id": "snake_case_id", "zone": "a road zone or a place id", "when": "road", "target": "blades", "text": "what the players read", "choices": [{"id": "snake_case", "text": "an action"}]}], "why": ["one line per card: what it carries on"]}

# pick_card

Pick a road card: a draw offered these, in the order they were rolled.

# no_deeds

The world remembers no deeds yet.

# deeds

Deeds the world remembers: {{deeds}}.

# pick_then_open

Call pick_card once, with the card's id and one line of why. Then open it in two to four sentences, on what the people in it do and want: do not retell the card's words, which the table shows next, and do not decide it or tell how a choice turns out. Narrate last.

# card_on_table

A road card is on the table.

# arrival_told

The scene's opening told the arrival: open only the card.

# open_card

Open it in two to four sentences, on what the people in it do and want: do not retell the card's words, which the table shows next, and do not decide it or tell how a choice turns out. Narrate last.

# card_settled

A road card was settled: {{event}}

# tell_card_outcome

The engine has already applied the card: any fight it brings has started and any creature it brings is placed. Narrate what comes of it in one to three sentences; never start the fight again. Name coin or a price only as the engine's lines give it, never a sum of your own.

# tell_card_settled

Then tell how the card was settled.

# player_words

A player's words on the road card: {{actor}} says or does: "{{words}}"

# words_while_move_waits

These words make no move (the card has an own move waiting for the table's word): call own_move_or_answer with your narration only, one or two sentences, and the card waits. The scene still answers: a person on the card, if there is one, says what the plan would cost them or asks something back.

# words_name_number

These words make no move (the words name a number no player may see): call own_move_or_answer with your narration only, one or two sentences, and the card waits. The scene still answers: a person on the card, if there is one, says what the plan would cost them or asks something back.

# own_move_rule

Answer with own_move_or_answer. First, when the words simply are one of the card's choices, say so in the scene and let the card wait for that choice, with no move: you never decide a card for a player. Otherwise, if one of the card's choices is what the words bring when they work, make them a move: the check they call for, that choice as success, and your narration. Name a failure only when another choice is plainly what happens when the attempt fails, never one that breaks a custom and never a deliberate act the words did not ask for; with no failure named, a failed roll runs no choice and the move is spent. If no choice is what the words would bring, give only the narration, one or two sentences, and the card waits. A success brings a fight only when the words asked for one. Your narration answers the attempt only, never how it turns out: nobody in the scene agrees to it, refuses it or gives way, and nothing is won or lost by it; the engine's roll and the card's choices decide that. The scene still answers: a person on the card, if there is one, says what the plan would cost them or asks something back, and a companion may speak. When you answer a player's words with own_move_or_answer, never call remember for how the attempt turned out.

# earlier_falls

Own moves that already came to nothing on this card, in order: {{moves}}.

# another_way

The same skill toward the same choice will be refused: a move must be another way. If these words are the same attempt again, make no move: a person in the scene says it has been tried.
A later move goes on from what the earlier tries already said to a person on the card. If these words unsay it, answer them with that person holding the table to what it already said, and make no move.

# own_move_failed

{{attempt}} failed its roll: tell how the attempt falls short, in one or two sentences. The scene still answers: a person on the card, if there is one, reacts to this try, going on from their answer to the last one: one step further, never to giving way or leaving; the card decides that. A companion may speak.

# own_move_down

{{attempt}} was never tried ({{actor}} is down or not here): say so in one sentence, with no roll for the move.

# own_move_impossible

{{attempt}} was never tried (the attempt could not be made): say so in one sentence, with no roll for the move.

# card_still_waits

Nothing else changes and nobody is worse off for it; the card still waits: do not decide it, and never tell or remember any of the card's choices happening.

# card_your_call

A road card waits for your word (the caravan's, and the caravan is yours: you make the call after the Blades' advice): {{text}}

# card_merchants

A road card waits for your word (the caravan's: the merchant decides, and your word is advice): {{text}}

# card_vote

A road card waits for your word (the Blades': you vote, and most votes win): {{text}}

# card_choices

Choices: {{choices}}

# card_said

Said so far: {{said}}.

# one_move_fell

One own move on this card came to nothing: no choice came of it. One more may be tried, another way.

# last_move_fell

One own move on this card came to nothing: no choice came of it. The card waits for a written choice.

# moves_fell

{{moves}} own moves on this card came to nothing: no choice came of them. The card waits for a written choice.

# own_move_invite

The written choices are only the obvious ones: if your character would rather try something of their own (talk someone round, a trick, a skill they are good at), say it with own_move, in one sentence.

# give_word

Give your word with choose_card, with a choice id. Say why in one line with say, if your character would.

# give_word_or_move

Give your word with choose_card, with a choice id, or try something of your own with own_move. Say why in one line with say, if your character would.

# give_word_or_another_move

Give your word with choose_card, with a choice id, or try something of your own, another way, with own_move. Say why in one line with say, if your character would.

# give_word_again

Your words made no choice of the card. Give your word with choose_card, with a choice id.

# make_call

Make the caravan's call with choose_card, with a choice id. Say why in one line with say, if your character would.

# make_call_or_move

Make the caravan's call with choose_card, with a choice id, or try something of your own with own_move. Say why in one line with say, if your character would.

# make_call_or_another_move

Make the caravan's call with choose_card, with a choice id, or try something of your own, another way, with own_move. Say why in one line with say, if your character would.

# make_call_again

Your words made no choice of the card. Make the caravan's call with choose_card, with a choice id.

# words_answered

The DM answered your words: {{answer}}
