# ADR-006: NATS for Event Bus

**Status:** Accepted

**Date:** 2025-01-01

## Context

The Ornix platform needs an event bus for asynchronous communication between services and modules. Requirements:

- **Pub/sub** — Domain events must be published and consumed by multiple subscribers
- **Durable messaging** — Messages must survive broker restarts (persistence)
- **At-least-once delivery** — No events should be lost, even if consumers are temporarily down
- **Ordering** — Events for the same aggregate must be delivered in order
- **Low latency** — Agent heartbeat and desired state updates require sub-millisecond delivery
- **Lightweight** — The broker should be easy to operate and have minimal resource overhead

Alternatives considered:

- **Apache Kafka** — Industry standard for event streaming. But heavy JVM footprint, complex configuration, overkill for our scale, and ordering is per-partition only.
- **RabbitMQ** — Mature, flexible routing. But slower than NATS, complex topology management, and no native JetStream-like durable streams.
- **Redis Streams** — Simple, already in our stack. But not designed for event bus use cases, no consumer groups in the same way, and durability is limited.
- **PostgreSQL LISTEN/NOTIFY** — No persistence, no consumer groups, and doesn't scale. Suitable only for simple notifications within a single process.

## Decision

We will use **NATS** with **JetStream** as the event bus for the Ornix platform.

NATS provides:

1. **JetStream** — Built-in persistence with at-least-once delivery, replay, and consumer groups
2. **Lightweight** — Single binary, ~20MB memory, no JVM dependency
3. **High performance** — Millions of messages per second, sub-millisecond latency
4. **Subject-based addressing** — Wildcard subscriptions for flexible routing (e.g., `ornix.tenant.{id}.deployment.*`)
5. **Push and pull consumers** — Both models supported for different use cases
6. **Built-in monitoring** — `/healthz` endpoint and metrics endpoint for observability

### Event Flow

```
Producer (API) → NATS JetStream → Consumer (Worker)
                                  → Consumer (Control Plane)
                                  → Consumer (Agent)
```

### Subject Naming Convention

```
ornix.{module}.{aggregate}.{event}

Examples:
  ornix.tenant.created
  ornix.tenant.{tenant_id}.deployment.started
  ornix.tenant.{tenant_id}.node.heartbeat
  ornix.release.published
  ornix.file.shared
```

## Consequences

### Positive

- Lightweight and easy to operate — single binary, minimal configuration
- JetStream provides durable, replayable streams without external dependencies
- Subject-based routing enables flexible, tenant-scoped subscriptions
- High throughput and low latency — critical for agent heartbeat and sync
- Simpler than Kafka for our scale — no partitions, no ZooKeeper/KRaft
- Native Go client (for potential future services) and Rust client (`async-nats`)

### Negative

- Smaller ecosystem than Kafka — fewer tooling options
- JetStream is newer than Kafka's log — fewer production battle stories
- No native schema registry — we must manage event schemas ourselves
- Message ordering is per-subject, not global — acceptable for our use case
- `async-nats` Rust client is less mature than the Go client

### Mitigations

- Define event schemas in the `ornix-protocol` crate with versioned types
- Use JetStream consumers with ack/retry for reliable delivery
- Monitor JetStream stream state and consumer lag
- Implement dead-letter handling for poison messages
