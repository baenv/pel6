---
name: pxd-layers
description: Layer ownership, cursors and draw order in pxd. Use when layers overlap wrong or a draw is refused.
---
# Layers
- `layer add NAME [shared]`: new layer on top, owned by you unless shared.
- `layer use|show|hide NAME`: your cursor only; other agents keep theirs.
- `layer move NAME up|down|top|bottom|below OTHER|above OTHER`: change draw order (owner only).
- Back hair, capes, far arm: own layer, then `layer move it below body`.
- "owned by X" error: add your own layer or ask X for a shared one.
- On a shared layer, `lock X Y W H` keeps a region yours on every frame; `unlock` frees your locks on that layer.
- "locked by X" error: your stroke reached into X's region and was taken back whole; draw outside it.
- `undo` uses one stack for the whole picture: if another agent drew last, your undo fails.
