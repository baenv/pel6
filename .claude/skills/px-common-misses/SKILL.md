---
name: px-common-misses
description: Faults that show up most in pixel art and the fix for each. Use when a sprite or scene looks wrong.
---
# Common misses
Find the row that matches what you see at 1x and at 4x, fix it, then look again.
1. Busy speckle in grass, rubble or crowds: join single pixels into clusters of 2 px or more with quiet gaps.
2. Tone patches as round blobs on a wall or floor: cut patches along courses, planks or blocks instead.
3. A big surface in one flat tone with marks drawn on: split it into lit tops and shaded undersides first.
4. An empty calm area (sky, water, far hill): add 2 to 3 large soft shapes; calm is not empty.
5. A flat black band at the top or bottom: give it 2 to 3 dark tones and a rim from the nearest light.
6. The same tree, rock or house again and again: change height, lean and gaps per copy, silhouette first.
7. A glow drawn as rings around a lamp: light the wall and floor near it instead; keep the lamp itself small.
8. A crude figure (capsule body, stick arms, one tone per part): rebuild on the dummy from px-human-figure.
9. A front view that is the side view squeezed: redraw it with both eyes and both legs.
10. Sliding feet: the body moved by distance but the cycle by time; lock contact feet to the ground row.
11. A loop that jumps at the seam: every motion must complete a whole number of cycles in the loop.
12. Everything swaying in step like a metronome: keep one wind, offset each thing by its position.
13. Three passes on one area without progress: stop; the fault is upstream (silhouette, values or light direction).
