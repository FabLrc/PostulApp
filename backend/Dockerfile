# ============================================================
# Stage 1: Builder
# ============================================================
FROM rust:1.88-slim AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Cache dependencies
COPY Cargo.toml ./
RUN mkdir -p src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release 2>/dev/null || true && rm -f src/main.rs

# Build app
COPY . .
RUN cargo build --release

# ============================================================
# Stage 2: Runtime
# ============================================================
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates libssl3 curl && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/postulapp /app/postulapp
COPY --from=builder /app/migrations /app/migrations

RUN mkdir -p /app/uploads

EXPOSE 8000

CMD ["/app/postulapp"]

# ============================================================
# Stage 3: Development (cargo run avec source montée en volume)
# ============================================================
FROM rust:1.88-slim AS development

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

WORKDIR /app

EXPOSE 8000

CMD ["cargo", "run"]

