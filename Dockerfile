# Stage 1: Build
FROM rust:1.85-slim AS builder
WORKDIR /app
# Install build deps
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
# Cache deps
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src
# Actual build
COPY src/ src/
COPY config/ config/
RUN touch src/main.rs && cargo build --release

# Stage 2: Runtime with Chromium
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    chromium \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/kovax-mcp /usr/local/bin/kovax-mcp

ENV KOVAX_BACKEND=cdp
ENV KOVAX_TRANSPORT=http
ENV KOVAX_PORT=3000
ENV KOVAX_BIND=0.0.0.0
ENV CHROME_BIN=/usr/bin/chromium

EXPOSE 3000
ENTRYPOINT ["kovax-mcp"]