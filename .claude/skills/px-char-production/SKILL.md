---
name: px-char-production
description: Character stages 13 to 15: directions, animation sets and export QA. Use with px-char-pipeline after the master sprite is approved.
---
# Character production stages
13. Directions (4 or 8: S, SE, E, NE, N, NW, W, SW): redraw what the angle changes (face and eye
    visibility, hair and sleeve overlap, robe front or back, weapon foreshortening, feet, shadow).
    Lock across views: height, bounding box, head size, hairstyle, outfit length, palette, weapon size,
    pixel scale, pivot and ground contact.
14. Animation, key poses before in-betweens. Typical counts: idle 4-8, walk 6-8, run 6-8, attack 4-8,
    skill 6-12, hurt 2-4, death 6-10; timing matters more than count.
    Walk: contact, down, passing, up, then the other side. Attack: anticipation, wind-up, strike,
    follow-through, recovery. Keep proportions, grip, hair and cloth volume and the foot pivot stable;
    no pixel flicker; VFX peaks on the hit frame.
15. Export and QA: correct canvas and bounds, transparent background, one pixel scale, no blur, palette
    documented, same pivot in every frame, views match, loops close, consistent file names, tested in
    the game on real backgrounds.
Suggested folders: design/, master/, directional/, animation/, layers/, qa/ (outside the repo).
pxd: frame dup, tag, anim --tag, export --scale, paste flip=x
