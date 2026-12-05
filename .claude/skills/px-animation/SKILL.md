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
9. Idle: 1 px breath on head and shoulders (feet fixed) every 2.4 to 4 s; a blink of about 100 ms every 3 to 6 s.
10. Give idle motions unrelated periods so their still moments never line up into a frozen sprite.
11. Landing: squash 2 px, then 1 px, then stand; a tail or cape whips just after touchdown.
12. Never blink a sprite out for invulnerability; swap to a ghost palette and keep outline and eye.
pxd: frame dup, frame use, shift, layer use, tag, export
