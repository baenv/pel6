---
name: pxd-limits
description: Known limits of pxd. Use before promising a feature.
---
# Limits
- A project on disk keeps its newest 20,000 to 25,000 events in memory; older ones are read from the log on demand.
- Opening a long log still parses every line; the snapshot only skips the replay.
- Right after a reopen, time travel to before the snapshot replays from event 1 (0.8 s at event 500,000).
- `/api/events` returns at most 5000 events a reply.
- Viewer tested at 48x48; 512x512 not tested in a browser.
- Lint checks jaggies and doubled pixels only on the color named `outline`.
- Animations play every frame at one `--fps`; there is no per-frame duration. GIF has no partial transparency.
- `pxd import` reads .aseprite image layers only: no blend modes, frame durations or tilemaps; at most 255 colors.
- The undo stack is shared by all agents (see pxd-layers).
- Server has no auth; one project per server; at most 64 connections at once (agents plus viewer tabs), then 503.
