---
name: px-attack
description: Melee attacks, hits and impact for any view. Use for swings, punches, kicks.
---
# Attack
Steps:
1. Phases: anticipation, smear, impact, follow-through, recover.
2. Anticipation pulls back opposite to the strike; longer means heavier but adds input lag.
3. Smear: one frame of a sharp arc along the weapon path, not a blurred copy.
4. Hold the impact frame a beat; add a hit spark and a short screen shake for heavy hits.
5. Follow-through passes the target slightly, then settles back (overshoot).
6. Timing by weight: light 50 to 100 ms per frame, heavy wind-up and recovery 200 ms or more.
7. Hit reaction: a white or red flash frame plus 1 to 2 px knockback.
8. Keep the hitbox consistent across all facings; check each direction side by side.
9. A light strike is roughly 1 part wind-up, 2 parts active, 5 parts recovery; the slash trail lasts about 100 ms.
10. Telegraph an enemy attack for 0.3 s or more, and lock its aim before the telegraph ends.
11. Hit flash covers the interior only; outline and eye stay so the figure never disappears.
pxd: frame dup, line, ellipse, px, layer add fx, tag attack
