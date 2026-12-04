---
name: pxd-animation
description: Make animation frames in pxd and export them. Use for walk cycles, idles, effects.
---
# Animation
1. Finish frame 0 first.
2. `frame dup` copies the current frame and moves your cursor to it; `frame add` makes a blank one.
3. Edit the new frame: `shift DX DY` per layer for bobs, redraw only limbs that change.
4. `frame use N` to go back; each agent has its own frame cursor.
5. `tag walk 0 3` names a range.
6. Check one frame: `pxd ascii DIR --frame N`; export all: `pxd export DIR --out OUT`.
7. Preview it moving: `pxd anim DIR --out a.gif --fps 8 [--tag walk] [--scale 4]`; `--out a.png` writes an animated PNG.
