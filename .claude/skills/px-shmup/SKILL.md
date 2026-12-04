---
name: px-shmup
description: Shooter sprites: player craft, enemies, bullets, pickups. Use for shmups.
---
# Shmup
Steps:
1. Design the player craft first; its size and style set every other asset.
2. Banking: neutral, half bank and full bank each way; tap shows half, hold shows full.
3. Bullets: brightest color on screen with a dark edge; enemy and player shots differ in shape and color.
4. Player hitbox is a small core; pickups get a generous box.
5. Enemies: one clear trait each (shape, color, motion); palette swaps for tougher versions.
6. Telegraph attacks with a flash or wind-up frame; flash white when hit.
7. Explosions: flash, fireball, debris; reuse sizes across enemies.
8. Background muted and darker so bullets always read.
pxd: layer add, frame dup, replace, outline, copy, paste flip=x, mirror
