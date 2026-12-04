---
name: px-fundamentals
description: Core pixel habits for any sprite: clusters, canvas size, color count, readability. Read before drawing.
---
# Fundamentals
Steps:
1. Start small (16 to 64 px for sprites); grow the canvas only when a detail truly needs it.
2. Place every pixel on purpose; one stray pixel reads as noise, so delete what does not help the form.
3. Think in clusters (touching pixels of one color): few, clear clusters read better than many tiny ones.
4. Block the silhouette in one flat color first; if it reads as a black shape, the sprite will read.
5. Limit color: 3 to 5 per material, 8 to 16 per sprite; reuse ramps across the set.
6. Lines: keep slopes as even steps (1:1, 1:2, 2:1); break uneven steps into a cleaner pattern.
7. Judge at 1x and at an integer zoom on a mid-gray background, never at fractional scale.
8. Pick one style rule set (outline or not, dither or not, light angle) and keep it for the whole game.
pxd: canvas, color, layer add, ellipse fill, rect fill, ascii, render --zoom, lint
