---
name: px-char-qa
description: QA checklist for character sprites: silhouette, proportion, pixel clusters, palette, materials, style, readability, animation, export. Use at every gate.
---
# Character QA
Run after rendering, after each direction or animation set, and before export. Report pass or fail for every line.
1. Silhouette: filled with one color, the class and the recognition features still read; negative spaces stay open.
2. Proportion: landmarks match the locked numbers in every view and frame.
3. Pixel clusters: no orphans, doubles, jaggies, banding, pillow shading or stipple; lint is clean or each warning is explained.
4. Outline: one thickness, the bible's color rule, weapon and body treated alike.
5. Palette: bible colors only, tones per material within the ramp size, materials separate in grayscale.
6. Materials: hair, skin, cloth, metal and gems are each recognizable with color removed.
7. Style: at 1x beside the style reference sheet and earlier characters; same density, contrast and face language.
8. Not generic: none of the bible's "must not look like" lines apply.
9. Readability: 1x on light, dark and the real target background; as a thumbnail; with VFX hidden.
10. Revision: compared with the approved frame, only the requested region changed.
11. Animation: weight shifts, hair and cloth trail, grip stable, no flicker, same proportions, loop closes, keys read as silhouettes.
12. Export: canvas, pivot, transparent background, file names, atlas.
pxd: run background tests in a copy of the project folder so test colors never enter the palette.
