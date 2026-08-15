# Security Overview

This document provides a high-level overview of the Ornix platform security posture. For a comprehensive analysis of threats, attack surfaces, and mitigations, see the [Security Threat Model](../../SECURITY_THREAT_MODEL.md).

## Security Principles

1. **Defense in depth** — Multiple layers of protection (RLS, RBAC, API validation, crypto)
2. **Least privilege** — Users and services only have the minimum permissions required
3. **Tenant isolation** — Data is strictly separated between tenants at the database level
4. **Secure by default** — Security features are enabled by default; opting out requires explicit configuration
5. **Audit everything** — All significant actions are recorded in the audit trail

## Security Architecture

```
┌──────────────────────────────────────────────────┐
│                   Client                          │
│  ┌────────────────────────────────────────────┐  │
│  │  TLS 1.3 (HTTPS)                           │  │
│  │  Certificate pinning (mobile/desktop)       │  │
│  └────────────────────────────────────────────┘  │
└──────────────────┬───────────────────────────────┘
                   │
┌──────────────────┼───────────────────────────────┐
│              API Gateway                          │
│  ┌───────────────┼───────────────────────────┐  │
│  │  Rate limiting │  CORS enforcement          │  │
│  │  Input validation │  Request size limits    │  │
│  └───────────────┼───────────────────────────┘  │
│                   │                               │
│  ┌────────────────┼───────────────────────────┐  │
│  │  Authentication (JWT/OIDC)                  │  │
│  │  Tenant context injection                   │  │
│  │  RBAC authorization                         │  │
│  └────────────────────────────────────────────┘  │
└──────────────────┬───────────────────────────────┘
                   │
┌──────────────────┼───────────────────────────────┐
│              Database                              │
│  ┌────────────────────────────────────────────┐  │
│  │  Row-Level Security (RLS)                   │  │
│  │  Encrypted connections (TLS)                │  │
│  │  Encryption at rest                         │  │
│  └────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────┘
```

## Key Security Controls

| Control | Implementation | Layer |
|---|---|---|
| Authentication | JWT + OIDC (Keycloak) | API |
| Authorization | RBAC with organization scoping | API |
| Tenant isolation | PostgreSQL Row-Level Security | Database |
| API security | Input validation, rate limiting, CORS | API |
| File integrity | SHA-256 checksums, Ed25519 signatures | Storage |
| Encryption in transit | TLS 1.3 everywhere | Network |
| Encryption at rest | PostgreSQL TDE, disk encryption | Database |
| Audit trail | Immutable audit_events table | Database |
| Key management | HSM / cloud KMS for signing keys | Infrastructure |
| Dependency auditing | `cargo audit` in CI | Build |

## Security Documentation

- **[Security Threat Model](../../SECURITY_THREAT_MODEL.md)** — Comprehensive threat analysis with 24 identified threats across 8 attack surfaces
- **[Architecture Decisions](../decisions/)** — ADRs covering security-relevant decisions (crypto, auth, signing)
- **[Database Schema](../database/schema.md)** — RLS policies and tenant isolation design

## Reporting Security Vulnerabilities

If you discover a security vulnerability, please report it responsibly:

1. **Do not** open a public GitHub issue
2. Email security@ornix.dev with details
3. Include steps to reproduce, affected versions, and potential impact
4. We will acknowledge within 24 hours and provide a fix timeline within 72 hours

## Security Review Schedule

| Review Type | Frequency | Scope |
|---|---|---|
| Dependency audit | Every CI run | All Rust and Node.js dependencies |
| Threat model review | Quarterly | Full threat model assessment |
| Penetration test | Annually | External pentest of API and infrastructure |
| Code review | Every PR | Security-sensitive code paths |
| RLS policy test | Every PR | All tenant-scoped queries |
