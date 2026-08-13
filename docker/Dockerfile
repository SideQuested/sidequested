# Multi-stage build for sidequested server.
# Final image: ~50MB (distroless + ca-certificates + the binary).

FROM rust:1.80-bookworm AS builder
WORKDIR /build

# Cache deps separately from source.
COPY Cargo.toml Cargo.lock ./
COPY crates/sidequested-core/Cargo.toml crates/sidequested-core/
COPY crates/sidequested-server/Cargo.toml crates/sidequested-server/
RUN mkdir -p crates/sidequested-core/src crates/sidequested-server/src && \
    echo "fn main(){}" > crates/sidequested-core/src/lib.rs.tmp && \
    echo "" > crates/sidequested-core/src/lib.rs && \
    echo "fn main(){}" > crates/sidequested-server/src/main.rs && \
    echo "" > crates/sidequested-server/src/lib.rs && \
    cargo build --release --workspace && \
    rm -rf crates/sidequested-core/src crates/sidequested-server/src

# Real build.
COPY crates/ crates/
RUN touch crates/sidequested-core/src/lib.rs crates/sidequested-server/src/lib.rs crates/sidequested-server/src/main.rs && \
    cargo build --release -p sidequested-server --locked

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates wget \
    && rm -rf /var/lib/apt/lists/*

# Non-root user for runtime.
RUN useradd -r -u 10001 -m -d /data -s /usr/sbin/nologin sidequested

WORKDIR /app
COPY --from=builder /build/target/release/sidequested /usr/local/bin/sidequested

# Data dir for SQLite, owned by sidequested user.
RUN mkdir -p /data && chown -R sidequested:sidequested /data
USER sidequested
VOLUME ["/data"]
EXPOSE 3030

HEALTHCHECK --interval=30s --timeout=5s --retries=3 \
    CMD wget -qO- http://127.0.0.1:3030/health || exit 1

ENTRYPOINT ["/usr/local/bin/sidequested"]
