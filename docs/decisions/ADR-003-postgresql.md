# ADR-003: PostgreSQL as Source of Truth

**Status:** Accepted

**Date:** 2025-01-01

## Context

The Ornix platform needs a persistent data store that serves as the single source of truth for all business data, tenant configuration, user accounts, and system state. Key requirements:

- **Multi-tenant isolation** — data must be strictly separated between tenants
- **Relational integrity** — business entities have complex relationships requiring foreign keys and joins
- **JSONB flexibility** — some data (tenant settings, module configs) is semi-structured
- **Audit trail** — all data changes must be traceable
- **Performance** — must handle high-throughput OLTP workloads
- **Maturity** — the database must be battle-tested and well-supported

Alternatives considered:

- **MySQL** — Popular, but weaker JSONB support, less robust RLS, and no native UUID generation.
- **MongoDB** — Flexible schema, but no ACID transactions across documents (historically), no RLS, and weaker relational capabilities.
- **CockroachDB** — Distributed SQL, but adds operational complexity and RLS support is limited.
- **SQLite** — Simple, but no concurrent writes, no RLS, and unsuitable for multi-user server workloads.

## Decision

We will use **PostgreSQL 16** as the primary database and source of truth for the Ornix platform.

Key PostgreSQL features we leverage:

1. **Row-Level Security (RLS)** — Enforce tenant isolation at the database level. Every query is automatically scoped to the current tenant, preventing cross-tenant data leakage even if the application layer has a bug.
2. **JSONB columns** — Store flexible, semi-structured data (tenant settings, module configurations, feature flags) without sacrificing query performance.
3. **UUID v7** — Time-ordered UUIDs for primary keys, enabling distributed ID generation without coordination.
4. **pgcrypto** — Server-side cryptographic functions for hashing and encryption.
5. **LISTEN/NOTIFY** — Lightweight notification mechanism for real-time updates.
6. **Partitioning** — Table partitioning for large tables (audit_events, outbox_events) by time or tenant.

## Consequences

### Positive

- RLS provides defense-in-depth for tenant isolation — even a SQL injection cannot bypass tenant boundaries
- JSONB allows flexible schema evolution without migration overhead for semi-structured data
- PostgreSQL's mature ecosystem: tooling, extensions, monitoring, and operational knowledge
- Strong ACID guarantees for financial data integrity
- Native support for complex queries, CTEs, window functions

### Negative

- PostgreSQL is a single point of failure — requires replication and failover for production
- RLS policies add complexity to migrations and must be tested carefully
- Connection pooling required for high-concurrency workloads (pgBouncer or SQLx built-in pool)
- No built-in horizontal sharding — scaling requires careful partitioning strategy
- Operational overhead: vacuum, WAL management, replication lag monitoring

### Mitigations

- Use SQLx connection pooling with configurable pool sizes
- Implement RLS policies in migrations with dedicated test coverage
- Use streaming replication with automatic failover for production
- Monitor replication lag, connection counts, and query performance via OpenTelemetry
