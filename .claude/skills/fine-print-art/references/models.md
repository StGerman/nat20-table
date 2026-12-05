# Image models (as of 2026-12-05; check fal's prices before a batch)

Stas set the rule on 2026-11-25 after the 11-24 bench. All calls go through fal, `https://fal.run/<id>`, with `FAL_API_KEY`.

| Use | Model id | Price per image |
|---|---|---|
| Scenes, places, map doodles | `blackforestlabs/flux-3/edit-image` (`/text-to-image` only for a plate with no people) | ~$0.048 |
| Person and creature portraits | `bytedance/seedream/v5.5/edit` (`/text-to-image` only for a new face with no source) | ~$0.03 |
| Edits of the existing party avatars only | `fal-ai/nano-banana-pro/edit` | ~$0.15 |
| Never | `google/nano-banana-lite` (grey corpse skin), `fal-ai/nano-banana-2` (paper frame, signature) | |

Known model habits:
- **FLUX** adds chimneys, duplicates crutches and children, shrinks adults, turns a plain stone ring into a famous monument, and keeps a plate's brush on edit.
- **Seedream** holds likeness best. It is loose with props, so name the signature item. It drifts toward pink, lightens clothes, can paint a child's skin grey, and writes modern digits on slates.
