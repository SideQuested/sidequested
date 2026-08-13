//! Storage layer. v1 ships the SQLite adapter via `sqlx::SqlitePool`.
//!
//! Why sqlx over rusqlite: rusqlite's `Connection` uses `RefCell` internally,
//! which is `!Sync`. Sharing it across Axum's async tasks requires `Arc<Mutex<_>>`,
//! which serializes all DB access. `sqlx::SqlitePool` is `Send + Sync` natively
//! and gives us connection pooling for free. Same SQL, async-friendly.

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;

use crate::config::StorageConfig;
use crate::error::ServerError;

/// Open the configured storage backend. v1: SQLite only.
pub async fn open(cfg: &StorageConfig) -> Result<SqlitePool, ServerError> {
    match cfg.backend.as_str() {
        "sqlite" => open_sqlite(&cfg.path).await,
        other => Err(ServerError::Config(format!(
            "unknown storage backend: {}",
            other
        ))),
    }
}

async fn open_sqlite(path: &str) -> Result<SqlitePool, ServerError> {
    // Ensure parent directory exists for file-backed SQLite (skip ":memory:").
    if path != ":memory:" {
        if let Some(parent) = std::path::Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    ServerError::Storage(format!("create_dir_all({:?}): {}", parent, e))
                })?;
            }
        }
    }

    let opts = if path == ":memory:" {
        // Shared-cache so multiple pool connections see the same in-memory DB.
        SqliteConnectOptions::new()
            .filename("file::memory:?cache=shared")
            .create_if_missing(true)
            .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
            .foreign_keys(true)
            .synchronous(sqlx::sqlite::SqliteSynchronous::Normal)
    } else {
        // Ensure parent directory exists for file-backed SQLite.
        if let Some(parent) = std::path::Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    ServerError::Storage(format!("create_dir_all({:?}): {}", parent, e))
                })?;
            }
        }

        SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
            .foreign_keys(true)
            .synchronous(sqlx::sqlite::SqliteSynchronous::Normal)
    };

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .min_connections(1)
        .connect_with(opts)
        .await
        .map_err(|e| ServerError::Storage(format!("connect sqlite: {}", e)))?;

    Ok(pool)
}

/// Embedded SQL migrations. Run on every boot. Idempotent (CREATE IF NOT EXISTS).
pub async fn migrate(pool: &SqlitePool) -> Result<(), ServerError> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            description TEXT,
            color TEXT,
            sort_order REAL NOT NULL DEFAULT 0,
            is_archived INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS todos (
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
            is_archived INTEGER NOT NULL DEFAULT 0
        );

        CREATE INDEX IF NOT EXISTS todos_project_idx ON todos(project_id);
        CREATE INDEX IF NOT EXISTS todos_status_idx  ON todos(status);
        CREATE INDEX IF NOT EXISTS todos_due_idx     ON todos(due_date);

        INSERT OR IGNORE INTO projects (id, title, description, sort_order, created_at, updated_at)
        VALUES (
            'prj_inbox',
            'Inbox',
            'Your incoming quest log.',
            -1.0,
            strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
            strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        );
        "#,
    )
    .execute(pool)
    .await
    .map_err(|e| ServerError::Storage(format!("migrate: {}", e)))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_open_in_memory() {
        let pool = open(&StorageConfig {
            backend: "sqlite".to_string(),
            path: ":memory:".to_string(),
        })
        .await
        .expect("open in-memory");
        migrate(&pool).await.expect("migrate");
        let title: String =
            sqlx::query_scalar("SELECT title FROM projects WHERE id = 'prj_inbox'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(title, "Inbox");
    }

    #[tokio::test]
    async fn test_unknown_backend_errors() {
        let err = open(&StorageConfig {
            backend: "postgres".to_string(),
            path: "/tmp/x.db".to_string(),
        })
        .await;
        assert!(err.is_err());
    }
}
