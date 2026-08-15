#!/usr/bin/env bash
set -euo pipefail

# ============================================================
# Ornix — Development Startup Script
# ============================================================
# Starts Docker Compose infrastructure, waits for services to
# be healthy, runs migrations, and launches the API server.
# ============================================================

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
COMPOSE_FILE="$PROJECT_ROOT/infrastructure/docker/docker-compose.yml"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

log()   { echo -e "${BLUE}[ornix]${NC} $1"; }
ok()    { echo -e "${GREEN}[ornix]${NC} $1"; }
warn()  { echo -e "${YELLOW}[ornix]${NC} $1"; }
err()   { echo -e "${RED}[ornix]${NC} $1"; }

# ----------------------------------------------------------
# 1. Start Docker Compose
# ----------------------------------------------------------
log "Starting Docker Compose infrastructure..."
docker compose -f "$COMPOSE_FILE" up -d

# ----------------------------------------------------------
# 2. Wait for services to be healthy
# ----------------------------------------------------------
wait_for_service() {
    local name=$1
    local port=$2
    local max_attempts=30
    local attempt=1

    log "Waiting for $name on port $port..."
    while [ $attempt -le $max_attempts ]; do
        if nc -z localhost "$port" 2>/dev/null; then
            ok "$name is ready (port $port)"
            return 0
        fi
        attempt=$((attempt + 1))
        sleep 2
    done

    err "$name did not become ready after $max_attempts attempts"
    return 1
}

wait_for_postgres() {
    local max_attempts=30
    local attempt=1
    log "Waiting for PostgreSQL..."
    while [ $attempt -le $max_attempts ]; do
        if docker compose -f "$COMPOSE_FILE" exec -T postgres pg_isready -U ornix -d ornix > /dev/null 2>&1; then
            ok "PostgreSQL is ready"
            return 0
        fi
        attempt=$((attempt + 1))
        sleep 2
    done
    err "PostgreSQL did not become ready"
    return 1
}

wait_for_postgres
wait_for_service "Redis" 6379
wait_for_service "NATS" 4222
wait_for_service "MinIO" 9000

# ----------------------------------------------------------
# 3. Run migrations
# ----------------------------------------------------------
log "Running database migrations..."
"$SCRIPT_DIR/migrate.sh"

# ----------------------------------------------------------
# 4. Start API server
# ----------------------------------------------------------
log "Starting API server..."
cd "$PROJECT_ROOT"

# Source .env if available
if [ -f "$PROJECT_ROOT/.env" ]; then
    set -a
    source "$PROJECT_ROOT/.env"
    set +a
    ok "Loaded .env"
fi

ok "API server starting on http://${API_HOST:-0.0.0.0}:${API_PORT:-3000}"
cargo run -p ornix-api &

API_PID=$!

# ----------------------------------------------------------
# 5. Show status
# ----------------------------------------------------------
echo ""
echo "========================================="
echo "  Ornix Development Environment"
echo "========================================="
echo ""
echo "  API:      http://localhost:${API_PORT:-3000}"
echo "  PostgreSQL: localhost:5432"
echo "  Redis:    localhost:6379"
echo "  NATS:     localhost:4222"
echo "  MinIO:    http://localhost:9000 (console: 9001)"
echo ""
echo "  API PID:  $API_PID"
echo ""
echo "  Press Ctrl+C to stop"
echo "========================================="
echo ""

# Graceful shutdown
cleanup() {
    echo ""
    warn "Shutting down..."
    kill $API_PID 2>/dev/null || true
    docker compose -f "$COMPOSE_FILE" stop
    ok "Stopped"
    exit 0
}

trap cleanup SIGINT SIGTERM

# Wait for API process
wait $API_PID 2>/dev/null || true
