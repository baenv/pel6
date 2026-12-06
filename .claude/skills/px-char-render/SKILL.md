---
name: px-char-render
description: The rendering language per material (outline, hair, skin, cloth, metal, gems) and the render order. Use after construction is approved.
---
# Rendering language
Order: contour, flat color, shadow shapes, light shapes, material pass, detail, polish. One light for everything.
- Contour: px-char-pixel-bible; the line is the darkest tone of the local ramp; lighten it on lit edges only if the bible says so.
- Flat color: bible ramps only; neighbours differ in value (check in grayscale); a new color goes into the bible first.
- Hair: 3-4 tones; shade the big volumes, then split locks; highlights are tapered shapes along the flow, broken where locks overlap.
- Skin: 2-3 tones, soft; planes for brow, cheek, nose, jaw, neck shadow; no outline-dark pixels inside the face except eyes and mouth.
- Cloth: folds start at tension points (shoulder, elbow, wrist, waist, knee, hem); shadows are wedge, Y and Z shapes;
  every layer casts a shadow on the layer below it.
- Metal: 4-5 tones in hard steps, a dark band beside the brightest edge, sparse glints, edges straight to the pixel.
- Gems and glass: saturated mid tone, dark rim, one bright facet, one reflected light. Leather: dark, low contrast, thin edge light.
- Detail by the written hierarchy: primary reads at 1x, secondary supports, tertiary only if it adds no noise.
- Polish: remove tangents, strays and banding; rebalance contrast so face and weapon are the focal points.
pxd: draw a shadow shape as a closed border, read the border with ascii, then `fill`; any gap floods the whole part.
