---
name: px-char-design
description: Character stages 1 to 6, from brief to clean contour. Use with px-char-pipeline before any color.
---
# Character design stages
1. Brief (text only): role, body type, age, key features, outfit layers and materials, weapon size/hand/grip,
   camera, canvas, direction count, outline and palette style, animation list.
2. Silhouette: one dark color, no face or clothes. Try several small variants, pick one. Check: class is
   recognizable, weapon is apart from the body, hair/sleeves/robe do not merge, limbs are distinct.
   A weak silhouette is redrawn, never rescued with color or VFX.
3. Proportion: mark head top, neck, shoulder line, waist, hips, elbows, wrists, knees, feet, center of
   gravity on a guide layer. Check: the grip lines up with wrist and shoulder; the pose balances.
4. Blockout: one flat color per mass, big to small: head, hair, ponytail, torso, robes, sleeves, sash,
   legs, boots, hands, weapon. Overlap for depth, keep negative spaces, no decoration.
5. Pose and camera: decide face visibility, near shoulder, feet direction, weapon foreshortening.
6. Contour: clean every edge into clusters with even stair steps; no stray pixels, no tangents between
   hair, sleeves, weapon and body. Outline color follows the material (blue-black hair, warm brown skin,
   deep blue navy cloth, cool gray ivory cloth, blue-gray metal), not pure black everywhere.
pxd: layer add guide, rect fill, ellipse fill, line, outline, ascii, lint
