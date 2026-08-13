//! sidequested server binary.
//!
//! Standalone HTTP server. Can also be embedded as a library by Tauri desktop app.
//! For embed, see `lib.rs`.

fn main() {
    sidequested_server::run();
}
