---
name: px-scene-pipeline
description: End-to-end pipeline for rich, atmospheric pixel-art scenes with lighting, color transitions, and QA. Use for any scene, landscape, interior, or key art.
---
# Scene pipeline
Run every phase in order, even for short prompts; never stop at flat geometric blockout.
1. Brief & questions (px-brief-questions): resolve open knobs; lock a 5-line brief and light plan.
2. Palette & bridges (px-palette): build hue-shifted depth ramps (cool shadow -> warm light) plus transition tones.
3. Depth blockout: lay out layers back to front (sky, far, mid, mist, fg, focal, fx); render and check 3-value read.
4. Form & surface pass (px-light-texture, px-buildings, px-backgrounds): break every flat fill > 8 px with
   gradient mask=opaque, directional volume planes, architectural details, and organic pixel clusters.
5. Light, bloom & atmosphere (px-atmosphere-light): radial sky glow, feathered dithered mist (level=4/8/12),
   light spill and bounce from every emitter onto nearby stone, ground, props, and character rims.
6. Focal polish: sharpen focal silhouette, add storytelling props, particles, and varied rim thickness (0-2 px).
7. QA & fix (px-scene-qa): run pxd lint, inspect 1x and zoomed renders, fix all flat-slab or isolated-light failures.
8. Deliver: final high-zoom PNG, QA notes, and 3-5 concrete suggested upgrades (px-brief-questions).
Rules:
- Type every pxd command by hand in small batches; never generate commands with a script.
- Inspect a rendered preview after phases 3, 5, and 7; never ship an uninspected render.
