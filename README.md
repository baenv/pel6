# pixel-draw

A headless pixel art engine built for AI agents, in pure Rust. Think Aseprite, but the user is an agent:
a scriptable canvas, a shared event log, lint rules for craft, and a live viewer that shows
**who did what** on one side and **the image changing in real time** on the other.

```
 agents (CLI / HTTP)            pxd serve                     browser
 ┌──────────────┐  commands   ┌────────────────┐   SSE    ┌───────────────────────────┐
 │ alice  bob … │ ──────────▶ │ canvas + log   │ ───────▶ │ who did what │ live image │
 └──────────────┘             └────────────────┘          └───────────────────────────┘
```

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/baenv/pel6/main/install.sh | sh
```

Puts a prebuilt `pxd` in `~/.local/bin` (Linux and macOS, x86_64 and arm64; the Linux binary is static). It checks
the download against the release's `SHA256SUMS`. `PXD_VERSION=v0.1.0` picks a release, `PXD_INSTALL_DIR=DIR` picks
the directory. On Windows, or to build it yourself: `cargo build --release`.

## Quick start

```bash
cargo build --release                                # or install pxd as above and drop ./target/release/
P=/tmp/hero
./target/release/pxd serve $P &                      # viewer at http://127.0.0.1:7878/
./target/release/pxd send 127.0.0.1:7878 --agent alice -e "
canvas 32 32
palette pico8
color outline #1a1020
layer add body
ellipse 16 18 6 8 blue fill
outline outline"
./target/release/pxd ascii $P                         # read exact pixels
./target/release/pxd lint $P                          # craft checks
./target/release/pxd render $P --out hero.png --zoom 12 --grid
```

`pxd anim PROJECT --out walk.gif [--scale 4] [--fps 8] [--tag NAME]` writes the frames as a looping GIF, or as
an animated PNG when `--out` ends in `.png`. A GIF keeps index 0 transparent and makes translucent colors opaque.

`pxd import PROJECT art.aseprite` replaces the picture with an Aseprite sprite: each image layer becomes a shared
layer, each cel becomes `rect` commands in the log, tags come along. Layer and cel opacity go into the color alpha;
blend modes, frame durations and tilemap layers do not import. At most 255 distinct colors.

No server needed for one agent: `pxd run PROJECT -e "..."` edits the project directly.

`pxd serve PROJECT --timeout 30m` (also `90`, `90s`, `2h`) stops the server after that long with no command; it
flushes the log and writes `snapshot.json` first. Without `--timeout` the server runs until killed.

## Design

- **The log is the document.** A project directory holds `events.jsonl`: one line per command with
  agent, text, result, layer, bounding box and the changed pixels. The canvas is the replay of that log,
  so undo, time travel (`/api/state?upto=N`) and the "who did what" panel come from the same data.
- **Indexed color.** Pixels are palette indices (0 is transparent). Recolor a named color and every
  pixel that uses it changes. Colors are named (`skin`), `#hex` or an index.
- **Layers belong to agents, and so do cursors.** `layer add NAME` makes a layer only that agent can draw on
  (`shared` opts out). Each agent has its own current layer and frame, so one agent selecting a layer never
  moves another's. Two agents cannot overwrite each other, and undo only reverts your own work.
- **Region locks for shared layers.** On a `shared` layer, `lock X Y W H` reserves a region for one agent on every
  frame: another agent's stroke that reaches into it fails whole, and so does an undo that would change it.
  `unlock` releases the agent's locks on its current layer. `/api/state` lists the locks.
- **Fail fast, readable errors.** A script stops at the first failing statement and says why.
- **Built to be read by a model.** `pxd ascii` prints a region one character per pixel with rulers
  and a color legend; `pxd lint` reports craft problems; errors name the fix.
- **Bounded memory.** Undo keeps at most 200 groups and 1M pixel changes. The log keeps only the bounding box
  of big edits on disk, and pixel detail only for the newest 5000 events in memory. A project on disk holds its
  newest 20,000 to 25,000 events in memory and reads older pages from `events.jsonl` through a sparse offset index. Canvas checkpoints every
  1000 events (thinned to at most 64) make time travel replay a short tail. The newest one is also written
  to `snapshot.json`, so opening a project replays only the events after it. A torn last line from a crash is
  dropped and trimmed on open.
- **Light viewer traffic.** Each pixel command's event carries an exact patch (`[x, y, flattened index]`), so
  the viewer repaints only the changed cells. Structural commands (`layer`, `frame`, `color`, `canvas`) make it
  refetch the state once.
- **Std-only server.** HTTP and Server-Sent Events on `std::net`, no async runtime. Binds to
  `127.0.0.1` by default and has no authentication: do not expose it to a network you do not trust.

## Commands

`pxd help` prints the full command language. In short:

| Group | Commands |
| --- | --- |
| Setup | `canvas`, `color`, `palette pico8\|gameboy` |
| Structure | `layer add\|use\|show\|hide\|move`, `frame add\|dup\|use`, `tag`, `lock X Y W H`, `unlock` |
| Draw | `px`, `line`, `rect`, `ellipse`, `fill`, `dither`, `gradient` |
| Edit | `replace`, `outline` (`scope=all` wraps all layers), `mirror` (`rect=X,Y,W,H` for a region), `shift`, `clear`, `undo` |
| Stamps | `copy NAME X Y W H` saves a region, `paste NAME X Y [flip=x\|y\|xy]` draws it again |

Statements are separated by newlines or `;`. Lines starting with `//` are comments.

## Lint

`ORPHAN` (floating pixel), `LOW_CONTRAST` (touching colors under 10 apart in brightness),
`EDGE` (art touching the border), `OUTLINE_GAP`, `DOUBLE` (a stair step drawn two pixels thick) and `JAGGY`
(a run 2 or more pixels shorter than both neighbours in a staircase), these three only when a color is named `outline`,
`UNUSED_COLOR`, `TOO_MANY_COLORS` (`--max-colors`). A clean drawing prints `clean`.

## HTTP API

| Route | Purpose |
| --- | --- |
| `GET /` | the viewer |
| `POST /api/cmd?agent=NAME` | body is a script; returns `{ok, events}` |
| `GET /api/state?frame=&upto=` | canvas as palette indices; `upto` rewinds |
| `GET /api/events?since=N` | the log, at most 5000 events a reply (ask again with the last `seq`). Also `tail=M` (newest M) and `before=N&limit=M` (older page); returns `{events, total}` |
| `GET /api/stream?since=N` | Server-Sent Events, one event per command |
| `GET /api/png?zoom=&grid=&upto=` | rendered image; the zoom is lowered until the image fits 4096x4096 pixels |
| `GET /api/ascii?region=x,y,w,h` | text dump |

## Measured

On one cloud machine, release build: 0.76 MB binary; a 179-statement script runs in 3.5 ms; one HTTP
command takes 0.3 ms (about 3,400 commands/s across 8 agents); the idle server uses 2.5 MB.

On a MacBook, with a 1M-event log (147 MB on disk): the server opens in 0.8 s and holds 10 MB, a page of old
events comes back from disk in a few ms, and a command takes 7 ms because each script is synced to disk. Time
travel is a short replay from a checkpoint the running server made; right after a reopen only the snapshot
checkpoint exists, so a rewind to before it replays from the start (0.8 s for event 500,000).

One process writes a project at a time (a `.lock` file in the directory): while `pxd serve` has it open,
`pxd run` on the same directory is refused, so send commands through `pxd send`. `ascii`, `lint`, `render`,
`export` and `log` only read and work alongside a server. Each script is synced to disk before its reply.

## Develop

```bash
cargo test --release && cargo clippy --release --all-targets -- -D warnings && cargo fmt --check
```

## Release

Set `version` in `Cargo.toml`, then push a matching tag: `git tag v0.1.0 && git push origin v0.1.0`.
`.github/workflows/release.yml` builds the four targets and publishes the release that `install.sh` downloads.

## License

MIT
