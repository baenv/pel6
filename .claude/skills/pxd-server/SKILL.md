---
name: pxd-server
description: Start, check, time out and stop a pxd server. Use when an agent opens a live viewer or sends commands over HTTP.
---
# Server
1. Pick a free port: `lsof -iTCP:7879 -sTCP:LISTEN`; 7878, the default, may be taken. One server per project.
2. Start it in the background: `pxd serve PROJECT --addr 127.0.0.1:7879 --timeout 30m`.
3. `--timeout` (90, 90s, 30m, 2h) stops the server after that long with no command; without it the server runs forever.
4. Only `POST /api/cmd` (what `pxd send` uses) resets the timer; an open viewer tab does not keep it alive.
5. On timeout it flushes `events.jsonl`, writes `snapshot.json` and exits 0 with "project saved, server stopped".
6. Killed without the timeout, no command is lost: the log is synced to disk after every script; only the snapshot may lag.
7. Check it: `curl -s -o /dev/null -w "%{http_code}" http://127.0.0.1:7879/` gives 200.
8. Send while it runs: `pxd send 127.0.0.1:7879 --agent NAME -e "..."`; `pxd run` on the same project is refused while the server holds its `.lock`.
9. Idle cost: 0% CPU, a few MB; each open tab gets a keepalive line every 15 s.
10. Stop it early: kill the background task, or `kill $(lsof -tiTCP:7879 -sTCP:LISTEN)`.
