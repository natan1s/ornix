#!/usr/bin/env bash
set -euo pipefail

# ============================================================
# Ornix — Database Migration Runner
# ============================================================
# Checks PostgreSQL availability, sets DATABASE_URL, and
# runs sqlx migrations.
# ============================================================

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
COMPOSE_FILE="$PROJECT_ROOT/infrastructure/docker/docker-compose.yml"

RED='\033[0;31m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m'

log() { echo -e "${BLUE}[ornix]${NC} $1"; }
ok()  { echo -e "${GREEN}[ornix]${NC} $1"; }
err() { echo -e "${RED}[ornix]${NC} $1"; }

# ----------------------------------------------------------
# 1. Check if PostgreSQL is running
# ----------------------------------------------------------
log "Checking PostgreSQL..."

if ! nc -z localhost 5432 2>/dev/null; then
    warn "PostgreSQL is not running on port 5432. Starting Docker Compose..."
    docker compose -f "$COMPOSE_FILE" up -d postgres

    log "Waiting for PostgreSQL..."
    for i in $(seq 1 30); do
        if docker compose -f "$COMPOSE_FILE" exec -T postgres pg_isready -U ornix -d ornix > /dev/null 2>&1; then
            ok "PostgreSQL is ready"
            break
        fi
        if [ "$i" -eq 30 ]; then
            err "PostgreSQL did not become ready"
            exit 1
        fi
        sleep 2
    done
else
    ok "PostgreSQL is running on port 5432"
fi

# ----------------------------------------------------------
# 2. Set DATABASE_URL from .env or default
# ----------------------------------------------------------
if [ -z "${DATABASE_URL:-}" ]; then
    if [ -f "$PROJECT_ROOT/.env" ]; then
        DATABASE_URL=$(grep '^DATABASE_URL=' "$PROJECT_ROOT/.env" | cut -d'=' -f2-)
        log "Loaded DATABASE_URL from .env"
    else
        DATABASE_URL="postgres://ornix:ornix_dev@localhost:5432/ornix"
        warn "Using default DATABASE_URL: $DATABASE_URL"
    fi
fi

export DATABASE_URL

# ----------------------------------------------------------
# 3. Run sqlx migrations
# ----------------------------------------------------------
log "Running migrations with DATABASE_URL=$DATABASE_URL"

cd "$PROJECT_ROOT"

if command -v sqlx &>/dev/null; then
    sqlx migrate run --source database/migrations
else
    # Fall back to psql if sqlx CLI is not installed
    warn "sqlx CLI not found. Using psql to apply migrations..."
    for migration in database/migrations/*.sql; do
        log "Applying: $(basename "$migration")"
        psql "$DATABASE_URL" -f "$migration"
    done
fi

ok "Migrations complete"
