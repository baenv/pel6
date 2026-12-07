---
name: px-backgrounds
description: Landscapes, skies, clouds, mist, space, and parallax layers with atmospheric depth. Use for scene backdrops.
---
# Backgrounds
1. Plan 3 to 6 depth layers; far layers shift toward sky hue with lower contrast, near layers hold darkest darks.
2. Sky: radiate glow organically around sun/moon/horizon with stepped halos and dither (level=4/8/12); avoid stiff flat bands.
3. Clouds: sculpt overlapping cluster volumes (mid, lit top/rim facing light, soft dark base), never 1 px ruler underlines.
4. Mountains & hills: block silhouettes first, then shade light-facing ridges and lower misty slopes (`gradient mask=opaque`).
5. Mist & fog: feather across valleys and behind landmarks using layered `dither` levels (4, 8, 12); never solid opaque ovals.
6. Space: stars in sparse sizes (mostly 1 px), a planet with one lit crescent, rare twinkles near dark sky.
7. Parallax & loops: each layer moves whole pixels per frame, slower with distance; check wrap seam with `shift wrap=true`.
8. Keep backgrounds calmer and lower-contrast than the focal character or landmark; pair with `px-atmosphere-light`.
pxd: gradient ramp= dir= mask=opaque, layer add, ellipse fill, dither level=4|8|12, shift wrap=true
