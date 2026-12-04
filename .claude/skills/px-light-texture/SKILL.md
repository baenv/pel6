---
name: px-light-texture
description: Shade forms and add texture with one light source. Use after blocking flat shapes.
---
# Light texture
Steps:
1. Pick one light direction (usually top-left) and keep it for every sprite in the game.
2. Shade in bands that follow the form: sphere as crescents, cylinder as vertical stripes, box as three flat faces.
3. Uneven band widths look natural; equal-width rings look like a target.
4. Add a thin reflected light on the shadow edge, from the ground or a nearby color.
5. Cast shadows: short, one color, on their own layer; soft or hard to match the mood.
6. Texture is clusters, not noise: balance busy areas with calm ones so the eye can rest.
7. Dither only for large smooth gradients or retro looks; keep it out of small sprites.
8. Check value alone: if the shading reads in gray, the colors will too.
pxd: ellipse fill, gradient ramp= dir=, dither, layer add shadow, replace
