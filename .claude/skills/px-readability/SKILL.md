---
name: px-readability
description: Tests that tell whether a sprite reads at game size. Use before adding detail and before finishing.
---
# Readability
Run these at 1x, before detail and again at the end. Numbers come last; look first.
1. Black fill: recolor the sprite to one color; kind, facing and action must read from the shape alone.
2. Limbs: in the black fill at mid stride, arms and legs show outside the body on at least one side.
3. Value: the sprite's average brightness differs clearly from the background, darker or lighter.
4. Gray: view it without hue; neighbor parts must still separate (see px-palette step 8).
5. Detail by height: up to 12 px, 3 to 5 colors and no face; 12 to 24 px, 6 to 12 colors and a 1 px eye.
6. Detail by height: 24 to 48 px, 9 to 20 colors and a 1x2 eye; above 24 px no part is a single flat tone.
7. Half size: view the whole frame at 1x, then squint or step back; you can still tell what it is doing.
8. Material: at 4x, without knowing the subject, name what each large surface is made of.
9. Motion: play 8 frames side by side; planted feet stay still and nothing holds dead for long.
10. A test can pass and the sprite still be wrong; if it matches the brief and fails a test, say why.
pxd: replace, layer hide, render --zoom 1, render --zoom 4, ascii, lint
