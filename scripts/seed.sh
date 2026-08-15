#!/usr/bin/env bash
set -euo pipefail

# ============================================================
# Ornix — Database Seed Runner
# ============================================================
# Checks PostgreSQL availability and runs seed SQL files.
# ============================================================

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
COMPOSE_FILE="$PROJECT_ROOT/infrastructure/docker/docker-compose.yml"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log()  { echo -e "${BLUE}[ornix]${NC} $1"; }
ok()   { echo -e "${GREEN}[ornix]${NC} $1"; }
warn() { echo -e "${YELLOW}[ornix]${NC} $1"; }
err()  { echo -e "${RED}[ornix]${NC} $1"; }

# ----------------------------------------------------------
# 1. Check if PostgreSQL is running
# ----------------------------------------------------------
log "Checking PostgreSQL..."

if ! nc -z localhost 5432 2>/dev/null; then
    err "PostgreSQL is not running on port 5432."
    err "Start it with: docker compose -f infrastructure/docker/docker-compose.yml up -d postgres"
    exit 1
fi

ok "PostgreSQL is running"

# ----------------------------------------------------------
# 2. Set DATABASE_URL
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
# 3. Run seed files
# ----------------------------------------------------------
SEED_DIR="$PROJECT_ROOT/database/seeds"

if [ ! -d "$SEED_DIR" ]; then
    err "Seed directory not found: $SEED_DIR"
    exit 1
fi

SEED_FILES=$(find "$SEED_DIR" -name '*.sql' | sort)

if [ -z "$SEED_FILES" ]; then
    warn "No seed files found in $SEED_DIR"
    exit 0
fi

log "Running seed files..."

for seed_file in $SEED_FILES; do
    log "Applying: $(basename "$seed_file")"
    psql "$DATABASE_URL" -f "$seed_file"
done

ok "Seed data loaded successfully"
