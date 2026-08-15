# Build stage
FROM rust:1.83-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
COPY services/agent/ ./services/agent/
COPY modules/ ./modules/

RUN cargo build --release -p ornix-agent

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/ornix-agent /app/ornix-agent

# Create releases directory
RUN mkdir -p /app/releases

CMD ["/app/ornix-agent"]
