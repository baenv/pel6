# Changelog

## Unreleased

Added
- `install.sh` and a release workflow: a pushed `v*` tag publishes prebuilt binaries for Linux and macOS.
- `pxd import PROJECT FILE.aseprite`: read an Aseprite sprite into a project as ordinary log events.
- `pxd anim`: export the frames as a looping GIF or an animated PNG, whole picture or one tag.
- `lock X Y W H` and `unlock`: reserve part of a shared layer for one agent.
- Lint rules `JAGGY` and `DOUBLE` for the color named `outline`.
- Property tests for replay and the parser (`tests/property.rs`).

Changed
- A project has one writer at a time (`.lock`); `ascii`, `lint`, `render`, `export`, `anim` and `log` open it read-only.
- The log is synced to disk after every script, about 7 ms a command.
- Only the newest 20,000 to 25,000 events stay in memory; older ones are read from the log on demand.
- `/api/events` returns at most 5000 events a reply; the server answers 503 past 64 live connections.
- `/api/png` and `pxd render` lower the zoom to stay within 4096x4096 pixels.
- Numbers past 32768 are refused and big shapes are clipped to the canvas.
- An `undo N` that cannot revert every group reverts none.
