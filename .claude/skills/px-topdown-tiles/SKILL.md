---
name: px-topdown-tiles
description: Seamless top-down terrain, floor and wall tiles. Use for ground, cliffs, water, interiors.
---
# Topdown tiles
Steps:
1. Tile at 16x16 (32 at most); mock every tile type crudely before polishing one.
2. Ground: a few key clusters repeated with calm gaps; spread weight evenly, no lines across the tile.
3. Check seams: shift by half the tile with wrap, fix the cross, shift back.
4. Transition set between two terrains: edges, outer corners, inner corners, and full tiles of each.
5. Make one edge, then mirror or copy it for the other orientations.
6. Cliffs: draw the front face texture, then top lip and base pieces; shadows stay one tile long.
7. Water: bright lines with a darker line beside them; animate by swapping two patterns.
8. Interiors: walls in stacked bands (top, trim, base), floors as a 3x3 edge set plus plain fills.
pxd: canvas 16 16, shift 8 8 wrap=true, mirror, copy, paste, frame dup, dither
