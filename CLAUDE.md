# CLAUDE.md

pixel-draw (`pxd`): headless pixel art engine for AI agents, pure Rust (edition 2021; deps png, serde, serde_json).
Code map and contributor rules: `AGENTS.md`. Full docs: `README.md`.

## Setup

```bash
cargo build --release                      # binary: ./target/release/pxd
sh install.sh                              # or: prebuilt pxd from the latest release into ~/.local/bin
cargo test --release && cargo clippy --release --all-targets -- -D warnings && cargo fmt --check   # gate
```

## Commands

```bash
pxd run PROJECT -e "SCRIPT"                # edit a project directly (one agent, no server)
pxd serve PROJECT --addr 127.0.0.1:7879    # live viewer + HTTP API (7878, the default, may be taken)
pxd send 127.0.0.1:7879 --agent NAME -e "SCRIPT" | --file F.pxd
pxd ascii PROJECT --region x,y,w,h         # read exact pixels
pxd lint PROJECT                           # craft checks
pxd render PROJECT --out a.png --zoom 8    # PNG
pxd export PROJECT --out DIR               # sprite sheet + atlas json
pxd anim PROJECT --out a.gif --fps 8       # looping GIF, or animated PNG with --out a.png; --tag NAME for one range
pxd import PROJECT FILE.aseprite           # replace the picture with an Aseprite sprite
pxd log PROJECT --last 20                  # who did what
pxd help                                   # the whole command language
```

## Definitions

- Project: a directory with `events.jsonl` (one line per command, the source of truth) and `snapshot.json`
  (newest checkpoint, so open replays only the tail). No image is stored; render or export to get one.
- Canvas: indexed color, index 0 is transparent, colors are named (`color skin #f0b896`). Max side 512.
- Layer: owned by the agent that added it (`shared` opts out); drawn bottom to top in creation order
  until `layer move`. Each agent has its own current layer and frame.
- Frame: an animation frame, not a separate picture. One project is one picture.
- Stamp: a region saved with `copy` and drawn with `paste`.

## Drawing rule

Draw by hand with pxd commands: write each statement yourself, send a few at a time, read `pxd ascii` and
render between steps. Never write a generator script (Python, Rust, shell or any language) that emits commands.
Missing a shape (curve, polygon)? Build it from `line`, `fill`, `ellipse`, `copy`/`paste`, or ask for a new command.

## Skills

Start any new drawing with `px-brief-questions` (gate questions + suggested upgrades), then route scenes to `px-scene-pipeline` (+ `px-atmosphere-light`, `px-scene-qa`) and characters to `px-char-pipeline`.
`.claude/skills/pxd-*`: how to use the tool (draw loop, layers, stamps, viewer, storage, animation, limits).
`.claude/skills/px-*`: short drawing recipes by topic (fundamentals, characters, scenes, lighting, tiles, props, effects).

## Learned rules

- Keep only commands, setup, and basic definitions in CLAUDE.md, and move harder content into separate skills of under 20 lines each.
- When asked to draw or create a visual, draw it manually (e.g., write SVG or markup directly) instead of generating it with Python.
- Never stage or commit the result output; keep result files untracked in git.
