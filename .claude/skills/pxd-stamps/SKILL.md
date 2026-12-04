---
name: pxd-stamps
description: Reuse a drawn part with copy and paste stamps in pxd. Use for repeated or symmetric parts.
---
# Stamps
- `copy NAME X Y W H`: save a region of the current layer; `scope=all` saves the flattened picture.
- `paste NAME X Y`: draw it; transparent pixels are skipped.
- `flip=x|y|xy`: mirrored copy (left and right eyes, hands, feet).
- `mode=replace`: also write the transparent pixels (erase under it).
- `mirror x rect=X,Y,W,H`: mirror only a region instead of the whole layer.
- Stamps live in the picture, so every agent can paste them; `canvas` clears them.
