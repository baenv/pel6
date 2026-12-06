---
name: px-char-pipeline
description: Staged pipeline for a game character sprite with an approval gate after every stage. Use for any new character.
---
# Character pipeline
Order: brief, silhouette, proportion, blockout, pose, contour (px-char-design); flat color, shading,
materials, detail, VFX, polish (px-char-render); directions, animation, export (px-char-production).
Rules:
1. Do exactly one stage, then stop: show the render, a short change summary and the stage checks, and wait for approval.
2. Never skip ahead; later detail must not hide a weak shape. Fix the earliest stage that is wrong.
3. After approval these are locked: identity, proportions, head-to-body ratio, silhouette, camera, pose,
   outfit design, weapon size, canvas size, pixel scale.
4. A revision changes only the named feature or region; leave every other approved pixel alone.
5. If a request conflicts with a locked element, explain the conflict before changing anything.
6. Add nothing that was not asked for: no extra accessories, effects, gradients or antialiasing.
7. Keep one frame per approved stage: `frame dup`, then work on the copy; earlier frames stay as the record.
8. One layer per part (hairback, legs, body, arms, weapon, head, hairfront, vfx) from blockout on.
9. Report the lint result of the stage frame honestly; state which frames were not checked.
pxd: frame dup, render --frame N, lint --frame N, layer add, export
