# sidequested

> *"sidequested" — past participle of "to sidequest." The act of catching a flying thought mid-task and stashing it before returning to the main quest.*

Frictionless quick-capture tool with an RPG-themed UI. Solo user, self-hosted.

- **Name:** `sidequested`
- **Repo:** https://github.com/SideQuested/sidequested
- **License:** MIT
- **Status:** Pre-implementation. Spec locked 2026-08-13. Workspace scaffolded; API endpoints and clients not yet implemented.

## What's in the box

**Vocabulary** (used throughout the UI, the schema, and the API):

| Concept       | Term            |
|---------------|-----------------|
| Todo          | **quest**       |
| Project       | **questline**   |
| Low-priority  | **sidequest** (priority 4) |
| Main view     | **quest log**   |
| User          | **adventurer**  |
| Notes (post-v1) | **lore** / **codex** |
| Attachments (post-v1) | **stash** |

## v1 scope

**In:**
- Quests (todos) — capture is the highest-priority flow.
- Questlines (projects) — first-class entities.
- Web client + Tauri desktop shell + Raycast extension, all three in v1.
- SQLite storage, Rust backend, single-user API-key auth.

**Out (post-v1):**
- Notes / lore.
- Attachments / stash.
- Markdown viewer/editor.
- Subtask UI (`parent_id` exists in the schema; UI ignores it).
- Multi-user, anything beyond API-key auth.
- Mobile clients.
- Time tracking, calendar, integrations.

## Architecture

- **Server is source of truth.** Clients are dumb renderers.
- Server runs **standalone** (Docker / VM) **OR embedded inside the Tauri desktop app** (in-process Rust lib, no IPC, no sidecar).
- Single-user, single API key (no JWT). `Authorization: Bearer *** on every request except `GET /health`.
- Idempotency-Key header on all POSTs that create a resource (Raycast retries on network blips — without this, double-capture is a real bug on day one).

## Stack

- **Backend:** Rust + Axum + sqlx (SQLite).
- **Desktop:** Tauri. Same web frontend in a webview; same Rust binary hosts the embedded server.
- **Web frontend:** TBD — SvelteKit vs React. RN reuse story tilts React; SvelteKit is faster to build web-only. Will be locked when the web client lands.
- **Raycast extension:** TypeScript via `@raycast/api`.

## Storage

v1 ships a single storage backend: **SQLite** via `sqlx::SqlitePool`.

- Single file (`sidequested.db`), WAL mode, foreign keys on.
- Migrations run on every boot, idempotent (`CREATE TABLE IF NOT EXISTS`).
- The virtual `prj_inbox` is auto-inserted on first boot.

Post-v1 adapters planned: **Postgres + MinIO** for hosted multi-instance, **file-system markdown** for notes (ZenNotes-compatible).

### Schema

```sql
CREATE TABLE projects (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  description TEXT,
  color TEXT,
  sort_order REAL DEFAULT 0,
  is_archived INTEGER DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE todos (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  description TEXT,
  priority INTEGER NOT NULL DEFAULT 4,
  status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open','done')),
  project_id TEXT NOT NULL REFERENCES projects(id),
  due_date TEXT,
  tags TEXT NOT NULL DEFAULT '[]',
  order_rank REAL,
  parent_id TEXT REFERENCES todos(id),
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  completed_at TEXT,
  is_archived INTEGER DEFAULT 0
);

CREATE INDEX todos_project_idx ON todos(project_id);
CREATE INDEX todos_status_idx  ON todos(status);
CREATE INDEX todos_due_idx     ON todos(due_date);
```

- **IDs:** nanoid with type prefix — `todo_a8B3xQ`, `prj_a8B3xQ`, `note_a8B3xQ`. The virtual inbox has the fixed id `prj_inbox`.
- **Booleans:** stored as `INTEGER` (0/1).
- **Tags:** stored as a JSON array string.
- **Timestamps:** RFC 3339 with offset (`2026-08-14T17:00:00+01:00`).
- **Server-assigned fields** (id, created_at, updated_at, completed_at) are never accepted in request bodies.

### Models

**Project (questline):**

| Field         | Type    | Notes                                      |
|---------------|---------|--------------------------------------------|
| id            | string  | Server-assigned; `prj_inbox` for inbox    |
| title         | string  | Required                                   |
| description   | string? |                                            |
| color         | string? |                                            |
| sort_order    | real    | For drag-to-reorder                        |
| is_archived   | bool    | Soft archive                               |
| created_at    | ts      | Server-assigned                            |
| updated_at    | ts      | Server-assigned                            |

The virtual `prj_inbox` is created on first boot and never appears in the project list UI. Renaming or deleting `prj_inbox` is rejected (400). Every todo has a non-null `project_id`; the default is `prj_inbox`. **Code never branches on "no project" as a separate case.**

**Todo (quest):**

| Field         | Type    | Notes                                                |
|---------------|---------|------------------------------------------------------|
| id            | string  | Server-assigned                                      |
| title         | string  | Required                                             |
| description   | string? |                                                      |
| priority      | 1-4     | Default 4 (Low). See table below.                    |
| status        | enum    | `open` \| `done`                                     |
| project_id    | string  | Always set; defaults to `prj_inbox`                  |
| tags          | string[]| Flat list                                            |
| due_date      | ts?     | RFC 3339 with offset                                 |
| order_rank    | real?   | Manual sort within project; null = created_at order |
| parent_id     | string? | Subtasks; UI v1 ignores                              |
| created_at    | ts      | Server-assigned                                      |
| updated_at    | ts      | Server-assigned                                      |
| completed_at  | ts?     | Set when status flips to `done`                      |
| is_archived   | bool    | Soft delete                                          |

**Priorities:**

| # | Name   | Color  | UI label  |
|---|--------|--------|-----------|
| 1 | Urgent | red    | Urgent    |
| 2 | High   | orange | High      |
| 3 | Medium | yellow | Medium    |
| 4 | Low    | blue   | Low (default) |

Default = 4 (Low). **Capture-first** — don't force priority decisions at capture time.

## API contract (v1)

All endpoints require `Authorization: Bearer *** except `GET /health`. All responses are JSON. Errors use the shape `{"error":"code","message":"human readable"}`.

### Health

```
GET /health
  → 200 { "status":"ok", "version":"x.y.z", "storage":"sqlite" }
```

### Todos

```
GET    /api/v1/todos
  Query (all optional):
    project_id, status, tag (repeatable, AND-filtered),
    due_before, due_after, priority, search,
    limit  (default 100, max 500)
    offset (default 0)
  → 200 { "todos": [Todo, ...], "total": N, "limit": N, "offset": N }
  Default sort: order_rank ASC NULLS LAST, created_at DESC.

POST   /api/v1/todos
  Body: { title (req), description?, priority?, project_id?, tags?, due_date?, parent_id?, order_rank? }
  Header: Idempotency-Key (optional, UUID ok)
  → 201 { "todo": Todo }
  → 400 if title empty.

GET    /api/v1/todos/{id}              → 200 { "todo": Todo } | 404
PATCH  /api/v1/todos/{id}              → 200 { "todo": Todo } | 404  (body: any subset of mutable fields)
POST   /api/v1/todos/{id}/complete     → 200 { "todo": Todo }  (idempotent — repeated calls don't change completed_at)
POST   /api/v1/todos/{id}/uncomplete   → 200 { "todo": Todo }
DELETE /api/v1/todos/{id}              → 204  (soft delete — sets is_archived=1)
```

### Projects

```
GET    /api/v1/projects?include_archived=false
  → 200 { "projects": [Project, ...] }
  (Inbox is always present in the response even with zero other projects.)

POST   /api/v1/projects
  Body: { title (req), description?, color?, sort_order? }
  Header: Idempotency-Key (optional)
  → 201 { "project": Project }

GET    /api/v1/projects/{id}            → 200 | 404
PATCH  /api/v1/projects/{id}            → 200 | 400  (rename of prj_inbox forbidden)
POST   /api/v1/projects/{id}/archive    → 200
POST   /api/v1/projects/{id}/unarchive  → 200
DELETE /api/v1/projects/{id}            → 204  (permanent — prj_inbox → 400)
```

### Tags

```
GET    /api/v1/tags
  → 200 { "tags": [{ "name": "groceries", "count": 12 }, ...] }
  Sorted by count DESC, then name ASC.
```

### Bulk (placeholders — v1 returns 501)

```
POST /api/v1/todos/bulk-complete  → 501
POST /api/v1/todos/bulk-delete    → 501
POST /api/v1/todos/bulk-move      → 501
```

### Idempotency

- Header `Idempotency-Key: *** applies to all POSTs that create a resource.
- Cache key: `(api_key, route, idempotency_key)`.
- Same key + same body → cached response, **200 instead of 201**.
- Same key + different body → **409** `{"error":"idempotency_key_reused_with_different_body"}`.
- No header → normal flow.
- v1 cache: **in-memory**, 24h TTL. Lost on restart. Future: `idempotency_keys` table for durability.

### Search

v1 covers `title + description + tags + project_name`. Case-insensitive substring match.

`project_name` is denormalized into the search index — not stored on the todo. UI consumers would join anyway; the API ships it joined for ergonomics.

### Manual sort

`order_rank` is a `float`. Default sort puts `NULL` last, falls back to `created_at DESC`. Drag-to-reorder inserts the moved quest at the midpoint between neighbors; float64 precision is fine for solo scale. FTS5 is a post-v1 upgrade when substring search feels slow.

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
# Build
cargo check --workspace

# Run the server
SIDEQ_CONFIG=./config.toml cargo run -p sidequested-server

# Or via docker compose
docker compose up
```

Config: `config.toml` for structure, env vars (`SIDEQ_*`) for overrides. See `config.toml.example` and `.env.example`.

Generate an API key with `openssl rand -hex 32` and put it in `SIDEQ_AUTH__API_KEY` (env) or `auth.api_key` (TOML). If neither is set, the server auto-generates a key on first boot and prints it to logs.

## Design rationale (the "why")

### Why SQLite for v1

We started with file-system markdown for ZenNotes compatibility, then switched. Todos are structured records, not prose. SQLite gives free transactions, indexes, and FTS5 later — no torn-write risk, no per-project mutex, no FS watcher keeping an in-memory cache in sync. Migration to Postgres later is 1:1 schema translation. Tauri embed is cleaner: shared `sqlx` connection pool, no FS watching, no cache invalidation. The "open the dir in ZenNotes" benefit only matters for **notes** (post-v1). When notes ship, *they* get the FS adapter. Todos stay in SQLite. Two adapters, one server, different tables — that's the pluggable storage paying off.

### Why Rust over Go

Tauri can embed the Rust server in-process. Shared types between HTTP handlers and Tauri commands, no IPC, no sidecar process lifecycle. With Go, "embed in Tauri" means spawning the binary as a sidecar — works, but uglier. Trade-off: slower compile times, async Rust footguns. Worth it for the long-term embed story.

### Why server is source of truth

Solo user. Conflict resolution machinery is overkill. The Raycast extension and web app both need a server anyway; making the server authoritative is the simpler design. Future mobile is still a thin client talking to the server.

### Why API key over JWT

Single user, no expiry needed, Raycast just stores it. JWT adds signing/refresh/expiry machinery for zero benefit here.

### Why nanoid with type prefix

Cleaner on disk: `2026-08-13-buy-milk-todo_a8B3xQ.md` reads itself. Readable in URLs and logs. Type is obvious from the prefix. Not sortable — but we sort by `created_at` or `order_rank`, not by id, so nothing lost.

### Why 4 priorities, not 6

Six levels meant every UI surface (Raycast picker, web dropdown, future mobile, markdown frontmatter, search filter) handles 6. Overfitting for a capture tool. 4 (Urgent/High/Medium/Low) matches Todoist mental model. Default = Low (4) — capture-first.

### Why default project is virtual

Every todo has a non-null `project_id`. `prj_inbox` is the default and never appears in the project list UI. Code never branches on "no project."

### Why soft delete only

Reversible beats irreversible. `is_archived` flag hides from default views. Auto-purge (e.g. done + 30 days old) is post-v1 if at all.

### Why bulk endpoints as 501

Documents the on-deck API surface so it's obvious they're planned, not missing. Lets the UI render "coming soon" without surprise 404s when those features get built.

### Why Idempotency-Key now

Raycast retries on network blips. Without idempotency, double-capture is a real bug on day one. 5-minute decision now; refactor later is painful because every POST that creates a resource needs the wiring.

### Why TOML config + env override

TOML config provides structure. Env vars override per-deploy fields and secrets. Matches the `docker compose` + `.env` patterns. Twelve-factor friendly.

### Why no FTS in v1

Substring LIKE on title+desc+tags+project_name is fine for solo scale. FTS5 (or Postgres `tsvector` later) is a post-v1 upgrade when substring feels slow.

### Why no attachments in v1

Todos don't need them for the core capture flow. MinIO/S3 setup, content-hash dedup, upload endpoints, UI for picking files — all cost. None ship anything useful on day one. Field exists in schema, is always null/empty, no code path touches it.

## Open items

- **Web frontend stack:** SvelteKit vs React. Not yet decided. (RN reuse story tilts React; SvelteKit is faster to build web-only.)
- **Tauri shell structure:** same web frontend in webview; server embedded in-process OR pointed at external server via env var. TBD.
- **Raycast extension specifics:** `POST /api/v1/todos` with title from input; stores API key in Raycast preferences. Form fields TBD.
- **Auth key bootstrap:** auto-generate and print to logs on first boot if not configured. TBD.
- **SQLite migrations:** `sqlx::migrate!` or embedded SQL on boot. TBD.
- **Bulk operations:** not yet decided whether to include in v1.
- **Mobile:** explicitly deferred until stack decision lands.

## License

MIT. See [`LICENSE`](./LICENSE).
