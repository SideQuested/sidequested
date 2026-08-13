# sidequested

Frictionless quick-capture tool with an RPG-themed UI. Solo user, self-hosted.

> **Spec lives in ZenNotes:** `inbox/Projects/sidequested/sidequested spec.md`
> That file is the source of truth — every locked decision, design rationale, and open item. Update there when decisions move; this README just points at it.

## Status

Pre-implementation. Spec locked 2026-08-13. Workspace scaffolded; no code yet.

## v1 scope

- Todos only (capture is the highest-priority flow).
- Web client + Tauri desktop shell + Raycast extension.
- SQLite storage, Rust backend (in-process embed in Tauri).
- API key auth (single user).

## Layout

```
crates/
  sidequested-core/        # shared types (Todo, Project, API DTOs)
  sidequested-server/      # HTTP API, storage adapters, auth, idempotency
web/                       # web frontend (stack TBD: SvelteKit vs React)
desktop/                   # Tauri shell + web frontend (v1, parallel with web)
raycast/                   # Raycast extension
docs/                      # generated API docs (later)
```

## Local dev

```bash
# Build everything
cargo check --workspace

# Run the server (once implemented)
cargo run -p sidequested-server

# Start the full stack via docker compose
docker compose up
```

## License

MIT. See `LICENSE`.
