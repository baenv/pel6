---
name: px-backgrounds
description: Landscapes, skies, space, underwater and parallax layers. Use for scene backdrops.
---
# Backgrounds
Steps:
1. Plan 3 to 6 depth layers; far layers lighter, bluer and lower contrast, near layers darker and sharper.
2. Sky: gradient band, then clouds in three values (mid, light top, dark base).
3. Mountains and hills: flat silhouettes first, then ridge lines that place light and shadow.
4. Space: stars in a few sizes (most are 1 px), a planet with one lit side, rare twinkles.
5. Underwater: dark gradient water, light shafts optional, coral and plants in their own small ramps.
6. Parallax: each layer moves a whole number of pixels per frame, slower with distance.
7. Looping layers: width a multiple of the canvas, check the wrap seam.
8. Keep backgrounds calmer than the playfield so characters and bullets read.
pxd: gradient ramp= dir=down, layer add, ellipse fill, dither, shift wrap=true, replace
