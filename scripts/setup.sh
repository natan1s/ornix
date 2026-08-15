#!/usr/bin/env bash
set -euo pipefail

# ============================================================
# Ornix — Initial Project Setup
# ============================================================
# Checks prerequisites, installs dependencies, builds the
# Rust workspace, starts infrastructure, and seeds data.
# ============================================================

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
COMPOSE_FILE="$PROJECT_ROOT/infrastructure/docker/docker-compose.yml"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log()   { echo -e "${BLUE}[ornix]${NC} $1"; }
ok()    { echo -e "${GREEN}[ornix]${NC} $1"; }
warn()  { echo -e "${YELLOW}[ornix]${NC} $1"; }
err()   { echo -e "${RED}[ornix]${NC} $1"; }

check_command() {
    if command -v "$1" &>/dev/null; then
        local version=$($@ 2>&1 | head -1)
        ok "Found $1: $version"
        return 0
    else
        err "Missing: $1 — please install before continuing"
        return 1
    fi
}

echo ""
echo "========================================="
echo "  Ornix — Project Setup"
echo "========================================="
echo ""

ERRORS=0

# ----------------------------------------------------------
# 1. Check prerequisites
# ----------------------------------------------------------
log "Checking prerequisites..."

check_command rustc --version || ERRORS=$((ERRORS + 1))
check_command cargo --version || ERRORS=$((ERRORS + 1))
check_command node --version || ERRORS=$((ERRORS + 1))
check_command pnpm --version || ERRORS=$((ERRORS + 1))
check_command docker --version || ERRORS=$((ERRORS + 1))
check_command docker compose version || ERRORS=$((ERRORS + 1))

if [ $ERRORS -gt 0 ]; then
    err "Missing $ERRORS prerequisites. Please install them and re-run."
    exit 1
fi

# ----------------------------------------------------------
# 2. Create .env from example if needed
# ----------------------------------------------------------
if [ ! -f "$PROJECT_ROOT/.env" ]; then
    warn "No .env file found. Creating from .env.example..."
    cp "$PROJECT_ROOT/.env.example" "$PROJECT_ROOT/.env"
    ok "Created .env — review and update values as needed"
else
    ok "Found existing .env"
fi

# Source .env
set -a
source "$PROJECT_ROOT/.env"
set +a

# ----------------------------------------------------------
# 3. Install frontend dependencies
# ----------------------------------------------------------
log "Installing frontend dependencies..."
cd "$PROJECT_ROOT"
pnpm install
ok "Frontend dependencies installed"

# ----------------------------------------------------------
# 4. Build Rust workspace
# ----------------------------------------------------------
log "Building Rust workspace (this may take a while on first run)..."
cargo build
ok "Rust workspace built"

# ----------------------------------------------------------
# 5. Start Docker Compose
# ----------------------------------------------------------
log "Starting Docker Compose infrastructure..."
docker compose -f "$COMPOSE_FILE" up -d

# Wait for PostgreSQL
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

# Wait for other services
log "Waiting for Redis..."
for i in $(seq 1 20); do
    if nc -z localhost 6379 2>/dev/null; then
        ok "Redis is ready"
        break
    fi
    sleep 2
done

log "Waiting for NATS..."
for i in $(seq 1 20); do
    if nc -z localhost 4222 2>/dev/null; then
        ok "NATS is ready"
        break
    fi
    sleep 2
done

# ----------------------------------------------------------
# 6. Run migrations
# ----------------------------------------------------------
log "Running database migrations..."
"$SCRIPT_DIR/migrate.sh"
ok "Migrations complete"

# ----------------------------------------------------------
# 7. Seed development data
# ----------------------------------------------------------
log "Seeding development data..."
"$SCRIPT_DIR/seed.sh"
ok "Seed data loaded"

# ----------------------------------------------------------
# 8. Next steps
# ----------------------------------------------------------
echo ""
echo "========================================="
echo "  Setup Complete!"
echo "========================================="
echo ""
echo "  Next steps:"
echo ""
echo "  1. Start the API server:"
echo "     $ ./scripts/dev.sh"
echo ""
echo "  2. Or start the API manually:"
echo "     $ cargo run -p ornix-api"
echo ""
echo "  3. Start the web frontend:"
echo "     $ pnpm dev:web"
echo ""
echo "  4. Start the desktop app:"
echo "     $ pnpm dev:desktop"
echo ""
echo "  Infrastructure:"
echo "    PostgreSQL:  localhost:5432"
echo "    Redis:       localhost:6379"
echo "    NATS:        localhost:4222"
echo "    MinIO:       http://localhost:9000"
echo ""
echo "========================================="
