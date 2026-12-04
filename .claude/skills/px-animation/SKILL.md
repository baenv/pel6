---
name: px-animation
description: Animate any sprite: keyframes, timing, frame budgets, loops. Use before any animation.
---
# Animation
Steps:
1. Animate a flat dummy first; add detail only after the motion works.
2. Draw the extreme poses (keys) first, then in-betweens only where motion needs them.
3. Spend frames on the parts that move most; everything else shifts 1 px or holds.
4. Timing is half the motion: hold keys longer, play fast frames short (for example 100 then 50 ms).
5. Bounces are uneven: fast drop, slow rise; a smooth sine looks robotic.
6. Hair and cloth lag one frame behind the body and overshoot.
7. To cut frames, drop in-betweens first and hold the remaining frames longer.
8. Play the loop at real speed; delete pixels that flicker on and off.
pxd: frame dup, frame use, shift, layer use, tag, export
