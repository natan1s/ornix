# ADR-004: SQLx Instead of ORM

**Status:** Accepted

**Date:** 2025-01-01

## Context

The Ornix platform needs a database access layer for PostgreSQL. We must choose between a full ORM, a query builder, or raw SQL with compile-time verification.

Alternatives considered:

- **Diesel** — The most popular Rust ORM. Compile-time checked queries, schema generation, migrations. But heavy macro usage, opinionated patterns, and difficult to use with RLS and dynamic queries.
- **SeaORM** — Built on sqlx, async-native, dynamic queries. But additional abstraction layer, slower than raw SQL, and less mature.
- **Raw SQL with sqlx (no compile-time checks)** — Maximum flexibility. But no compile-time verification means typos and schema drift are caught at runtime.
- **SQLx with compile-time checks** — Write raw SQL, verified at compile time against a live database. Best of both worlds: type safety + SQL expressiveness.

## Decision

We will use **SQLx** with compile-time query verification as the database access layer.

We explicitly choose **not** to use an ORM. All queries will be written as raw SQL in `.sql` files or inline, verified at compile time by SQLx's `query!` and `query_as!` macros.

### Rationale

1. **Full SQL expressiveness** — We can use CTEs, window functions, RLS policies, JSONB operators, and all PostgreSQL features without fighting an ORM abstraction.
2. **Compile-time safety** — SQLx verifies queries against the database schema at compile time, catching typos, type mismatches, and missing columns before the code runs.
3. **RLS compatibility** — Row-Level Security requires setting the current tenant ID via `SET app.current_tenant` before each query. This is trivial with raw SQL but awkward with ORMs.
4. **Performance** — No ORM overhead. Queries are exactly what we write, with no hidden N+1 problems or unexpected joins.
5. **Auditability** — Every query is visible in the code, not hidden behind ORM method chains.

## Consequences

### Positive

- Complete SQL control — no ORM limitations or workarounds
- Compile-time query verification catches errors before deployment
- Direct compatibility with RLS and PostgreSQL-specific features
- No hidden queries — every SQL statement is explicit and reviewable
- Better performance — no ORM abstraction overhead

### Negative

- More boilerplate — no auto-generated CRUD methods
- Schema changes require manual query updates (though SQLx catches them at compile time)
- No database-agnostic layer — we are fully committed to PostgreSQL
- Developers must write SQL — not all developers are comfortable with advanced SQL
- Compile-time checking requires a running database or cached query metadata (`.sqlx` directory)

### Mitigations

- Use `sqlx::query!` and `sqlx::query_as!` macros for compile-time verification
- Store query metadata in `.sqlx/` directory for offline compilation
- Create helper functions for common patterns (pagination, soft delete, tenant scoping)
- Use `sqlx migrate` for database migrations
- Document complex queries with comments
