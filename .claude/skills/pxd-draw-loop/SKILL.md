---
name: pxd-draw-loop
description: Draw a sprite with pxd step by step and check it. Use for any new drawing.
---
# Draw loop
Type every statement by hand and send small batches (5 to 30); never generate commands with a script.
1. Pick a project dir outside /tmp (macOS may wipe /tmp): `~/art/<name>`.
2. `canvas W H`, then name 4 to 12 colors with `color`; name one `outline`.
3. `layer add NAME` per part (shadow, body, face, hair); you can only draw on your own layers.
4. Block big shapes first (`ellipse fill`, `rect fill`), details last.
5. Draw half and `mirror x from=left`; break symmetry afterwards with a few pixels.
6. After each part: `pxd ascii PROJECT --region x,y,w,h` to read exact pixels.
7. `outline outline` per layer or `scope=all`, then `pxd lint PROJECT` until clean.
8. `pxd render PROJECT --out a.png --zoom 8` and look at it.
