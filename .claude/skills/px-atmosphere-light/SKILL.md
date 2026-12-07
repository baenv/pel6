---
name: px-atmosphere-light
description: Color transitions, directional shading, light spill, bloom, and atmospheric depth for pixel art. Use on every scene and lit sprite.
---
# Atmosphere & lighting
Eliminate flat solid blocks and isolated lights by connecting every surface to the scene's light.
1. No flat fills > 8 px: modulate walls, cliffs, roofs, and ground with gradient mask=opaque + clusters.
2. Hue-shifted transitions: shadows lean cool (blue/violet), lights lean warm (amber/rose); place bridge tones between them.
3. Radial celestial & horizon glow: brighten sky, clouds, and far ridges radially around sun/moon/horizon,
   softened with stepped halos and multi-level dither (level=4, 8, 12); avoid hard concentric rings or straight stripes.
4. Emitter spill & bounce: every fire, lantern, window, portal, or rune casts a 3-step falloff pool onto adjacent
   ground, walls, parapets, and character edges (core -> warm mid -> muted tint -> base surface).
5. Atmospheric perspective: distant layers fade toward sky/horizon hue with lower contrast; foreground holds darkest darks.
6. Feathered mist & fog: dissolve fog across valleys and behind silhouettes using layered dither levels (4, 8, 12)
   and broken wisps; never draw solid opaque mist ovals or sharp horizontal mist bars.
7. Sculpted clouds & foliage: build overlapping cluster volumes with lit rims facing the key light, never 1 px underlines.
8. Varied rim light: thicken rims (1-2 px) where curves face the light and break them (0 px) in occluded recesses.
9. Focal contrast: reserve the widest value jump and cleanest clusters for the hero or main landmark.
pxd: gradient ramp= dir= mask=opaque, dither pattern=bayer|checker level=4|8|12, replace, render --zoom
