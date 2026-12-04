---
name: px-game-ui
description: HUD and menu art: health, resources, icons. Use for interface sprites.
---
# Game ui
Steps:
1. One visual language for all UI: same outline, corner shape, font and colors.
2. Health style follows gameplay: hearts or pips for small counts, bars for large, numbers for precision.
3. Pair each resource with an icon; keep icons on one size grid (8 or 16 px).
4. Readable at a glance: high contrast, never on top of busy art without a backing panel.
5. Feedback by change: a flash or shake when a value drops, not constant motion.
6. Panels: draw one corner, mirror it, stretch the edges.
7. Keep UI colors apart from the palette of enemies and bullets.
8. Test the HUD over the brightest and darkest scenes.
pxd: rect fill, outline, mirror, copy, paste, px, layer add ui
