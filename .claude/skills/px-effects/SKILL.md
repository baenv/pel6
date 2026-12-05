---
name: px-effects
description: Water, wind, fire, smoke and explosions as looping sprite effects. Use for any VFX sprite.
---
# Effects
Steps:
1. Draw the effect as a simple shape first, no shading; motion matters more than detail.
2. Loops: the last frame must lead into the first; move by a fixed step per frame.
3. Water waves: chained ovals shifted sideways with wrap; waterfalls as bright lip, falling bands, splash.
4. Wind: a small wave travels along hair or leaves; fewer, faster frames mean stronger wind.
5. Fire: tapering S-shaped flames, a fast flicker layer, sparks rising off the top.
6. Explosion: bright flash, expanding ring, smoke that slows and darkens, specks last.
7. Dust: ground-colored puffs, fast out then slow, breaking into specks.
8. Each effect on its own layer so it can be shifted and timed apart from the body.
9. No boil: pixels at rest do not flicker; soft motion changes 6 to 12 times a second, not every frame.
10. Sway under 1 px reads as static; move tips 1.5 to 3.5 px, in whole pixels.
11. One wind for the scene: same direction and rhythm, each thing offset by its position, never all in unison.
12. A one-time event (lights coming on) must not reset at the loop seam: play its reverse inside the loop.
pxd: layer add fx, frame dup, shift wrap=true, ellipse fill, px, replace
