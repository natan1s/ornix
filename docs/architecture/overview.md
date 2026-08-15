# Architecture Overview

## Project Vision

**Ornix** — Operational Resource Nexus — is a modular, high-performance ERP platform designed for organizations that need reliable, offline-capable operations in environments with limited or intermittent connectivity. It combines the power of Rust for the backend, modern web technologies for the frontend, and a device-centric file sharing model that eliminates cloud storage dependency.

The platform is built around three core pillars:

1. **Operational Excellence** — Real-time control plane for managing deployments, agents, and desired state across distributed nodes.
2. **Resource Management** — Six integrated ERP modules (Accounting, Inventory, Sales, Purchasing, CRM, HR) covering the full business lifecycle.
3. **Offline-First Design** — Sync engine, device-local storage, and peer-to-peer file sharing that work without constant internet access.

## High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                          Clients                                     │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐              │
│  │  Web App     │  │  Desktop App │  │  Mobile App  │              │
│  │  (Svelte 5)  │  │  (Tauri 2)   │  │  (Tauri 2)   │              │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘              │
│         │                 │                 │                       │
│         └─────────────────┼─────────────────┘                       │
│                           │ HTTP/WS                                 │
├───────────────────────────┼─────────────────────────────────────────┤
│                     API Gateway (Axum)                               │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────────────────┐  │
│  │   Auth   │ │  Tenant  │ │   RBAC   │ │   Shared Storage     │  │
│  │ Middleware│ │ Context  │ │  Enforce │ │   (File Relay)       │  │
│  └──────────┘ └──────────┘ └──────────┘ └──────────────────────┘  │
│                           │                                         │
├───────────────────────────┼─────────────────────────────────────────┤
│                      Service Layer                                   │
│  ┌──────────────┐ ┌──────────────┐ ┌──────────────┐               │
│  │ Control Plane│ │   Registry   │ │    Worker     │               │
│  │ (Tenants,    │ │ (Releases,   │ │ (Background   │               │
│  │  Nodes,      │ │  Artifacts,  │ │  Jobs, Sync   │               │
│  │  Agents)     │ │  Manifests)  │ │  Processing)  │               │
│  └──────┬───────┘ └──────┬───────┘ └──────┬────────┘               │
│         │                 │                 │                       │
│  ┌──────┴───────┐ ┌──────┴───────┐ ┌──────┴────────┐              │
│  │   Scheduler  │ │    Agent     │ │  ERP Modules   │              │
│  │ (Cron,       │ │ (Node-side   │ │ (Accounting,   │              │
│  │  Periodic)   │ │  Reconcile)  │ │  Inventory,    │              │
│  └──────────────┘ └──────────────┘ │  Sales, etc.)  │              │
│                                    └────────────────┘               │
├─────────────────────────────────────────────────────────────────────┤
│                       Shared Crates                                  │
│  ┌────────┐┌────────┐┌────────┐┌────────┐┌────────┐┌────────┐     │
│  │ domain ││database││  auth  ││ tenant ││crypto  ││ events │     │
│  └────────┘└────────┘└────────┘└────────┘└────────┘└────────┘     │
│  ┌────────┐┌────────┐┌────────┐┌────────┐┌────────┐┌────────┐     │
│  │storage ││  sync  ││  perms ││protocol││ config ││  obs   │     │
│  └────────┘└────────┘└────────┘└────────┘└────────┘└────────┘     │
├─────────────────────────────────────────────────────────────────────┤
│                       Infrastructure                                 │
│  ┌──────────────┐ ┌────────┐ ┌────────┐ ┌──────────────────────┐  │
│  │  PostgreSQL  │ │ Redis  │ │  NATS  │ │  MinIO (system only) │  │
│  │  (Source of  │ │ (Cache,│ │ (Event │ │  (Release artifacts, │  │
│  │   Truth)     │ │  Rate  │ │  Bus,  │ │   backups)           │  │
│  │              │ │  Limit)│ │  JetSt) │ │                      │  │
│  └──────────────┘ └────────┘ └────────┘ └──────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
```

## Core Technology Stack

| Layer | Technology | Purpose |
|---|---|---|
| **Backend Language** | Rust (1.80+) | Performance, safety, concurrency |
| **Web Framework** | Axum 0.8 | HTTP routing, middleware, extractors |
| **Async Runtime** | Tokio | Async I/O, task scheduling |
| **Database** | PostgreSQL 16 | Source of truth, RLS, JSONB |
| **Query Builder** | SQLx 0.8 | Compile-time checked SQL |
| **Cache** | Redis 7 | Session cache, rate limiting, locks |
| **Event Bus** | NATS JetStream | Pub/sub, durable messaging |
| **Object Storage** | MinIO / S3 | System-level artifacts only |
| **Frontend** | Svelte 5, TypeScript | Reactive UI, type safety |
| **Desktop/Mobile** | Tauri 2 | Cross-platform native apps |
| **UI Components** | shadcn-svelte, Tailwind | Consistent design system |
| **Cryptography** | ring | TLS, signing, hashing |
| **Auth** | OIDC (Keycloak) | SSO, identity federation |
| **Observability** | OpenTelemetry, tracing | Metrics, traces, structured logs |

## Monorepo Structure

```
ornix/
├── apps/                          # Client applications
│   ├── web/                       # SvelteKit web app
│   ├── desktop/                   # Tauri desktop app (Svelte + Rust)
│   └── mobile/                    # Tauri mobile app
├── services/                      # Backend services
│   ├── api/                       # API gateway (Axum)
│   ├── control-plane/             # Tenant, deployment, node management
│   ├── registry/                  # Release registry, artifact serving
│   ├── worker/                    # Background job processing
│   ├── scheduler/                 # Cron and periodic task scheduling
│   └── agent/                     # Node-side reconciliation agent
├── crates/                        # Shared Rust libraries
│   ├── domain/                    # Core domain types and traits
│   ├── database/                  # SQLx queries, connection pooling
│   ├── auth/                      # JWT, OIDC, session management
│   ├── tenant/                    # Multi-tenant context and RLS
│   ├── permissions/               # RBAC engine
│   ├── crypto/                    # Signing, hashing, encryption
│   ├── events/                    # NATS event publishing/consuming
│   ├── storage/                   # Shared file relay, S3 operations
│   ├── sync/                      # Offline sync engine
│   ├── registry-client/           # Registry HTTP client
│   ├── protocol/                  # Wire protocol types
│   ├── config/                    # Configuration loading
│   └── observability/             # Telemetry setup
├── modules/                       # ERP domain modules
│   ├── accounting/                # GL, AP, AR, journal entries
│   ├── inventory/                 # Warehouses, stock, movements
│   ├── sales/                     # Orders, invoices, quotes
│   ├── purchasing/                # Purchase orders, vendor management
│   ├── crm/                       # Contacts, leads, opportunities
│   └── hr/                        # Employees, payroll, leave
├── packages/                      # Shared TypeScript packages
│   ├── api-client/                # Generated API client
│   ├── auth/                      # Auth utilities
│   ├── config/                    # Frontend config
│   ├── schemas/                   # Shared validation schemas
│   ├── ui/                        # Design system components
│   └── utils/                     # Shared utilities
├── database/                      # Database management
│   ├── migrations/                # SQL migrations
│   ├── seeds/                     # Development seed data
│   └── fixtures/                  # Test fixtures
├── infrastructure/                # Infrastructure as code
│   ├── docker/                    # Docker Compose, Dockerfiles
│   ├── terraform/                 # Cloud provisioning
│   └── ansible/                   # Configuration management
├── docs/                          # Documentation
└── scripts/                       # Development scripts
```

## Key Architectural Decisions

1. **Modular Monolith First** — All services run in a single process initially. Extraction to microservices is deferred until scaling requirements demand it. See [ADR-005](../decisions/ADR-005-modular-monolith.md).

2. **PostgreSQL as Source of Truth** — All persistent state lives in PostgreSQL. Row-Level Security (RLS) enforces tenant isolation at the database level. See [ADR-003](../decisions/ADR-003-postgresql.md).

3. **SQLx Over ORM** — Compile-time verified SQL queries provide type safety without ORM abstraction overhead. See [ADR-004](../decisions/ADR-004-sqlx.md).

4. **NATS for Event Bus** — JetStream provides durable, exactly-once messaging for domain events, outbox pattern, and cross-service communication. See [ADR-006](../decisions/ADR-006-nats-event-bus.md).

5. **Device-Centric File Sharing** — User files are stored on devices, not in cloud storage. The server acts as a temporary relay cache. See [ADR-008](../decisions/ADR-008-offline-sync.md).

6. **Rust as Primary Backend** — Memory safety, zero-cost abstractions, and fearless concurrency make Rust the ideal choice for a high-performance, security-critical ERP platform. See [ADR-001](../decisions/ADR-001-rust-backend.md).

7. **Monorepo with Dual Workspaces** — Cargo workspace for Rust, pnpm workspace for TypeScript. Single source of truth, atomic commits, unified CI. See [ADR-002](../decisions/ADR-002-monorepo.md).

8. **Signed Release Artifacts** — All release artifacts are signed and verified by agents before deployment. See [ADR-007](../decisions/ADR-007-release-registry.md).
