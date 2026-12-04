# Working on pixel-draw

Pure Rust, edition 2021, dependencies: `png`, `serde`, `serde_json`. Keep it that way: no async runtime.

- `src/doc.rs` canvas, palette, layers, undo. `src/script.rs` the command language (`exec_inner` dispatches; one function per command).
- `src/project.rs` event log and replay. `src/lint.rs` craft checks. `src/render.rs` PNG, ASCII, sheet, GIF, APNG.
- `src/aseprite.rs` .aseprite reader (with its own zlib inflate) that emits a pxd script for `pxd import`.
- `src/server.rs` HTTP + SSE. `web/viewer.html` the live viewer, embedded with `include_str!`.
- Replay must stay deterministic: a command's effect may depend only on the doc and the agent name.
- A new command updates `script::HELP`, the README table and gets a unit test. A new lint rule gets a test for hit and miss.
- Gate before every commit: `cargo test --release && cargo clippy --release --all-targets -- -D warnings && cargo fmt --check`.

## Drawing with it (for agents)

0. Draw by hand: type every statement yourself. No script in any language may generate the commands.
1. `layer add NAME` first; you can only draw on layers you own.
2. Define colors by name with `color`, keep to a small palette, name one color `outline` to enable the outline check.
3. After each step run `pxd ascii PROJECT --region x,y,w,h` to read the exact pixels, and `pxd lint PROJECT` before you finish.
4. Prefer high-level commands (`outline`, `mirror`, `gradient`, `dither`) over single pixels.
