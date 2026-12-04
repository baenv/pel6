---
name: px-topdown-character
description: Top-down RPG characters in 4 or 8 directions with swappable gear. Use for overworld sprites.
---
# Topdown character
Steps:
1. Size by tiles (16x16, 16x32, 32x32); give the head a third to a half of the height for charm.
2. Draw down, side and up views; mirror the side view only if the design is symmetric.
3. 8 directions: add the two diagonals, then mirror; asymmetric gear needs every view drawn.
4. Keep the body inside its tile; only the head may rise past the top.
5. Base body on one layer, gear (weapon, shield, cape) on their own layers so sets can swap.
6. Idle: 2 to 6 frames of small breathing with uneven timing.
7. Add a small ground shadow ellipse on its own layer.
8. Check all directions in a ring so head height and shoulders stay consistent.
pxd: layer add, mirror, copy, paste flip=x, frame dup, layer add shadow
