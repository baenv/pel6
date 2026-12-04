---
name: px-side-tiles
description: Side-view platformer tiles and walls. Use for ground, platforms, bricks and backgrounds.
---
# Side tiles
Steps:
1. Top surface: a bright lip (grass, snow, stone edge) that overhangs the face by a pixel or two.
2. Face: darker texture that wraps across tile seams; check seams with shift wrap.
3. Make edge, corner and single-platform pieces, plus supports so platforms do not float.
4. Bricks: pick sizes that divide the tile with 1 px mortar; draw mortar first, then bricks.
5. Mortar lighter or darker than the bricks changes the mood of the same pattern.
6. Add cracked and stained variants of tiles that repeat a lot.
7. Background tiles: lower contrast and darker than foreground so collision stays clear.
8. Doors, columns and windows as extra tiles on the same grid.
pxd: canvas 16 16, rect fill, line, shift wrap=true, copy, paste, replace
