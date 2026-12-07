---
name: px-scene-qa
description: Anti-flatness and visual completeness QA checklist for pixel-art scenes. Run before delivering any pel6 scene.
---
# Scene QA
Inspect both 1x and zoomed renders against every line below; fix all blockers before delivery.
1. No flat slabs: walls, towers, cliffs, ground, and clouds have tonal gradation and surface clusters (no large 1-tone fills).
2. Connected light: moon/sun, fire, windows, and magic visibly spill hue-shifted falloff onto nearby surfaces and subjects.
3. Smooth sky & bloom: celestial/horizon light radiates organically without hard rings, ruler underlines, or harsh banding.
4. Soft mist & depth: mist feathers into depth layers (no opaque ovals/bars); far, mid, and near planes separate in value.
5. Color harmony: cool shadows and warm lights connect through bridge tones; grayscale read holds up cleanly.
6. Focal hierarchy: the focal landmark/character reads immediately at 1x and thumbnail size; edges frame without competing.
7. Form & grounding: characters and props sit on surfaces with cast shadows, form shading, and varied rim thickness.
8. Pixel craft: run pxd lint; zero unintended orphans, jaggies, or doubles; intentional clusters, no stray noise.
9. Repo hygiene: keep .pxd project folders and rendered PNGs untracked in git.
Report pass/fail briefly, then offer 3-5 concrete upgrades (lighting pass, mood variant, extra detail, or GIF animation).
pxd: lint, ascii --region, render --zoom 1, render --zoom 6
