---
name: px-brief-questions
description: Ask concise, opinionated creative questions before drawing (like beanfx), then end with upgrade suggestions. Use before any new pel6 drawing.
---
# Brief & gate questions
Before drawing any new scene, sprite, or prop, check which knobs the prompt leaves open:
1. Subject & focal point: main landmark/character and what must read first at 1x.
2. Mood & palette: time of day, 2-4 named color ramps (hex steps shadow->light), and key light hue.
3. Size & framing: canvas WxH, aspect ratio, camera angle, and foreground/background framing.
4. Style & shading: hard retro (crisp outline, stepped dither), 16-bit layered, or painterly hi-bit.
5. Lighting & atmosphere: key light source, glowing emitters (fire, windows, magic), and mist/weather.
Rules:
- Ask ONLY open knobs, max 4 questions per round, with 2-4 concrete options and the best one marked (Recommended).
- Explain each option in one plain line (visual effect + trade-off); never dump jargon on a short prompt.
- If the owner says "just do it", apply recommended defaults and list what you chose plus 1 alternative each.
- Write a 5-line brief + light plan (key light, shadow hue, emitters, depth layers) before the first pxd call.
- Route scenes through px-scene-pipeline, characters through px-char-pipeline, props/tiles through pxd-draw-loop.
- On delivery, show the rendered PNG, a brief QA summary, and 3-5 concrete suggested upgrades (do not apply until picked).
pxd: start drawing only after the brief is set; use color NAME #hex to lock the chosen ramps.
