---
name: px-palette
description: Build hue-shifted color ramps, bridge tones, and atmospheric palettes that shade and blend cleanly. Use when choosing colors.
---
# Palette
1. Build ramps of 4 to 7 steps per material, dark to light, and name them (`skin_d`, `skin`, `skin_l`).
2. Shift hue along the ramp: shadows lean cool (blue/violet), lights lean warm (amber/rose) or pale gold.
3. Keep saturation highest in the middle steps; calm the darkest and lightest steps.
4. Never start a ramp at pure black or end at pure white; reserve those for deep ink and tiny glints.
5. Add 1-2 bridge/transition tones linking cool ambient shadow ramps to warm emitter ramps (fire, moon, magic).
6. Add 1-2 muted atmospheric haze tones shifted toward the sky/horizon hue for distant mountains and mist.
7. Reuse desaturated neutral ramps (stone, metal, wood) across props and buildings so the scene unifies.
8. Variants and moods: recolor named colors (`color NAME #hex`) instead of redrawing.
9. Test: adjacent non-blending tones must differ enough in brightness (`pxd lint` LOW_CONTRAST).
pxd: color, palette, replace, lint --max-colors
