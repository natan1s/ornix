# ADR-005: Modular Monolith First

**Status:** Accepted

**Date:** 2025-01-01

## Context

The Ornix platform has multiple bounded contexts: API gateway, control plane, release registry, background worker, scheduler, and agent. We need to decide on the deployment architecture — monolith vs. microservices.

Alternatives considered:

- **Microservices from day one** — Each service deployed independently. Maximum isolation and scaling flexibility. But high operational complexity, distributed system challenges (network failures, eventual consistency), and significant infrastructure overhead for a small team.
- **Monolith** — All code in a single service. Simple deployment, easy debugging, no network overhead. But tight coupling, difficult to scale independently, and deployment risk (one bug can take down everything).
- **Modular monolith** — All code in a single deployable unit, but with strict module boundaries. Each module has its own domain, data access, and API surface. Can be split into microservices later if needed.

## Decision

We will build a **modular monolith** as the initial architecture.

All services (API, control plane, registry, worker, scheduler) are separate Cargo crates but can be compiled into a single binary or run as separate processes. The agent is always a separate binary deployed on nodes.

### Module Boundaries

Each module/service follows these rules:

1. **Own domain** — Each module owns its domain types, business logic, and database queries
2. **Public API** — Modules communicate through well-defined public traits and types
3. **No direct database access** — Module A cannot directly query Module B's tables
4. **Event-driven** — Cross-module communication via domain events (NATS pub/sub)
5. **Dependency injection** — Modules receive their dependencies through trait objects

### Splitting Strategy

If a module needs to be extracted into a microservice:

1. Define a gRPC or HTTP API that mirrors the module's public trait
2. Replace the in-process dependency with a remote client
3. Deploy the module as a separate service
4. The calling code doesn't change — only the wiring

## Consequences

### Positive

- **Simplicity** — Single process, single deployment, no network calls between modules
- **Fast development** — No serialization/deserialization overhead between modules
- **Easy debugging** — All logs and traces in one process
- **Transactional consistency** — Cross-module operations can share a database transaction
- **Future flexibility** — Modules can be extracted into microservices when needed
- **Lower infrastructure cost** — One process instead of six

### Negative

- **Coupling risk** — Without discipline, modules can become tightly coupled
- **Scaling limitations** — All modules scale together; can't scale just the worker
- **Deployment risk** — A bug in one module can affect the entire process
- **Resource contention** — CPU-intensive work (e.g., file hashing) can affect API latency

### Mitigations

- Enforce module boundaries with `crate` visibility and integration tests
- Use `cargo deny` to prevent unwanted cross-module dependencies
- Profile and monitor per-module resource usage
- Document the module API contract explicitly
- Use feature flags to enable/disable modules
