# Multi-stage Dockerfile for NotYetDone server with bundled web UI

# Stage 1: Build the web frontend
FROM node:20-slim AS web-builder
WORKDIR /app/src/web
COPY src/web/package*.json ./
RUN npm ci || npm install
COPY src/web/ ./
RUN npm run build

# Stage 2: Build the Rust server binary
FROM rust:bookworm AS rust-builder
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libpq-dev \
    libssl-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY src/crates/ src/crates/

# Copy the built UI assets into src/web/dist so rust-embed bundles it
COPY --from=web-builder /app/src/web/dist ./src/web/dist

# Build the release binaries with bundle-ui enabled
RUN cargo build --release -p nyd-cli -p nyd-server --features nyd-cli/bundle-ui,nyd-server/bundle-ui

# Stage 3: Minimal production runtime image
FROM debian:bookworm-slim
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends \
    libpq5 \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/* \
    && mkdir -p /data

COPY --from=rust-builder /app/target/release/nyd /usr/local/bin/nyd
COPY --from=rust-builder /app/target/release/nyd-server /usr/local/bin/nyd-server

ENV NYD_BIND_ADDR=0.0.0.0:4000 \
    NYD_DB_URL=sqlite:///data/nyd.db \
    NYD_SERVE_UI=1 \
    NYD_ENABLE_GRAPHIQL=0 \
    NYD_ALLOW_REGISTRATION=true

VOLUME ["/data"]
EXPOSE 4000

HEALTHCHECK --interval=5s --timeout=5s --retries=5 --start-period=5s \
    CMD curl -f http://localhost:4000/health || exit 1

ENTRYPOINT ["/usr/local/bin/nyd-server"]
CMD ["serve"]
