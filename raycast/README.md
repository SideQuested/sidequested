# raycast/

Raycast extension for sidequested. v1 ships with web + Raycast together.

## Status

Not scaffolded yet. Will land as a TypeScript package using Raycast's `@raycast/api`.

## Capture flow

- User triggers extension (hotkey or command).
- Form: title (required), description (optional), project (dropdown, optional), priority (1-4, default 4), tags (free text).
- On submit: `POST /api/v1/todos` with `Idempotency-Key` header.
- API key stored in Raycast preferences (`LocalStorage`).
