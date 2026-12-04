---
name: pxd-live-viewer
description: Run the pxd live viewer and drive it from agents. Use when the user wants to watch drawing live.
---
# Live viewer
1. `pxd serve PROJECT --addr 127.0.0.1:7879 [--timeout 30m]` in the background (see pxd-server); open http://127.0.0.1:7879/.
2. Draw with `pxd send ADDR --agent NAME --file x.pxd`; never `pxd run` on a project a server has open.
3. The viewer plays each script stroke by stroke; the speed menu sets instant, fast, normal or slow.
4. LIVE button and the scrub bar time-travel through the log; click a log row to see that step.
5. The page only views; commands come from the CLI or `POST /api/cmd?agent=NAME`.
6. One server serves one project: run more servers on more ports for more pictures.
7. No auth: keep it on 127.0.0.1.
