---
name: px-platformer-hero
description: Side-view action heroes and enemies for platformers and run and gun. Use for player movesets.
---
# Platformer hero
Steps:
1. List the moveset first (idle, run, jump, fall, attack, hurt); each pose must read in silhouette.
2. Run 6 to 8 frames, jump split into rise, peak, fall, land.
3. Shooting: a separate arm or torso layer swaps over run and jump frames; muzzle flash 2 to 3 frames.
4. Melee: a bright swoosh arc layer over a 3 to 4 frame swing.
5. Enemies: each with a clear role (walker, flyer, shooter, heavy) and 2 to 4 frames.
6. Hurt: knockback pose plus a flash; dust puffs on land and turn.
7. Tiles and props in the same view and scale; check the hero against a 16 px grid.
8. Keep the hero brightest and highest in contrast in the scene.
pxd: layer add, frame dup, layer use, shift, tag, copy, paste
