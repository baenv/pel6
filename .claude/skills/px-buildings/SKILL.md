---
name: px-buildings
description: Gothic spires, castles, houses, and skylines with surface gradation and window light spill. Use for architecture.
---
# Buildings
1. Block roof and spire silhouettes first, then wall mass and buttresses underneath.
2. Footprint in whole tiles; roofs and spires may rise past it while walls stay grounded.
3. Break flat wall slabs: apply vertical `gradient dir=up|down mask=opaque` and masonry stone clusters.
4. Build one wall or arch module, `copy`/`paste` across, then vary height, weathering, or broken stones.
5. Add windows, rose tracery, and recessed doors; deepen shadows under eaves, arches, and ledges.
6. Spill warm window, torch, or lantern light onto surrounding frames, ledges, and nearby roofs (2-3 stepped tones).
7. Rim moon/sun-facing edges (`stone_l`/`stone_hi`) with varied thickness (1-2 px lit, 0 px occluded); outline softly.
8. Castles & skylines: strong contrast between lit and shadow faces; far towers fade toward atmospheric mist.
pxd: rect fill, gradient dir=up|down mask=opaque, copy, paste, outline, replace, layer add
