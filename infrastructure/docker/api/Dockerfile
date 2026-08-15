# Build stage
FROM rust:1.83-bookworm AS builder

WORKDIR /app

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
COPY services/api/ ./services/api/
COPY modules/ ./modules/

# Build release binary
RUN cargo build --release -p ornix-api

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/ornix-api /app/ornix-api

# Create cache directory
RUN mkdir -p /tmp/ornix-cache

EXPOSE 3000

CMD ["/app/ornix-api"]
