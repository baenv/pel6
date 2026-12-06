---
name: px-char-production
description: Directional sprites and animation sets for an approved master sprite, with consistency locks. Use after style QA passes.
---
# Character production
Directions (4 or 8: S, SE, E, NE, N, NW, W, SW):
1. Redraw what the angle changes: face and eye visibility, hair and sleeve overlap, garment front or back,
   weapon foreshortening, feet, shadow. Mirror only if the design is symmetric.
2. Locked across views: height, bounding box, head size, hairstyle, outfit length, palette, weapon size, pivot.
3. Check all views in a ring at 1x, then run px-char-qa.
Animation (idle, walk, run, attack, skill, hurt, death):
4. Key poses first, approved as silhouettes; in-betweens only after the keys pass.
5. Move the center of gravity; a whole layer shifted by one pixel is a placeholder, not an idle.
6. Redraw hair, sleeves, capes and hems per frame so they trail the body by one or two frames.
7. Walk: contact, down, passing, up, then the other side. Attack: anticipation, wind-up, strike,
   follow-through, recovery; VFX peaks on the hit frame.
8. Keep grip, proportions and volumes constant; compare each frame with the master for flicker.
9. Typical counts: idle 4-8, walk and run 6-8, attack 4-8, skill 6-12, hurt 2-4, death 6-10.
pxd: frame dup, tag, anim --tag, export --scale, paste flip=x
