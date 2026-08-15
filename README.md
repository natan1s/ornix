# Ornix

**Operational Resource Nexus** — a modular, high-performance ERP platform built for the operational era.

Ornix is an open-source ERP platform with multi-tenant architecture, offline capabilities, and a Discord-like shared storage model. Built with Rust, React, Next.js, and PostgreSQL.

---

## 🚀 Quick Start

### Prerequisites

| Tool | Version | Install |
|---|---|---|
| **Rust** | 1.80+ | https://rustup.rs |
| **Node.js** | 22+ | https://nodejs.org or NVM |
| **pnpm** | 11+ | `npm install -g pnpm` |
| **Docker** | 24+ | https://docs.docker.com/get-docker/ |
| **Docker Compose** | 2.20+ | Included with Docker Desktop |
| **PostgreSQL Client** | 16+ | `sudo apt-get install postgresql-client` |

### 1. Clone the Repository

```bash
git clone https://github.com/ornix/ornix.git
cd ornix
```

### 2. Install Dependencies

```bash
# Install Rust dependencies
cargo build

# Install frontend dependencies
pnpm install
```

### 3. Start Infrastructure

```bash
# Start PostgreSQL, Redis, NATS, MinIO
sudo docker compose -f infrastructure/docker/docker-compose.yml up -d
```

### 4. Setup Database

```bash
# Run migrations
PGPASSWORD=ornix_dev psql -h localhost -U ornix -d ornix \
  -f database/migrations/00000000000000_initial.sql

# Seed development data (optional)
PGPASSWORD=ornix_dev psql -h localhost -U ornix -d ornix \
  -f database/seeds/dev.sql
```

### 5. Start API Server

```bash
# Option A: Direct
DATABASE_URL="postgres://ornix:ornix_dev@localhost:5432/ornix" \
REDIS_URL="redis://localhost:6379" \
NATS_URL="nats://localhost:4222" \
API_HOST=0.0.0.0 API_PORT=3000 \
JWT_SECRET=ornix-dev-secret \
./target/debug/ornix-api

# Option B: systemd (recommended for development)
systemctl --user enable ornix-api
systemctl --user start ornix-api
```

### 6. Start Web Frontend

```bash
# Option A: Direct
cd apps/web
pnpm build
PORT=3001 npx next start

# Option B: systemd (recommended for development)
systemctl --user enable ornix-web
systemctl --user start ornix-web
```

### 7. Verify

```bash
# API Health
curl http://localhost:3000/health/live
# → {"service":"ornix-api","version":"0.1.0","status":"alive"}

# Web Frontend
curl -s -o /dev/null -w "%{http_code}" http://localhost:3001
# → 200
```

### 8. Open in Browser

- **Web App**: http://localhost:3001
- **API Health**: http://localhost:3000/health/live
- **MinIO Console**: http://localhost:9001 (login: `ornix` / `ornix_dev_key`)

---

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        ORNIX PLATFORM                           │
│                                                                 │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐         │
│  │   Control   │    │   Release   │    │    Ornix    │         │
│  │   Plane     │───▶│   Registry  │───▶│    Agent    │         │
│  └─────────────┘    └─────────────┘    └─────────────┘         │
│         │                  │                  │                 │
│         └──────────────────┼──────────────────┘                 │
│                            ▼                                    │
│                    ┌─────────────┐                              │
│                    │  Rust Core  │                              │
│                    │  Axum/Tokio │                              │
│                    └──────┬──────┘                              │
│                           │                                     │
│    ┌──────────────────────┼──────────────────────┐              │
│    │                      │                      │              │
│    ▼                      ▼                      ▼              │
│ ┌──────┐            ┌────────┐            ┌────────┐            │
│ │ Web  │            │Desktop │            │ Mobile │            │
│ │Next.js│            │ Tauri  │            │ Tauri  │            │
│ │React │            │  React │            │  React │            │
│ └──┬───┘            └───┬────┘            └───┬────┘            │
│    │                    │                    │                  │
│    └────────────────────┼────────────────────┘                  │
│                         ▼                                       │
│    ┌────────────────────────────────────────┐                  │
│    │           PostgreSQL / Redis / NATS    │                  │
│    └────────────────────────────────────────┘                  │
│                                                                 │
│  Shared Storage: Device-local + Server relay (Discord-like)    │
│  MinIO: System-level only (exports, backups, artifacts)         │
└─────────────────────────────────────────────────────────────────┘
```

## 📁 Repository Structure

```
ornix/
├── apps/
│   ├── web/                    # Next.js 15 + React 19 + ROI UI
│   ├── desktop/                # Tauri 2 + React (desktop app)
│   └── mobile/                 # Tauri 2 + React (mobile app)
│
├── services/
│   ├── api/                    # Axum API server (main backend)
│   ├── control-plane/          # Tenant/deployment/node management
│   ├── registry/               # Release registry with artifact signing
│   ├── worker/                 # Background job worker
│   ├── scheduler/              # Scheduled jobs
│   └── agent/                  # Deployment agent
│
├── crates/                     # Shared Rust crates
│   ├── domain/                 # Core domain types
│   ├── database/               # SQLx pool, transactions, repositories
│   ├── auth/                   # OIDC, JWT, sessions, device auth
│   ├── tenant/                 # Tenant context, RLS, isolation
│   ├── permissions/            # RBAC evaluator, cache
│   ├── crypto/                 # SHA-256, HMAC, AES-256-GCM, Ed25519
│   ├── events/                 # NATS event bus, outbox pattern
│   ├── storage/                # S3, shared cache, relay, validate, quota
│   ├── sync/                   # Sync queue, device, conflict, offline
│   ├── registry-client/        # Registry API client
│   ├── protocol/               # API types, error codes, release manifest
│   ├── config/                 # Config loading, SharedStorageConfig
│   └── observability/          # Tracing, metrics, request ID
│
├── modules/                    # ERP domain modules
│   ├── accounting/             # Account, Journal, Ledger, Tax
│   ├── inventory/              # Product, Stock, Warehouse, Movement
│   ├── sales/                  # Customer, Order, Invoice, Payment
│   ├── purchasing/             # Supplier, PO, GoodsReceipt, Invoice
│   ├── crm/                    # Contact, Lead, Opportunity, Activity
│   └── hr/                     # Employee, Department, Leave, Attendance
│
├── packages/                   # Shared TypeScript packages
│   ├── ui/                     # @ornix/ui — ROI UI components + custom
│   ├── api-client/             # @ornix/api-client — HTTP client
│   ├── schemas/                # @ornix/schemas — Validation schemas
│   ├── auth/                   # @ornix/auth — React auth context
│   ├── config/                 # @ornix/config — Environment config
│   └── utils/                  # @ornix/utils — Format, validation, platform
│
├── database/
│   ├── migrations/             # SQL migrations
│   ├── seeds/                  # Development seed data
│   └── fixtures/               # Test fixtures
│
├── infrastructure/
│   ├── docker/                 # Docker Compose + Dockerfiles
│   ├── terraform/              # Infrastructure as Code
│   └── ansible/                # Configuration management
│
├── scripts/                    # Development scripts
├── docs/                       # Documentation
└── .github/workflows/          # CI/CD pipelines
```

## 🛠️ Technology Stack

| Layer | Technology |
|---|---|
| **Backend** | Rust, Axum, Tokio, SQLx |
| **Web** | Next.js 15, React 19, ROI UI, Base UI |
| **Desktop** | Tauri 2, React 19 |
| **Mobile** | Tauri 2, React 19 |
| **Styling** | Tailwind CSS, CSS Modules |
| **Animation** | Motion (framer-motion) |
| **Database** | PostgreSQL 16 |
| **Cache** | Redis 7 |
| **Events** | NATS JetStream |
| **Object Storage** | MinIO (system-level only) |
| **Cryptography** | ring (SHA-256, HMAC, AES-256-GCM, Ed25519) |
| **Container** | Docker, Docker Compose |
| **CI/CD** | GitHub Actions |

## 🔧 Development Commands

### Rust

```bash
# Build workspace
cargo build

# Check for errors
cargo check --workspace

# Run tests
cargo test --workspace

# Format code
cargo fmt

# Lint
cargo clippy

# Audit dependencies
cargo audit

# Build release
cargo build --release
```

### Frontend

```bash
# Install dependencies
pnpm install

# Build all packages
pnpm build

# Build web app only
cd apps/web && pnpm build

# Start dev server (Next.js)
cd apps/web && pnpm dev

# Start production server
cd apps/web && pnpm start

# Type check
pnpm typecheck

# Lint
pnpm lint

# Format
pnpm format
```

### Database

```bash
# Run migrations
PGPASSWORD=ornix_dev psql -h localhost -U ornix -d ornix \
  -f database/migrations/00000000000000_initial.sql

# Seed data
PGPASSWORD=ornix_dev psql -h localhost -U ornix -d ornix \
  -f database/seeds/dev.sql

# Connect to database
PGPASSWORD=ornix_dev psql -h localhost -U ornix -d ornix

# Reset database
PGPASSWORD=ornix_dev psql -h localhost -U ornix -d postgres \
  -c "DROP DATABASE IF EXISTS ornix;" \
  -c "CREATE DATABASE ornix;"
```

### Docker

```bash
# Start infrastructure
sudo docker compose -f infrastructure/docker/docker-compose.yml up -d

# Stop infrastructure
sudo docker compose -f infrastructure/docker/docker-compose.yml down

# View logs
sudo docker compose -f infrastructure/docker/docker-compose.yml logs -f

# Restart specific service
sudo docker compose -f infrastructure/docker/docker-compose.yml restart postgres
```

### Systemd Services (Development)

```bash
# API Server
systemctl --user start ornix-api
systemctl --user stop ornix-api
systemctl --user restart ornix-api
systemctl --user status ornix-api

# Web Frontend
systemctl --user start ornix-web
systemctl --user stop ornix-web
systemctl --user restart ornix-web
systemctl --user status ornix-web

# Enable auto-start on login
systemctl --user enable ornix-api
systemctl --user enable ornix-web
```

## 📊 Services & Ports

| Service | Port | Description |
|---|---|---|
| **Ornix API** | 3000 | Main backend API |
| **Web Frontend** | 3001 | Next.js production server |
| **PostgreSQL** | 5432 | Database |
| **Redis** | 6379 | Cache & rate limiting |
| **NATS** | 4222 | Event bus (JetStream) |
| **NATS Monitor** | 8222 | NATS HTTP monitoring |
| **MinIO** | 9000 | Object storage (system-level) |
| **MinIO Console** | 9001 | MinIO web console |

## 🔐 Security

- **Authentication**: OIDC/OAuth 2.1 with PKCE
- **Authorization**: RBAC with centralized permission evaluation
- **Tenant Isolation**: PostgreSQL RLS + application-level filtering
- **File Storage**: Discord-like model — files on device, metadata on server
- **Artifact Signing**: Ed25519 signatures for release artifacts
- **Encryption**: AES-256-GCM for local storage, TLS for transit
- **Audit Trail**: Immutable audit events for all business operations

See [SECURITY_THREAT_MODEL.md](./SECURITY_THREAT_MODEL.md) for comprehensive security analysis.

## 📚 Documentation

- [Architecture Overview](./docs/architecture/overview.md)
- [Control Plane Design](./docs/architecture/control-plane.md)
- [Release Platform](./docs/architecture/release-platform.md)
- [Database Schema](./docs/database/schema.md)
- [API Reference (OpenAPI)](./docs/api/openapi.yaml)
- [Deployment Guide](./docs/deployment/README.md)
- [Security Overview](./docs/security/README.md)
- [Operations Guide](./docs/operations/README.md)

### Architecture Decision Records

- [ADR-001: Rust Backend](./docs/decisions/ADR-001-rust-backend.md)
- [ADR-002: Monorepo](./docs/decisions/ADR-002-monorepo.md)
- [ADR-003: PostgreSQL](./docs/decisions/ADR-003-postgresql.md)
- [ADR-004: SQLx not ORM](./docs/decisions/ADR-004-sqlx-not-orm.md)
- [ADR-005: Modular Monolith](./docs/decisions/ADR-005-modular-monolith.md)
- [ADR-006: NATS Event Bus](./docs/decisions/ADR-006-nats-event-bus.md)
- [ADR-007: Release Registry](./docs/decisions/ADR-007-release-registry.md)
- [ADR-008: Offline Sync](./docs/decisions/ADR-008-offline-sync.md)

## 🚢 Deployment

### Local Development

```bash
# Full stack
sudo docker compose up -d
systemctl --user start ornix-api
systemctl --user start ornix-web
```

### Docker Compose (Production-like)

```bash
# Build and run all services
sudo docker compose -f infrastructure/docker/docker-compose.yml up -d
```

### Production

See [Deployment Guide](./docs/deployment/README.md) for production deployment instructions.

## 🧪 Testing

```bash
# Rust tests
cargo test --workspace

# Frontend tests
cd apps/web && pnpm test

# Integration tests (requires Docker)
cargo test --features integration
```

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'feat: add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📄 License

This project is licensed under the MIT OR Apache-2.0 License — see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- [ROI UI](https://roiui.com/) — Beautiful React component library
- [Base UI](https://base-ui.com/) — Accessible component primitives
- [shadcn/ui](https://ui.shadcn.com/) — Component registry system
- [Tauri](https://tauri.app/) — Cross-platform app framework
- [Axum](https://github.com/tokio-rs/axum) — Rust web framework
- [SQLx](https://github.com/launchbadge/sqlx) — Rust SQL toolkit

---

**Ornix** — Operational Resource Nexus. Built for the operational era. 🚀
