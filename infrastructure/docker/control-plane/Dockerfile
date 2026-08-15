# Build stage
FROM rust:1.83-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
COPY services/control-plane/ ./services/control-plane/
COPY modules/ ./modules/

RUN cargo build --release -p ornix-control-plane

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/ornix-control-plane /app/ornix-control-plane

EXPOSE 3001

CMD ["/app/ornix-control-plane"]
