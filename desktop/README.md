# desktop/

Tauri shell for sidequested. Same web frontend as `../web/` runs inside the webview.

## Status

Not scaffolded yet. v1 ships in parallel with web.

## Architecture options

- **Embedded server:** the Rust server runs in-process inside Tauri commands. No TCP bind, no IPC.
- **External server:** the desktop app points at a separately-running server via env var (`SIDEQ_SERVER_URL`).
- **Both:** default embedded, override via env var if user prefers an external server.

TBD — Tauri shell structure decision is open. See [spec §Desktop UI](../../inbox/Projects/sidequested/sidequested%20spec.md).
