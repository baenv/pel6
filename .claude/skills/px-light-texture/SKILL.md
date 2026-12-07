---
name: px-light-texture
description: Shade forms, break flat fills, and add light spill and texture with one key light. Use after blocking flat shapes.
---
# Light texture
1. Pick one key light direction (usually top-left or celestial source) and keep it across every layer.
2. Break every flat fill > 8 px with `gradient mask=opaque`, directional planes, and organic surface clusters.
3. Shade in bands following form: sphere as crescents, cylinder as vertical stripes, box as three distinct value faces.
4. Vary rim highlights (1-2 px facing light, 0 px in occluded crevices); avoid uniform 1 px borders everywhere.
5. Add hue-shifted bridge tones and bounce/spill from nearby emitters (fire, windows, sky) onto shadow edges.
6. Cast shadows on their own layer or grounded contact strip so objects anchor cleanly to surfaces.
7. Dissolve fog and wide transitions using layered `dither` levels (4, 8, 12); keep stipple out of tiny sprites.
8. Check value alone in grayscale: forms, silhouettes, and focal points must read without color.
9. Pair with `px-atmosphere-light` for radial glow, bloom, and multi-emitter scenes.
pxd: ellipse fill, gradient ramp= dir= mask=opaque, dither pattern=bayer|checker level=4|8|12, replace
