#!/usr/bin/env bash
set -euo pipefail

# ============================================================
# Ornix — OpenAPI Client Generator
# ============================================================
# Generates TypeScript API client from docs/api/openapi.yaml
# using openapi-generator-cli. Output goes to
# packages/api-client/src/generated/
# ============================================================

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
OPENAPI_SPEC="$PROJECT_ROOT/docs/api/openapi.yaml"
OUTPUT_DIR="$PROJECT_ROOT/packages/api-client/src/generated"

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
# 1. Check if OpenAPI spec exists
# ----------------------------------------------------------
if [ ! -f "$OPENAPI_SPEC" ]; then
    err "OpenAPI spec not found: $OPENAPI_SPEC"
    err "Create the spec file first, then re-run this script."
    exit 1
fi

ok "Found OpenAPI spec: $OPENAPI_SPEC"

# ----------------------------------------------------------
# 2. Check if openapi-generator-cli is installed
# ----------------------------------------------------------
GENERATOR_CMD=""

if command -v openapi-generator-cli &>/dev/null; then
    GENERATOR_CMD="openapi-generator-cli"
    ok "Found openapi-generator-cli"
elif command -v npx &>/dev/null; then
    GENERATOR_CMD="npx @openapitools/openapi-generator-cli"
    warn "Using npx to run openapi-generator-cli (may be slow on first run)"
else
    err "openapi-generator-cli not found."
    err "Install it with: npm install -g @openapitools/openapi-generator-cli"
    err "Or use npx: npx @openapitools/openapi-generator-cli"
    exit 1
fi

# ----------------------------------------------------------
# 3. Clean output directory
# ----------------------------------------------------------
if [ -d "$OUTPUT_DIR" ]; then
    log "Cleaning output directory: $OUTPUT_DIR"
    rm -rf "$OUTPUT_DIR"
fi

mkdir -p "$OUTPUT_DIR"

# ----------------------------------------------------------
# 4. Run generation
# ----------------------------------------------------------
log "Generating TypeScript API client..."

$GENERATOR_CMD generate \
    -i "$OPENAPI_SPEC" \
    -g typescript-fetch \
    -o "$OUTPUT_DIR" \
    --additional-properties=supportsES6=true,typescriptThreePlus=true,prependFormOrBodyParameters=true

ok "API client generated to: $OUTPUT_DIR"

# ----------------------------------------------------------
# 5. Post-generation cleanup
# ----------------------------------------------------------
# Remove generated files we don't need
rm -f "$OUTPUT_DIR/.openapi-generator"* 2>/dev/null || true
rm -f "$OUTPUT_DIR/git_push.sh" 2>/dev/null || true

ok "Done! Import the generated client from packages/api-client/src/generated/"
