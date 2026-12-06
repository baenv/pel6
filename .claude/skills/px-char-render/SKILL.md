---
name: px-char-render
description: Character stages 7 to 12, from flat color to final polish. Use with px-char-pipeline after the contour is approved.
---
# Character render stages
7. Flat color: one base color per material; neighbours differ in hue or value. Check in grayscale and at 1x.
   Write the palette down by name; do not add near-identical colors.
8. Shading: pick one light direction for the whole sprite; add shadow clusters, then midtones only where
   needed, then highlights on the important planes. Judge the whole figure, not one part.
9. Materials: skin soft and low contrast; hair in big volume clusters with highlights along the flow;
   cloth folds radiate from tension points (shoulder, elbow, wrist, sash, knee, hem); metal uses sharp
   dark bands and sparse bright edges; gems get small bright facets.
10. Detail: primary (hair shape, outfit shape, weapon) must read at game size; secondary (belt, sleeves,
    ornaments) supports; tertiary (embroidery, seams) must not add noise. Eyes and face go here.
11. VFX on their own layers, in order: lighting, aura shape, energy, particles, glow. The aura never hides
    the face or the weapon outline; the brightest values stay on focal points.
12. Polish: remove stray pixels and tangents, rebalance contrast, simplify busy clusters. Test at 1x, as a
    thumbnail, on light, dark and busy backgrounds, in grayscale, and with VFX hidden.
pxd: color, replace, fill, dither, layer add vfx, layer hide, render --zoom 1, lint
