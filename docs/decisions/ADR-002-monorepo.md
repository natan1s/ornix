# ADR-002: Monorepo with Cargo + pnpm Workspaces

**Status:** Accepted

**Date:** 2025-01-01

## Context

The Ornix platform spans multiple backend services, shared Rust crates, frontend applications, and shared TypeScript packages. We need to decide how to organize the codebase — monorepo vs. polyrepo.

Alternatives considered:

- **Polyrepo** — Each service and package in its own repository. Independent versioning, CI/CD, and release cycles. But cross-repo refactoring is painful, dependency management is complex, and shared types drift over time.
- **Monorepo with Bazel** — Powerful build system with fine-grained caching. But steep learning curve, complex configuration, and Rust/TypeScript support is secondary.
- **Monorepo with Nx/Turborepo** — Good for TypeScript. But Rust support is limited, and we need unified builds for both languages.

## Decision

We will use a **monorepo** with two workspace systems:

1. **Cargo workspace** — for all Rust code (services, crates, modules, Tauri apps)
2. **pnpm workspace** — for all TypeScript/JavaScript code (web app, shared packages)

The root `Cargo.toml` defines the Rust workspace, and `pnpm-workspace.yaml` defines the TypeScript workspace. Both share the same Git repository.

## Consequences

### Positive

- **Atomic commits** — a change to a Rust crate and its TypeScript consumer can be in the same commit
- **Unified CI** — a single pipeline can build, test, and lint everything
- **Simplified refactoring** — find-and-replace across the entire codebase
- **Shared types** — domain types defined in Rust can be mirrored in TypeScript without repo-hopping
- **Consistent versioning** — all crates and packages share the same version number
- **Simplified onboarding** — clone one repo, run one setup script

### Negative

- **Larger repository** — clone times are longer, but mitigated by partial clone and sparse checkout
- **CI complexity** — need path-based filtering to avoid rebuilding unchanged parts
- **Release coupling** — a change to one crate may require re-versioning unrelated crates
- **Cargo workspace limitations** — all crates must use the same dependency versions (workspace inheritance mitigates this)

### Mitigations

- Use path-based CI triggers to only run relevant jobs
- Use `cargo xtask` for custom build commands
- Use `pnpm --filter` for targeted builds
- Keep the monorepo clean with consistent directory structure
