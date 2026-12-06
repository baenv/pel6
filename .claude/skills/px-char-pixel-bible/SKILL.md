---
name: px-char-pixel-bible
description: Pixel grammar rules for hand-made character sprites: clusters, line rhythm, outline, shading shapes. Use while drawing and in QA.
---
# Pixel bible
1. Draw at native size; never shrink, pixelate or trace a larger or smooth picture.
2. One pixel scale: hair, face, cloth and weapon share the same smallest unit.
3. Clusters: every tone sits in a shape of 3 or more touching pixels; single pixels only for eye glints and metal sparks.
4. Curves: run lengths change steadily (5,3,2,1,1,2,3); no run shorter than both of its neighbours.
5. Diagonals: fixed ratios (1:1, 2:1, 3:1, 1:2); do not mix ratios inside one straight edge.
6. Outline: one pixel thick everywhere, no doubles at stair corners, same rule for body and weapon.
7. No antialiasing unless the art bible allows it; then by hand, one mid tone, inside the shape only.
8. Shadows and highlights are designed shapes that follow the form, never parallel strokes or stipple.
9. No banding: tone bands must not hug each other or the outline.
10. No pillow shading: light comes from the bible's direction, not from the center outward.
11. Texture and dither only on large areas, never on the face, hands or anything under 8 px.
12. Noise test: delete any pixel whose removal nobody would notice at 1x.
pxd: ascii to read run lengths, lint (JAGGY, DOUBLE, ORPHAN), outline, render --zoom 1
