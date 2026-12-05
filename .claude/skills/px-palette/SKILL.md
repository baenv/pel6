---
name: px-palette
description: Build color ramps and palettes that shade well and swap well. Use when choosing colors.
---
# Palette
Steps:
1. Build ramps of 4 to 7 steps per material, dark to light, and name them (skin_d, skin, skin_l).
2. Shift hue along the ramp: shadows toward cool or purple, lights toward warm or yellow.
3. Keep saturation highest in the middle steps; the darkest and lightest steps calm down.
4. Never start a ramp at pure black or end at pure white; keep those for outline and sparkle.
5. Make a desaturated version of a ramp for neutrals (stone, metal, cloth) so they sit with the rest.
6. Share ramps across sprites so the whole set reads as one world.
7. Variants and moods: recolor named colors (color NAME #hex) instead of redrawing.
8. Test: neighbors in contact must differ in brightness, not only hue (lint LOW_CONTRAST).
9. Start every ramp from the same dark ink so different materials sit in one picture.
10. Move by whole ramp steps; never blend a half step between two colors.
11. Vary a flat area in patches, not per pixel: about 30% one step lighter, 10% one step darker.
pxd: color, palette, replace, lint --max-colors
