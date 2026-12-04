---
name: pxd-storage
description: Where pxd keeps a picture and how to save, copy or export it. Use for save, backup, export questions.
---
# Storage
- A picture is a directory: `events.jsonl` (every command), `snapshot.json` (newest checkpoint) and `.lock` (one writer at a time).
- Back up or move a picture by copying the directory.
- `canvas W H` resets the picture but keeps the log, so old states stay reachable by time travel.
- PNG: `pxd render DIR --out a.png --zoom 8 [--grid] [--frame N]`.
- Sheet: `pxd export DIR --out OUT [--scale 1]` writes a sprite sheet and atlas json.
- Aseprite in: `pxd import DIR FILE.aseprite` replaces the picture; GIF or animated PNG out: `pxd anim` (see pxd-animation).
- A stale or mismatched snapshot is ignored and the log is replayed.
