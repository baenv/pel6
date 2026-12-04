---
name: px-walk-run
description: Walk and run cycles for side and top-down sprites. Use for locomotion.
---
# Walk run
Steps:
1. Walk keys: contact (lowest, legs apart), down, pass (highest, legs cross), up.
2. Second half repeats the first on the other leg; redraw asymmetric clothes, never mirror them.
3. Arms swing opposite to legs; wider swing reads energetic, tight swing reads calm or heavy.
4. Run: body leans forward, one frame with both feet off the ground, bigger bob.
5. Budgets: walk 4 or 8 frames, run 6 or 8; tiny sprites can run on 3 (two strides and a pass).
6. Top-down: walk can reuse run poses at slower timing.
7. Mark head height per frame to check the bob before adding detail.
8. Feet stay locked to the ground on contact frames; sliding feet break the illusion.
pxd: frame dup, shift, mirror, layer use per limb, tag walk 0 7
