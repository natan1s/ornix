# ADR-001: Rust as Primary Backend Language

**Status:** Accepted

**Date:** 2025-01-01

## Context

We need to choose a backend programming language for the Ornix platform. The platform requires:

- **High performance** — the system must handle thousands of concurrent requests with low latency
- **Memory safety** — the platform handles sensitive business data (financial records, PII, access tokens)
- **Reliability** — the system must run for months without memory leaks or crashes
- **Concurrency** — async I/O for database, HTTP, and messaging workloads
- **Offline capabilities** — the sync engine and agent need to run on resource-constrained nodes
- **Security** — the platform must be resistant to buffer overflows, use-after-free, and other memory-safety vulnerabilities

Alternatives considered:

- **Go** — Good concurrency, fast compilation, large ecosystem. But garbage collection pauses, nil pointer panics, and less control over memory layout.
- **Java/Kotlin** — Mature ecosystem, JVM optimization. But high memory footprint, GC pauses, and JVM overhead on edge nodes.
- **Node.js** — Fast development, shared language with frontend. But single-threaded, poor CPU-bound performance, and memory-unsafe native modules.
- **Python** — Rapid prototyping, ML ecosystem. But poor performance, GIL, and unsuitable for high-throughput API servers.

## Decision

We will use **Rust** as the primary backend language for all Ornix services, shared crates, and agent binaries.

Rust provides:

1. **Memory safety without garbage collection** — the borrow checker eliminates use-after-free, double-free, and buffer overflow bugs at compile time
2. **Zero-cost abstractions** — async/await, iterators, and trait objects have no runtime overhead compared to hand-written code
3. **Fearless concurrency** — the type system prevents data races at compile time
4. **Small binary footprint** — static linking, no runtime dependency, suitable for agent deployment on edge nodes
5. **Strong type system** — algebraic data types, pattern matching, and trait-based generics catch logic errors early
6. **Ecosystem fit** — Axum, Tokio, SQLx, and the broader Rust web ecosystem are mature and production-ready

## Consequences

### Positive

- Compile-time memory safety eliminates entire classes of security vulnerabilities
- Predictable performance with no GC pauses — critical for real-time sync and file relay
- Single binary deployment for agents — no runtime dependencies on target nodes
- Strong type system reduces runtime errors and improves refactoring confidence
- Rust's `unsafe` audit surface is minimal and easily reviewable

### Negative

- Steeper learning curve for developers unfamiliar with Rust
- Longer compile times compared to Go or Node.js
- Smaller talent pool — hiring Rust developers is harder than for Go or Java
- Some ecosystem gaps (e.g., ORM maturity) — mitigated by SQLx and our own crates
- Compile-time borrow checker can slow down initial development velocity

### Mitigations

- Invest in Rust onboarding for new team members
- Use `cargo check` and incremental builds during development
- Leverage the existing Rust ecosystem (Axum, SQLx, Tokio) rather than building from scratch
- Use CI caching to reduce build times in pipelines
