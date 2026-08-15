# Deployment Guide

## Local Development

### Prerequisites

| Tool | Version | Purpose |
|---|---|---|
| Rust | 1.80+ | Backend services and shared crates |
| Node.js | 20+ | Frontend applications |
| pnpm | 9+ | Package manager |
| Docker | 24+ | Infrastructure services |
| Docker Compose | 2.20+ | Multi-container orchestration |

### Quick Start

```bash
# Clone the repository
git clone https://github.com/ornix/ornix.git
cd ornix

# Run the setup script (checks prerequisites, installs deps, starts infra, seeds data)
./scripts/setup.sh

# Start the development environment (infra + API server)
./scripts/dev.sh

# In a separate terminal, start the web frontend
pnpm dev:web
```

### Manual Setup

If you prefer to run each step manually:

```bash
# 1. Install frontend dependencies
pnpm install

# 2. Build Rust workspace
cargo build

# 3. Start infrastructure
docker compose -f infrastructure/docker/docker-compose.yml up -d

# 4. Run migrations
./scripts/migrate.sh

# 5. Seed development data
./scripts/seed.sh

# 6. Start the API server
cargo run -p ornix-api

# 7. Start the web app
pnpm dev:web
```

### Environment Variables

Copy `.env.example` to `.env` and update values:

```bash
cp .env.example .env
```

Key variables:

| Variable | Default | Description |
|---|---|---|
| `DATABASE_URL` | `postgres://ornix:ornix_dev@localhost:5432/ornix` | PostgreSQL connection string |
| `REDIS_URL` | `redis://localhost:6379` | Redis connection string |
| `NATS_URL` | `nats://localhost:4222` | NATS connection string |
| `MINIO_ENDPOINT` | `http://localhost:9000` | MinIO endpoint |
| `MINIO_ACCESS_KEY` | `ornix` | MinIO access key |
| `MINIO_SECRET_KEY` | `ornix_dev_key` | MinIO secret key |
| `OIDC_ISSUER_URL` | `http://localhost:8080/realms/ornix` | OIDC provider URL |
| `JWT_SECRET` | `changeme-in-production` | JWT signing secret |
| `API_HOST` | `0.0.0.0` | API listen address |
| `API_PORT` | `3000` | API listen port |

### Development Data

The seed script creates two tenants with sample data:

1. **Demo Corp** (`demo-corp`) — Admin user: `admin@demo-corp.com`
2. **Acme Oil** (`acme-oil`) — Admin user: `boss@acme-oil.com`

## Docker Compose

### Development Stack

The development infrastructure is defined in `infrastructure/docker/docker-compose.yml`:

| Service | Port | Purpose |
|---|---|---|
| PostgreSQL | 5432 | Primary database |
| Redis | 6379 | Cache, rate limiting |
| NATS | 4222 (client), 8222 (monitor) | Event bus |
| MinIO | 9000 (API), 9001 (console) | Object storage |

### Test Stack

A separate test stack is available in `infrastructure/docker/docker-compose.test.yml`:

| Service | Port | Purpose |
|---|---|---|
| PostgreSQL (test) | 5433 | Test database |
| Redis (test) | 6380 | Test cache |
| NATS (test) | 4223 | Test event bus |

```bash
# Start test infrastructure
docker compose -f infrastructure/docker/docker-compose.test.yml up -d

# Run integration tests
cargo test --features integration

# Tear down
docker compose -f infrastructure/docker/docker-compose.test.yml down -v
```

### Service Dockerfiles

Each service has a Dockerfile in `infrastructure/docker/{service}/`:

- `infrastructure/docker/api/Dockerfile` — API gateway
- `infrastructure/docker/worker/Dockerfile` — Background worker
- `infrastructure/docker/control-plane/Dockerfile` — Control plane service
- `infrastructure/docker/agent/Dockerfile` — Node agent

## Production Notes

### Infrastructure Requirements

| Component | Minimum | Recommended |
|---|---|---|
| PostgreSQL | 16, 2 vCPU, 4GB RAM | 16, 4 vCPU, 16GB RAM, with replication |
| Redis | 7, 1 vCPU, 2GB RAM | 7, 2 vCPU, 8GB RAM, with sentinel |
| NATS | 2, 1 vCPU, 1GB RAM | 2, 2 vCPU, 4GB RAM, with JetStream |
| MinIO | 1 vCPU, 2GB RAM | 2 vCPU, 8GB RAM, with erasure coding |
| API Server | 2 vCPU, 4GB RAM | 4 vCPU, 8GB RAM |

### Deployment Topology

```
                    ┌─────────────┐
                    │ Load Balancer│
                    │  (nginx/caddy)│
                    └──────┬──────┘
                           │
              ┌────────────┼────────────┐
              │            │            │
        ┌─────┴─────┐┌────┴─────┐┌────┴─────┐
        │ API Server ││ API Server││ API Server│
        │  (instance)││  (instance)││  (instance)│
        └─────┬─────┘└────┬─────┘└────┬─────┘
              │            │            │
              └────────────┼────────────┘
                           │
              ┌────────────┼────────────┐
              │            │            │
        ┌─────┴──────┐┌────┴────┐┌─────┴────┐
        │ PostgreSQL ││  Redis  ││   NATS   │
        │ (primary + ││ (sentinel)││(cluster) │
        │  replicas) ││         ││          │
        └────────────┘└─────────┘└──────────┘
```

### Security Checklist

- [ ] Change all default passwords in `.env`
- [ ] Use TLS for all connections (PostgreSQL, Redis, NATS, MinIO)
- [ ] Enable RLS policies on all tenant-scoped tables
- [ ] Store signing keys in HSM or cloud KMS
- [ ] Enable audit logging
- [ ] Configure rate limiting
- [ ] Set up network policies between services
- [ ] Use secrets management (Vault, AWS Secrets Manager)
- [ ] Enable database encryption at rest
- [ ] Configure CORS properly

### Backup Strategy

1. **PostgreSQL** — Continuous WAL archiving + daily base backups (pg_basebackup)
2. **MinIO** — Versioning enabled + replication to a secondary bucket
3. **NATS JetStream** — File-based persistence with regular snapshots
4. **Redis** — RDB snapshots + AOF persistence (not critical — cache only)

### Monitoring

- **Metrics** — OpenTelemetry → Prometheus → Grafana
- **Logs** — Structured JSON logs → ELK/Loki
- **Traces** — OpenTelemetry → Jaeger/Tempo
- **Alerts** — Prometheus alerting rules → PagerDuty/Slack

### Scaling

- **Horizontal** — Add more API server instances behind the load balancer
- **Database** — Read replicas for reporting queries; connection pooling via pgBouncer
- **Cache** — Redis cluster for distributed caching
- **Events** — NATS cluster with JetStream for high availability
