---
name: px-tiny-retro
description: Tiny and retro sprites (8x8 to 16x16, few colors). Use for 8-bit looks or minimal sizes.
---
# Tiny retro
Steps:
1. Grid of 8x8 or 16x16, 3 colors plus transparent per sprite, shared by sets.
2. Keep only the key features (hat, weapon, eyes); one pixel can be an eye.
3. Round shapes as blobs; outlines optional at this size.
4. Animate with 2 frames per action; change timing instead of adding frames.
5. Reuse frames: crouch as jump, walk frame as idle, palette swaps for variants.
6. Hit flash: alternate a tinted and an inverted frame.
7. Shrinking a bigger design: redraw at the small size, do not downscale.
8. Fit motion to the grid: jumps, knockback and stairs in whole or half tiles.
pxd: canvas 16 16, palette gameboy, px, frame dup, replace, mirror
