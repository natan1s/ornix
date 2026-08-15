# Database Schema

## Overview

The Ornix database is a single PostgreSQL 16 instance with Row-Level Security (RLS) for tenant isolation. All tables use UUID v7 primary keys and timestamp columns. The schema is managed via SQLx migrations in `database/migrations/`.

## Entity Relationship Diagram

```
┌──────────────┐       ┌──────────────────┐       ┌──────────────┐
│   tenants    │──1:N──│  organizations   │──1:N──│ memberships  │
│              │       │                  │       │              │
└──────┬───────┘       └──────────────────┘       └──────┬───────┘
       │                                                 │
       │ 1:N                                    N:1     │
       │                                                 │
┌──────┴───────┐       ┌──────────────────┐       ┌──────┴───────┐
│    users     │──N:N──│    user_roles     │──N:N──│    roles     │
│              │       │  (organization)  │       │              │
└──────┬───────┘       └──────────────────┘       └──────┬───────┘
       │                                                 │
       │                                          N:N    │
       │                                                 │
┌──────┴───────┐       ┌──────────────────┐       ┌──────┴───────┐
│   sessions   │       │ role_permissions │──N:N──│ permissions  │
│              │       │                  │       │              │
└──────────────┘       └──────────────────┘       └──────────────┘

┌──────────────┐       ┌──────────────────────┐       ┌──────────────────────┐
│ shared_files │──1:N──│ shared_file_recipients│──N:1──│       users          │
│              │       └──────────────────────┘       └──────────────────────┘
│              │
│              │──1:N──┌──────────────────────┐       ┌──────────────────────┐
│              │       │ shared_file_devices   │──N:1──│       users          │
└──────────────┘       └──────────────────────┘       └──────────────────────┘

┌──────────────┐       ┌──────────────┐       ┌──────────────┐
│   releases   │──1:N──│   artifacts  │       │    nodes     │
│              │       │              │       │              │
└──────────────┘       └──────────────┘       └──────┬───────┘
                                                     │
                                              ┌──────┴───────┐
                                              │ deployments  │
                                              │              │
                                              └──────────────┘
```

## Core Tables

### tenants

The top-level organizational unit. All data is scoped to a tenant.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `name` | VARCHAR(255) | NO | — | Display name |
| `slug` | VARCHAR(100) | NO | — | URL-safe identifier (unique) |
| `status` | VARCHAR(20) | NO | `'active'` | active, suspended, decommissioned |
| `settings` | JSONB | NO | `'{}'` | Flexible tenant configuration |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NO | `NOW()` | Last update timestamp |

**Constraints:** `UNIQUE (slug)`

### organizations

Organizational units within a tenant. Supports hierarchical structure via `parent_id`.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `name` | VARCHAR(255) | NO | — | Display name |
| `code` | VARCHAR(50) | NO | — | Short code (e.g., HQ, SALES) |
| `parent_id` | UUID | YES | — | FK → organizations(id), self-referencing |
| `settings` | JSONB | NO | `'{}'` | Organization-specific settings |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NO | `NOW()` | Last update timestamp |

**Constraints:** `UNIQUE (tenant_id, code)`

### users

User accounts, scoped to a tenant.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `email` | VARCHAR(255) | NO | — | User email (unique per tenant) |
| `display_name` | VARCHAR(255) | YES | — | Display name |
| `status` | VARCHAR(20) | NO | `'active'` | active, suspended, deactivated |
| `last_login_at` | TIMESTAMPTZ | YES | — | Last successful login |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NO | `NOW()` | Last update timestamp |

**Constraints:** `UNIQUE (tenant_id, email)`

### roles

Named permission sets within a tenant.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `name` | VARCHAR(100) | NO | — | Role name (e.g., admin, staff) |
| `description` | TEXT | YES | — | Human-readable description |
| `is_system` | BOOLEAN | NO | `FALSE` | System roles cannot be deleted |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

**Constraints:** `UNIQUE (tenant_id, name)`

### permissions

Global permission definitions. Not tenant-scoped.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `name` | VARCHAR(200) | NO | — | Unique permission name (e.g., user.create) |
| `description` | TEXT | YES | — | Human-readable description |
| `module` | VARCHAR(50) | NO | — | Module name (e.g., user, invoice, stock) |
| `action` | VARCHAR(50) | NO | — | Action (e.g., create, read, update, delete) |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

**Constraints:** `UNIQUE (name)`

### role_permissions

Maps roles to permissions (many-to-many).

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `role_id` | UUID | NO | — | FK → roles(id) ON DELETE CASCADE |
| `permission_id` | UUID | NO | — | FK → permissions(id) ON DELETE CASCADE |

**Constraints:** `PRIMARY KEY (role_id, permission_id)`

### user_roles

Maps users to roles, optionally scoped to an organization.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `user_id` | UUID | NO | — | FK → users(id) ON DELETE CASCADE |
| `role_id` | UUID | NO | — | FK → roles(id) ON DELETE CASCADE |
| `organization_id` | UUID | YES | — | FK → organizations(id) |

**Constraints:** `PRIMARY KEY (user_id, role_id, COALESCE(organization_id, '00000000-...'))`

### memberships

Maps users to organizations (many-to-many).

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `user_id` | UUID | NO | — | FK → users(id) ON DELETE CASCADE |
| `organization_id` | UUID | NO | — | FK → organizations(id) ON DELETE CASCADE |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `is_default` | BOOLEAN | NO | `FALSE` | Default organization for the user |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

**Constraints:** `UNIQUE (user_id, organization_id)`

### sessions

Active user sessions.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `user_id` | UUID | NO | — | FK → users(id) ON DELETE CASCADE |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `device_id` | VARCHAR(255) | YES | — | Device identifier |
| `ip_address` | INET | YES | — | Client IP address |
| `user_agent` | TEXT | YES | — | Client user agent |
| `expires_at` | TIMESTAMPTZ | NO | — | Session expiration |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

### api_keys

API keys for programmatic access.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `user_id` | UUID | YES | — | FK → users(id) |
| `name` | VARCHAR(255) | NO | — | Key description |
| `key_hash` | VARCHAR(255) | NO | — | SHA-256 hash of the key |
| `key_prefix` | VARCHAR(10) | NO | — | First 8 chars for identification |
| `expires_at` | TIMESTAMPTZ | YES | — | Optional expiration |
| `last_used_at` | TIMESTAMPTZ | YES | — | Last usage timestamp |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

### audit_events

Immutable audit trail for all significant actions.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | NO | — | Tenant context |
| `actor_id` | UUID | YES | — | Acting user ID |
| `action` | VARCHAR(200) | NO | — | Action name |
| `resource_type` | VARCHAR(100) | NO | — | Resource type (e.g., user, invoice) |
| `resource_id` | UUID | YES | — | Resource UUID |
| `before_state` | JSONB | YES | — | State before action |
| `after_state` | JSONB | YES | — | State after action |
| `request_id` | VARCHAR(255) | YES | — | Request correlation ID |
| `device_id` | VARCHAR(255) | YES | — | Device identifier |
| `ip_address` | INET | YES | — | Client IP |
| `release_version` | VARCHAR(50) | YES | — | Agent version |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

### outbox_events

Transactional outbox for reliable event publishing.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | NO | — | Tenant context |
| `aggregate_type` | VARCHAR(100) | NO | — | Aggregate type (e.g., tenant, deployment) |
| `aggregate_id` | UUID | NO | — | Aggregate UUID |
| `event_type` | VARCHAR(200) | NO | — | Event type (e.g., tenant.created) |
| `payload` | JSONB | NO | — | Event payload |
| `published_at` | TIMESTAMPTZ | YES | — | When published to NATS |
| `retry_count` | INTEGER | NO | `0` | Number of publish attempts |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

### feature_flags

Feature flags for gradual rollout and kill switches.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | YES | — | FK → tenants(id), NULL = global flag |
| `name` | VARCHAR(200) | NO | — | Flag name |
| `description` | TEXT | YES | — | Human-readable description |
| `enabled` | BOOLEAN | NO | `FALSE` | Current state |
| `owner` | VARCHAR(255) | YES | — | Flag owner (email or team) |
| `rollout_percentage` | INTEGER | YES | `0` | Gradual rollout (0-100) |
| `removal_plan` | TEXT | YES | — | Plan for removing the flag |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

**Constraints:** `UNIQUE (tenant_id, name)`

## Shared Storage Tables

### shared_files

File metadata for the device-centric file sharing system.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `file_name` | VARCHAR(500) | NO | — | Original file name |
| `mime_type` | VARCHAR(100) | NO | — | MIME type |
| `file_size` | BIGINT | NO | — | Size in bytes |
| `checksum` | VARCHAR(128) | NO | — | SHA-256 checksum |
| `sender_id` | UUID | NO | — | FK → users(id) |
| `sender_device_id` | VARCHAR(255) | NO | — | Sender's device identifier |
| `context_type` | VARCHAR(50) | YES | — | Business context (e.g., invoice) |
| `context_id` | UUID | YES | — | Business entity UUID |
| `server_cache_path` | VARCHAR(500) | YES | — | Server-side relay cache path |
| `server_cache_expires_at` | TIMESTAMPTZ | YES | — | Cache expiration |
| `status` | VARCHAR(20) | NO | `'available'` | available, expired, deleted |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

### shared_file_recipients

Users who have access to a shared file.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `file_id` | UUID | NO | — | FK → shared_files(id) ON DELETE CASCADE |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `recipient_id` | UUID | NO | — | FK → users(id) |
| `access_level` | VARCHAR(20) | NO | `'view'` | view, download |
| `downloaded_at` | TIMESTAMPTZ | YES | — | First download timestamp |
| `local_storage_confirmed` | BOOLEAN | NO | `FALSE` | Recipient confirmed local storage |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

**Constraints:** `UNIQUE (file_id, recipient_id)`

### shared_file_devices

Tracks which devices have stored a shared file.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `file_id` | UUID | NO | — | FK → shared_files(id) ON DELETE CASCADE |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `user_id` | UUID | NO | — | FK → users(id) |
| `device_id` | VARCHAR(255) | NO | — | Device identifier |
| `is_source` | BOOLEAN | NO | `FALSE` | This device is the original sender |
| `local_storage_confirmed` | BOOLEAN | NO | `FALSE` | File confirmed stored locally |
| `last_verified_at` | TIMESTAMPTZ | YES | — | Last verification timestamp |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

**Constraints:** `UNIQUE (file_id, device_id)`

## Release & Deployment Tables

### releases

Software release versions.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `version` | VARCHAR(50) | NO | — | Semantic version (unique) |
| `channel` | VARCHAR(20) | NO | `'stable'` | stable, rc, beta, alpha, nightly |
| `core_version` | VARCHAR(50) | NO | — | Core platform version |
| `modules` | JSONB | NO | `'{}'` | Module version map |
| `schema_version` | VARCHAR(50) | NO | — | Database schema version |
| `minimum_agent_version` | VARCHAR(50) | YES | — | Minimum agent version required |
| `manifest` | JSONB | NO | `'{}'` | Full release manifest |
| `signature` | TEXT | YES | — | Ed25519 manifest signature |
| `status` | VARCHAR(20) | NO | `'draft'` | draft, published, deprecated |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NO | `NOW()` | Last update timestamp |

**Constraints:** `UNIQUE (version)`

### artifacts

Platform-specific binary packages for a release.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `release_id` | UUID | NO | — | FK → releases(id) ON DELETE CASCADE |
| `platform` | VARCHAR(50) | NO | — | linux, windows, macos |
| `architecture` | VARCHAR(50) | NO | — | x86_64, aarch64 |
| `object_key` | VARCHAR(500) | NO | — | S3/MinIO object key |
| `checksum_sha256` | VARCHAR(128) | NO | — | SHA-256 checksum |
| `signature` | TEXT | YES | — | Ed25519 artifact signature |
| `size_bytes` | BIGINT | NO | — | Size in bytes |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |

### nodes

Registered compute nodes running the Ornix agent.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `hostname` | VARCHAR(255) | NO | — | Node hostname |
| `ip_address` | INET | YES | — | Node IP address |
| `os` | VARCHAR(50) | YES | — | Operating system |
| `architecture` | VARCHAR(50) | YES | — | CPU architecture |
| `agent_version` | VARCHAR(50) | YES | — | Current agent version |
| `status` | VARCHAR(20) | NO | `'registered'` | registered, active, draining, decommissioned |
| `last_heartbeat_at` | TIMESTAMPTZ | YES | — | Last heartbeat timestamp |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NO | `NOW()` | Last update timestamp |

### deployments

Tracks deployment of a release to a node.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `node_id` | UUID | NO | — | FK → nodes(id) |
| `release_id` | UUID | NO | — | FK → releases(id) |
| `status` | VARCHAR(30) | NO | `'pending'` | pending, in_progress, completed, failed, rolled_back |
| `desired_version` | VARCHAR(50) | YES | — | Target version |
| `actual_version` | VARCHAR(50) | YES | — | Currently running version |
| `error_message` | TEXT | YES | — | Failure reason |
| `started_at` | TIMESTAMPTZ | YES | — | Deployment start |
| `completed_at` | TIMESTAMPTZ | YES | — | Deployment completion |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NO | `NOW()` | Last update timestamp |

## Configuration Tables

### configurations

Key-value configuration store per tenant.

| Column | Type | Nullable | Default | Description |
|---|---|---|---|---|
| `id` | UUID | NO | `uuid_generate_v7()` | Primary key |
| `tenant_id` | UUID | NO | — | FK → tenants(id) |
| `key` | VARCHAR(200) | NO | — | Configuration key |
| `value` | JSONB | NO | — | Configuration value |
| `created_at` | TIMESTAMPTZ | NO | `NOW()` | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NO | `NOW()` | Last update timestamp |

**Constraints:** `UNIQUE (tenant_id, key)`

## Indexes

### Tenant Isolation Indexes

All tenant-scoped tables have an index on `tenant_id` for RLS policy performance:

- `idx_organizations_tenant` on `organizations(tenant_id)`
- `idx_users_tenant` on `users(tenant_id)`
- `idx_roles_tenant` on `roles(tenant_id)`
- `idx_sessions_tenant` on `sessions(tenant_id)`
- `idx_audit_events_tenant` on `audit_events(tenant_id)`
- `idx_outbox_events_tenant` on `outbox_events(tenant_id)`
- `idx_api_keys_tenant` on `api_keys(tenant_id)`
- `idx_feature_flags_tenant` on `feature_flags(tenant_id)`
- `idx_shared_files_tenant` on `shared_files(tenant_id)`
- `idx_shared_file_recipients_tenant` on `shared_file_recipients(tenant_id)`
- `idx_shared_file_devices_tenant` on `shared_file_devices(tenant_id)`
- `idx_nodes_tenant` on `nodes(tenant_id)`
- `idx_deployments_tenant` on `deployments(tenant_id)`
- `idx_configurations_tenant` on `configurations(tenant_id)`

### Performance Indexes

- `idx_audit_events_resource` on `audit_events(tenant_id, resource_type, resource_id)`
- `idx_audit_events_actor` on `audit_events(tenant_id, actor_id)`
- `idx_audit_events_created` on `audit_events(tenant_id, created_at)`
- `idx_outbox_unpublished` on `outbox_events(tenant_id) WHERE published_at IS NULL` (partial)
- `idx_shared_files_sender` on `shared_files(tenant_id, sender_id)`
- `idx_shared_files_context` on `shared_files(tenant_id, context_type, context_id)`
- `idx_shared_files_cache_expiry` on `shared_files(server_cache_expires_at) WHERE server_cache_expires_at IS NOT NULL` (partial)
- `idx_shared_file_recipients_user` on `shared_file_recipients(tenant_id, recipient_id)`
- `idx_shared_file_devices_file` on `shared_file_devices(file_id)`
- `idx_sessions_user` on `sessions(user_id)`
- `idx_sessions_expires` on `sessions(expires_at)`
- `idx_api_keys_prefix` on `api_keys(key_prefix)`
- `idx_nodes_hostname` on `nodes(tenant_id, hostname)`
- `idx_deployments_node` on `deployments(tenant_id, node_id)`
- `idx_artifacts_release` on `artifacts(release_id)`
- `idx_memberships_user` on `memberships(user_id)`
- `idx_memberships_organization` on `memberships(organization_id)`
- `idx_user_roles_user` on `user_roles(user_id)`
- `idx_role_permissions_role` on `role_permissions(role_id)`
