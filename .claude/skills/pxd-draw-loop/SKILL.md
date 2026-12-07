---
name: pxd-draw-loop
description: Draw a sprite or scene with pxd step by step and check it. Use for any new drawing.
---
# Draw loop
Type every statement by hand and send small batches (5 to 30); never generate commands with a script.
0. Run px-brief-questions first to clarify open knobs; route scenes to px-scene-pipeline, characters to px-char-pipeline.
1. Pick a project dir outside /tmp (macOS may wipe /tmp): `~/art/<name>`.
2. `canvas W H`, then name hue-shifted ramps + bridge tones (`color`), plus `outline` if outlined.
3. `layer add NAME` per depth/part (`sky`, `far`, `mid`, `mist`, `fg`, `focal`, `fx`); draw only on your own layers.
4. Block silhouettes and 3-value depth first (`ellipse fill`, `rect fill`), then inspect via `pxd render`.
5. Form & surface pass: break flat fills > 8 px with `gradient mask=opaque`, directional planes, and pixel clusters.
6. Light & atmosphere pass (`px-atmosphere-light`): radial glow, emitter light spill/bounce, feathered dithered mist.
7. Check parts with `pxd ascii PROJECT --region x,y,w,h`, run `outline`, then `pxd lint` + `px-scene-qa`.
8. Deliver `pxd render PROJECT --out a.png --zoom 6`, brief QA summary, and 3-5 concrete suggested upgrades.
