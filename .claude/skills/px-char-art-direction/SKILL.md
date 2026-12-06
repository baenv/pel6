---
name: px-char-art-direction
description: Write the game's art bible and style reference sheet before drawing any character. Use at the start of a game or style.
---
# Art direction
Write `design/art-bible.md` in the game's art folder (outside the repo); it must be approved before any sprite.
1. Target look in one sentence, plus three things it must not look like (e.g. anime art shrunk to pixels).
2. Sprite size, camera, and head-to-body ratio per body class (chibi 2-3, stylized 4-5, heroic 6+).
3. Shape language per class, faction and realm (e.g. sword cultivators: long verticals and sharp tapers;
   body cultivators: blocks; demonic sects: hooks and asymmetry).
4. Palette system: master palette size, ramps of 3-4 tones per material, hue shift (shadows cooler, lights
   warmer), saturation ceiling, darkest and lightest values reserved for outline and glints.
5. Light: one direction for the whole game, and where cast shadows fall.
6. Outline rule: thickness, color per material, where the line lightens or breaks.
7. Rendering recipe per material: hair, skin, cloth, leather, metal, jade (px-char-render).
8. Detail density: smallest allowed cluster and how many detail tiers survive at game size.
9. VFX language: what spirit root, technique and realm change in shape and color.
Then draw one style reference sheet: a finished bust, a row of material swatches, the palette, an outline sample.
Every later character is compared with this sheet. To change the style, change the bible first.
