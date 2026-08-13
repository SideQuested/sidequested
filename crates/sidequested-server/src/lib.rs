//! sidequested server library. The `run()` function is the binary entry point;
//! Tauri desktop embed uses `run_embedded()` which spawns the server in-process
//! without binding to a TCP port (Tauri commands talk to the router directly).

pub mod config;
pub mod error;
pub mod storage;

use std::net::SocketAddr;

use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use sqlx::SqlitePool;
use tracing_subscriber::EnvFilter;

/// Run the standalone server: load config, init storage, migrate, bind, serve.
pub fn run() {
    init_tracing();

    let config = match config::Config::load() {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("failed to load config: {}", e);
            std::process::exit(1);
        }
    };

    tracing::info!(
        "sidequested v{} starting on {}",
        env!("CARGO_PKG_VERSION"),
        config.bind_addr
    );

    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            tracing::error!("failed to build tokio runtime: {}", e);
            std::process::exit(1);
        }
    };

    runtime.block_on(async move {
        let pool = match storage::open(&config.storage).await {
            Ok(p) => p,
            Err(e) => {
                tracing::error!("failed to open storage: {}", e);
                std::process::exit(1);
            }
        };

        if let Err(e) = storage::migrate(&pool).await {
            tracing::error!("migration failed: {}", e);
            std::process::exit(1);
        }

        let app = build_router().with_state(pool);

        let addr: SocketAddr = config
            .bind_addr
            .parse()
            .expect("bind_addr must be valid host:port");
        let listener = match tokio::net::TcpListener::bind(addr).await {
            Ok(l) => l,
            Err(e) => {
                tracing::error!("failed to bind {}: {}", addr, e);
                std::process::exit(1);
            }
        };
        tracing::info!("listening on {}", addr);
        if let Err(e) = axum::serve(listener, app).await {
            tracing::error!("server error: {}", e);
        }
    });
}

/// Build the Axum router. State is the SqlitePool; routes attach as they land.
pub fn build_router() -> Router<SqlitePool> {
    Router::new().route("/health", get(health))
}

async fn health(State(pool): State<SqlitePool>) -> impl IntoResponse {
    // Cheap liveness probe: confirm a SELECT round-trips.
    let ok = sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(&pool)
        .await
        .is_ok();
    Json(json!({
        "status": if ok { "ok" } else { "degraded" },
        "version": env!("CARGO_PKG_VERSION"),
        "storage": "sqlite",
    }))
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}
