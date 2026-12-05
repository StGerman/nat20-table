# Scene style (Stas 2026-11-28 «E amber + Герман», amended 12-05)

The style reference is yard-J3a, Stas's pick for the Mill yard. Its checked-in copy is `worlds/wend/places/pictures/mill-yard.jpg` (1200x1600): use that one. The full-size original is `scene-style-v1/yard-J3a.png` in the project's generations folder (`/mnt/project-files/assets/generations/`), when that folder is mounted. It is the brush example for every scene and place plate. The model is FLUX 3 edit, 3:4, 2k.
The names below (German, Disco) are our shorthand for where each part came from. They never go into a prompt, and the moodboard never goes to a model (Rule 7).

## The rule
1. **Frame** (German). The plate is seen from inside the place, close and a little off balance. The near foreground holds the place's own things and partly blocks the view: something hanging across the top, something leaning or cut by the edge. One key figure looks straight at the viewer, which means at the party. Damp, smoke or drizzle hangs in the air, but only where the place's text allows it.
2. **Sky** (Disco). The sky takes about a third of the picture, in long diagonal sweeping strokes. Its light rims the figures and roofs.
   - Time of day sets the light: a low sun gives umber and violet breaking into amber; an overcast day gives slate and bone with one weak ochre break.
   - The place sets its hue (`<world>.md`).
   - Night is deep night, a dark blue-black sky with no glow on the horizon. The place's one fire, lantern or open door is the only light, warm on what is near it.
3. **Colour.** The ground is nearly monochrome: soot, earth brown, wet silver grey, dirty bone white. Colour comes from the sky light, the one accent a figure owns (from their `look`), and one bright but natural accent among the place's things. The accent is never an animal's coat.
4. **Brush** (amended by Stas 12-05).
   - The sky and the middle distance are big loose strokes as in yard-J3a.
   - The foreground is calm and readable, in medium strokes, never a mush.
   - Figures are painted in the same strokes as what stands around them, never smoother or outlined. Only the eyes stay sharp.
   - An edit does not change a plate's brush; a new brush needs a new draw.
5. **Goblin faces.** Heavy wrinkled drooping upper lids over bulging eyes, puffy lower lids, never round lidless button eyes. The lids never cost the stare: when a goblin looks at the viewer, the pupils aim straight at us.
6. **References.** Use only our portraits and plates, with "paint the same <person> into this scene, in the scene's own brushwork; do not copy the portrait's background". Put yard-J3a last, or a portrait pulls the plate toward realism.
7. **Ground.** «Грязь» means squalor, not soil. The ground is wet, trodden and worn but kept, never filth and never a swamp. Mud or water appears only where the place's text or a card puts it.
8. **Windows and chimneys.** Glazed windows are fine: never remove them. FLUX adds chimneys to thatch, so check every plate.

## Style block to paste at the end of a scene prompt
Style: loose expressive oil painting. Seen from inside the place, close and slightly off balance, the near foreground holding the place's own things that partly block the view; one figure looks straight at the viewer. The sky, about a third of the picture, in long diagonal sweeping brushstrokes: <light by time of day, hue by place>. Its light rims the roofs and figures. The ground stays nearly monochrome: soot, earth brown, wet silver grey, dirty bone white, with <the figure's accent> and <the place's one natural accent> the only other colours. A modest, hard-working place, worn but kept; no filth, no swamp<, no mud, no puddles unless the text has them>. Big loose strokes in the sky and the middle distance; the foreground calm and readable, in medium strokes; figures in the same strokes as what stands around them, never smoother or outlined, only the eyes sharp. Grim, close, everyday truth, with a sky that is beautiful anyway. No smooth render, no cartoon outlines, no glossy digital look.
No text, no letters, no frame, no border, no vignette, no watermark, no signature.
