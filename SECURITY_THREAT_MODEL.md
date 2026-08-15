# Ornix Security Threat Model

**Version:** 1.0  
**Last Updated:** 2025-01-15  
**Status:** Active  
**Classification:** Internal — Engineering Only

---

## Table of Contents

1. [Shared Storage Attack Surface](#1-shared-storage-attack-surface)
2. [Multi-Tenant Attack Surface](#2-multi-tenant-attack-surface)
3. [Authentication Attack Surface](#3-authentication-attack-surface)
4. [Sync & Offline Attack Surface](#4-sync--offline-attack-surface)
5. [API Attack Surface](#5-api-attack-surface)
6. [Desktop/Mobile Attack Surface](#6-desktopmobile-attack-surface)
7. [Release & Agent Attack Surface](#7-release--agent-attack-surface)
8. [Logging & Observability Attack Surface](#8-logging--observability-attack-surface)
9. [Cross-Cutting Concerns](#9-cross-cutting-concerns)
10. [Security Implementation Checklist](#10-security-implementation-checklist)
11. [Top 10 Most Critical Threats](#11-top-10-most-critical-threats)
12. [New Crates Needed for Security](#12-new-crates-needed-for-security)

---

## 1. Shared Storage Attack Surface

The device-centric file sharing model introduces a unique attack surface. Files are stored on user devices, relayed through the server temporarily, and shared between specific recipients. This model creates seven distinct threats.

### 1.1 Tenant Breakout via File Access

**Threat:** An attacker in Tenant A accesses a file belonging to Tenant B by exploiting a missing tenant check in the file download endpoint or relay cache.

**Attack Vector:**
- Attacker authenticates as Tenant A user
- Sends a crafted request to `/v1/files/shared/{id}/download` with a file ID from Tenant B
- If the server does not verify that the file belongs to the requester's tenant, the file is served

**Impact:** Cross-tenant data breach — the most severe security violation possible in a multi-tenant system.

**Mitigation:**
- Every file query must include `WHERE tenant_id = $current_tenant_id`
- RLS policies on `shared_files` and `shared_file_recipients` enforce tenant isolation at the database level
- The download endpoint must verify both file ownership (tenant) and recipient access (user)
- Integration tests must verify that cross-tenant file access returns 404, not 403 (to avoid information leakage)

**Test:** `cargo test --features integration rls::shared_files_cross_tenant`

### 1.2 File ID Enumeration / IDOR

**Threat:** An attacker enumerates file IDs (UUIDs) to discover and access files shared with other users within the same tenant.

**Attack Vector:**
- Attacker knows or guesses a file UUID (UUID v7 is time-ordered, making prediction slightly easier than v4)
- Sends a download request for a file they are not a recipient of
- If the server only checks tenant ownership but not recipient membership, the file is served

**Impact:** Unauthorized access to sensitive files within the same tenant.

**Mitigation:**
- Every download must verify `shared_file_recipients` contains the requesting user
- UUID v7 is used for performance, not security — do not rely on UUID unpredictability
- Return 404 (not 403) for unauthorized file access to avoid confirming existence
- Rate-limit file download requests per user to prevent enumeration

**Test:** `cargo test --features integration idor::file_download_non_recipient`

### 1.3 Malicious File Upload

**Threat:** A user uploads a malicious file (malware, executable, polyglot file) that is then relayed to other users' devices.

**Attack Vector:**
- Attacker uploads a file with a legitimate MIME type but malicious payload (e.g., `.pdf` with embedded JavaScript, `.docx` with macro)
- The file is relayed through the server cache to recipients
- Recipient opens the file, triggering the exploit

**Impact:** Malware infection of user devices, potential lateral movement within the organization.

**Mitigation:**
- Validate MIME type against the declared type using content sniffing (magic bytes), not just the `Content-Type` header
- Reject known dangerous file types (`.exe`, `.bat`, `.sh`, `.cmd`, `.scr`, `.js`, `.vbs`)
- Set a maximum file size limit (`SHARED_STORAGE_MAX_FILE_SIZE`, default 50MB)
- Scan files with ClamAV or similar in the relay cache before serving to recipients
- Strip metadata that could contain exploits (e.g., PDF JavaScript)
- Log all file uploads with sender, file type, and size for audit

**Test:** `cargo test --features integration malicious_upload::rejected_types`

### 1.4 Server Temp Cache Path Traversal

**Threat:** An attacker crafts a file upload that causes the server to write the file outside the designated cache directory via path traversal.

**Attack Vector:**
- Attacker sets `file_name` to `../../etc/cron.d/malicious` or similar
- The server constructs the cache path as `{CACHE_DIR}/{file_name}` without sanitization
- The file is written to an arbitrary location on the server filesystem

**Impact:** Remote code execution, arbitrary file overwrite, privilege escalation.

**Mitigation:**
- **Never** use user-supplied file names for cache paths. Generate server-side paths using UUIDs only
- Cache path format: `{CACHE_DIR}/{tenant_id}/{file_id}` — no user input in path
- Validate that the resolved canonical path is within the cache directory
- Use `canonicalize()` and check prefix before writing
- Run the API server with minimal filesystem permissions

**Test:** `cargo test --features integration path_traversal::cache_write`

### 1.5 Denial of Service via File Flooding

**Threat:** A user uploads a large number of files to fill the server's relay cache or exhaust disk space, preventing legitimate file sharing.

**Attack Vector:**
- Attacker uploads many small files (or a few very large files) to fill the cache
- The cache reaches `SHARED_STORAGE_MAX_CACHE_SIZE_GB` and no new files can be relayed
- Legitimate users cannot share files

**Impact:** Denial of service for the file sharing feature.

**Mitigation:**
- Enforce per-user file upload quotas (e.g., 100 files per day, 500MB per day)
- Enforce per-tenant total storage quotas
- Implement cache eviction with configurable grace period (`SHARED_STORAGE_CACHE_GRACE_PERIOD_HOURS`)
- Run a periodic cleanup job (`SHARED_STORAGE_CLEANUP_INTERVAL_MINUTES`) to remove expired cache entries
- Monitor cache size and alert when approaching limits
- Rate-limit file upload API endpoint

**Test:** `cargo test --features integration dos::file_flooding_quota`

### 1.6 File Relay MITM

**Threat:** An attacker intercepts the file relay between the sender's device and the recipient's device, modifying the file contents in transit.

**Attack Vector:**
- Attacker performs a man-in-the-middle attack on the file relay
- If the connection is not encrypted, the attacker can modify the file contents
- If checksums are not verified by the recipient, the modified file is accepted

**Impact:** File tampering — the recipient receives a different file than the sender intended.

**Mitigation:**
- All API communication must use TLS 1.3 (enforced in production)
- File checksums (SHA-256) are stored in `shared_files` and must be verified by the recipient after download
- If checksum mismatch, the recipient must reject the file and log the incident
- Consider end-to-end encryption for highly sensitive files (encrypt on device, decrypt on device)
- Use certificate pinning on desktop/mobile apps

**Test:** `cargo test --features integration checksum_verification::modified_file`

### 1.7 Source Device Impersonation

**Threat:** An attacker impersonates the source device of a file, serving a different file when the relay requests the file from the sender's device.

**Attack Vector:**
- Attacker registers a device with the same `device_id` as the legitimate sender
- When the relay requests the file from the sender's device, the attacker's device responds instead
- The relay caches the malicious file

**Impact:** File substitution — the recipient receives a malicious file instead of the legitimate one.

**Mitigation:**
- Device IDs must be unique per user and verified during registration
- Device authentication must use a device-specific key (not just the user's JWT)
- The file download endpoint must verify the sender's device certificate/key
- Log all device registrations and file relay source lookups
- Alert on duplicate device ID registrations

**Test:** `cargo test --features integration device_impersonation::duplicate_device_id`

---

## 2. Multi-Tenant Attack Surface

### 2.1 Tenant Context Injection

**Threat:** An attacker manipulates the tenant context to access data belonging to another tenant.

**Attack Vector:**
- Attacker sends a request with a modified `X-Tenant-ID` header or `tenant_id` parameter
- The server trusts the client-supplied tenant ID instead of deriving it from the authenticated session
- Queries are executed against the wrong tenant's data

**Impact:** Cross-tenant data breach.

**Mitigation:**
- **Never** trust client-supplied tenant IDs. Derive tenant context from the authenticated JWT token only
- The `ornix-tenant` crate extracts `tenant_id` from the JWT claims and injects it into the request extensions
- All queries use the server-derived `tenant_id` — never from headers, query params, or request body
- The `TenantContext` Axum extractor enforces this at the type level
- Integration tests verify that `X-Tenant-ID` header manipulation has no effect

**Test:** `cargo test --features integration tenant::context_injection`

### 2.2 RLS Bypass

**Threat:** A bug in the RLS policy or a missing `SET app.current_tenant` allows a query to bypass tenant isolation.

**Attack Vector:**
- A developer writes a query that doesn't set the tenant context before executing
- The RLS policy defaults to `USING (tenant_id = current_setting('app.current_tenant')::uuid)`
- If `app.current_tenant` is not set, the RLS policy returns NULL, and the query may return all rows (if the policy is permissive)

**Impact:** Cross-tenant data breach.

**Mitigation:**
- Use a **blocking** RLS policy: `USING (tenant_id = current_setting('app.current_tenant', true)::uuid)` — if the setting is not set, the policy returns NULL and no rows match
- The `ornix-database` crate sets `app.current_tenant` in a transaction before every query
- All RLS policies are tested in CI with dedicated integration tests
- Use `ALTER TABLE ... FORCE ROW LEVEL SECURITY` to ensure RLS applies to table owners too
- Periodic RLS audit: run a query as a tenant user and verify no cross-tenant data is returned

**Test:** `cargo test --features integration rls::bypass_prevention`

### 2.3 Privilege Escalation Within Tenant

**Threat:** A user with a limited role (e.g., `staff`) elevates their privileges to gain admin access within the same tenant.

**Attack Vector:**
- Attacker modifies their JWT token to include admin claims (if JWT signing is weak)
- Attacker calls the role assignment API to add themselves to the admin role
- Attacker exploits a mass assignment vulnerability to set `role_ids` during a user update

**Impact:** Unauthorized access to admin functions within the tenant.

**Mitigation:**
- JWT tokens are signed with a server-side secret (HMAC-SHA256) — tokens cannot be forged
- Role assignment endpoints require admin privileges (checked by the `ornix-permissions` crate)
- All mutations are validated against the user's permissions before execution
- Audit log records all role changes with actor, target, and before/after state
- The `ornix-permissions` crate uses a whitelist approach — only explicitly allowed fields can be modified

**Test:** `cargo test --features integration rbac::privilege_escalation`

---

## 3. Authentication Attack Surface

### 3.1 Token Theft

**Threat:** An attacker steals a user's JWT token and uses it to impersonate the user.

**Attack Vector:**
- Token stored in localStorage (XSS-accessible)
- Token intercepted via MITM on non-HTTPS connection
- Token logged in server logs or error messages
- Token leaked via referrer header on external links

**Impact:** Full account takeover — the attacker has the same access as the user.

**Mitigation:**
- Store tokens in `httpOnly`, `Secure`, `SameSite=Strict` cookies — not localStorage
- Use short-lived access tokens (15 minutes) with refresh tokens
- Refresh tokens are single-use and rotated on each use
- Bind tokens to the device ID (`device_id` claim in JWT)
- Validate device ID on every request — if the device doesn't match, reject the token
- Use TLS 1.3 for all connections
- Implement token revocation via a denylist in Redis

**Test:** `cargo test --features integration auth::token_theft_prevention`

### 3.2 OIDC Redirect Hijacking

**Threat:** An attacker manipulates the OIDC redirect URI to intercept the authorization code.

**Attack Vector:**
- Attacker modifies the `redirect_uri` parameter in the OIDC authorization request
- If the OIDC provider doesn't validate the redirect URI strictly, the code is sent to the attacker's server
- The attacker exchanges the code for tokens

**Impact:** Account takeover via OIDC flow.

**Mitigation:**
- Whitelist all allowed redirect URIs in the OIDC provider configuration
- Validate `redirect_uri` against the whitelist on every request
- Use the `state` parameter with a CSRF token to prevent request forgery
- Use PKCE (Proof Key for Code Exchange) for public clients (desktop/mobile)
- Bind the authorization code to the PKCE verifier

**Test:** `cargo test --features integration auth::oidc_redirect_hijacking`

### 3.3 Session Fixation

**Threat:** An attacker forces a user to use a session ID chosen by the attacker, then takes over the session after the user authenticates.

**Attack Vector:**
- Attacker sends a link with a pre-set session ID: `https://ornix.app/login?session_id=attacker_controlled`
- The application uses the attacker's session ID for the login
- After the user authenticates, the attacker can use the same session ID to access the account

**Impact:** Account takeover after user authentication.

**Mitigation:**
- Regenerate the session ID after every successful authentication
- Never accept session IDs from URLs or query parameters
- Use server-generated session IDs only (cryptographically random, 256-bit)
- Bind sessions to the user's IP and user agent (reject if changed)
- Set `SameSite=Strict` on session cookies

**Test:** `cargo test --features integration auth::session_fixation`

---

## 4. Sync & Offline Attack Surface

### 4.1 Replay Attack on Sync Queue

**Threat:** An attacker captures a valid sync operation from the device's local queue and replays it to revert data to a previous state.

**Attack Vector:**
- Attacker intercepts a sync operation (e.g., "update invoice #123 to status=paid")
- The invoice is later updated to a different status (e.g., "status=cancelled")
- The attacker replays the captured operation, reverting the invoice to "paid"
- The server accepts the replayed operation because it has a valid signature

**Impact:** Data integrity violation — the attacker can revert any record to a previous state.

**Mitigation:**
- Every sync operation includes a monotonically increasing sequence number
- The server rejects operations with sequence numbers lower than the current state
- Operations include a timestamp — the server rejects operations older than the current record
- Use idempotency keys to prevent duplicate processing
- Log all rejected sync operations for audit

**Test:** `cargo test --features integration sync::replay_attack`

### 4.2 Offline Data Tampering

**Threat:** An attacker modifies the local SQLite database on a device to change data (e.g., change invoice amounts, modify stock levels).

**Attack Vector:**
- Attacker accesses the device's SQLite database file directly (rooted/jailbroken device, or file system access)
- Modifies data in the local database (e.g., changes invoice total from $1000 to $10)
- The modified data is synced to the server as a legitimate update

**Impact:** Data integrity violation — the server accepts tampered data as valid.

**Mitigation:**
- Sign all local database records with a device-specific key using HMAC
- The `ornix-sync` crate verifies the HMAC on every record before syncing
- The server validates the signature against the known device key
- If the signature doesn't match, the record is rejected and the incident is logged
- Encrypt the local SQLite database using SQLCipher (Tauri supports this)
- Use Tauri's secure storage for the encryption key

**Test:** `cargo test --features integration sync::offline_tampering`

### 4.3 Conflict Resolution — Last Write Wins

**Threat:** The last-write-wins conflict resolution strategy can cause data loss when two users edit the same record offline.

**Attack Vector:**
- User A and User B both edit the same invoice offline
- User A changes the total to $5000
- User B changes the status to "cancelled"
- User A syncs first, then User B syncs
- User B's update overwrites User A's total change — the total reverts to the old value

**Impact:** Silent data loss — the earlier change is lost without notification.

**Mitigation:**
- **Field-level merging** — instead of replacing the entire record, merge individual fields (future enhancement)
- **Conflict notification** — when a local change is overwritten, notify the user and show the conflict history
- **Optimistic locking** — include a `version` column that increments on every update; reject updates with stale versions
- **Audit trail** — every change is recorded in `audit_events` with before/after state, enabling manual recovery
- **Soft deletes** — never hard-delete records; mark as deleted and preserve for audit

**Test:** `cargo test --features integration sync::conflict_resolution`

---

## 5. API Attack Surface

### 5.1 SQL Injection

**Threat:** An attacker injects SQL code through API input parameters, causing the database to execute unintended queries.

**Attack Vector:**
- Attacker sends a request with SQL in a query parameter: `?name='; DROP TABLE users; --`
- If the server concatenates user input into SQL strings, the injection is executed
- The attacker can read, modify, or delete any data in the database

**Impact:** Complete database compromise — the most severe API vulnerability.

**Mitigation:**
- **SQLx compile-time checks** — all queries use parameterized SQL (`$1`, `$2`, etc.) verified by SQLx
- The `ornix-database` crate never uses string concatenation for queries
- Input validation with the `validator` crate (email format, UUID format, length limits)
- The `ornix-permissions` crate sanitizes all user input before passing to the database
- RLS provides an additional layer of protection — even if SQL injection occurs, the attacker can only access their own tenant's data

**Test:** `cargo test --features integration sql_injection::parameterized_queries`

### 5.2 Rate Limiting & Brute Force

**Threat:** An attacker floods the API with requests to brute-force passwords, enumerate resources, or cause denial of service.

**Attack Vector:**
- Attacker sends thousands of login attempts per second to guess passwords
- Attacker sends thousands of API requests to enumerate valid file IDs
- Attacker sends large payloads to exhaust server memory

**Impact:** Account compromise, resource exhaustion, denial of service.

**Mitigation:**
- Implement rate limiting with Redis:
  - Login: 5 attempts per minute per IP
  - API: 100 requests per minute per user
  - File upload: 10 per minute per user
- Use `tower-governor` or custom middleware for rate limiting
- Return `429 Too Many Requests` with `Retry-After` header
- Implement account lockout after 10 failed login attempts (30-minute lockout)
- Limit request body size (e.g., 1MB for JSON, 50MB for file uploads)
- Use `timeout` middleware to prevent slowloris attacks

**Test:** `cargo test --features integration rate_limit::login_brute_force`

### 5.3 Mass Assignment / Over-Posting

**Threat:** An attacker includes additional fields in the request body that the server did not intend to be modifiable (e.g., setting `role_ids` during a profile update).

**Attack Vector:**
- Attacker sends `PATCH /v1/users/me` with `{"display_name": "Hacked", "role_ids": ["admin-role-id"]}`
- If the server deserializes the entire request body into a struct that includes `role_ids`, the field is updated
- The attacker gains admin privileges

**Impact:** Privilege escalation, data tampering.

**Mitigation:**
- Use separate DTOs (Data Transfer Objects) for each endpoint — only include fields that are allowed to be modified
- The `ornix-permissions` crate applies a whitelist of allowed fields per endpoint
- Use `#[serde(deny_unknown_fields)]` on request structs to reject unexpected fields
- Validate all input with the `validator` crate
- Never deserialize directly from domain types — always go through DTOs

**Test:** `cargo test --features integration mass_assignment::extra_fields_rejected`

---

## 6. Desktop/Mobile Attack Surface

### 6.1 Local Data Extraction

**Threat:** An attacker with physical access to a device extracts sensitive data from the local SQLite database or Tauri's local storage.

**Attack Vector:**
- Attacker gains physical access to a laptop or phone
- Accesses the SQLite database file in the Tauri data directory
- Reads sensitive business data (customer records, financial data, API tokens)

**Impact:** Data breach — the attacker has offline access to all synced data.

**Mitigation:**
- Encrypt the local SQLite database using SQLCipher
- Store the encryption key in the OS keychain (macOS Keychain, Windows Credential Manager, Linux libsecret)
- Use Tauri's secure storage API for sensitive data (tokens, keys)
- Implement remote wipe capability — when a device is reported lost, invalidate all sessions and sync tokens
- Implement selective sync — users can choose which data to store locally
- Auto-lock the application after inactivity

**Test:** Manual test — verify database file is encrypted on disk

### 6.2 Tauri IPC Exploitation

**Threat:** An attacker exploits the Tauri IPC bridge to call privileged Rust commands from the webview, bypassing the UI's permission checks.

**Attack Vector:**
- Attacker injects JavaScript into the webview (via XSS or malicious content)
- The injected JavaScript calls Tauri IPC commands directly (e.g., `invoke('sync:push_operation', {...})`)
- If the IPC command doesn't perform its own authorization check, the attacker can execute privileged operations

**Impact:** Privilege escalation on the device — the attacker can bypass UI-level access controls.

**Mitigation:**
- **All Tauri IPC commands must perform their own authorization checks** — never trust the frontend
- Define Tauri capabilities with the minimum required permissions (principle of least privilege)
- Use the Tauri `allowlist` to restrict which IPC commands are available
- Validate all IPC input on the Rust side (never trust the JavaScript caller)
- Implement Content Security Policy (CSP) to prevent XSS
- Use Tauri's `dangerousRemoteDomainIpcAccess` only when absolutely necessary

**Test:** `cargo test --features integration tauri::ipc_authorization`

---

## 7. Release & Agent Attack Surface

### 7.1 Malicious Artifact / Supply Chain

**Threat:** An attacker compromises the release pipeline to inject a malicious artifact that is deployed to all tenant nodes.

**Attack Vector:**
- Attacker gains access to the CI/CD pipeline and modifies the build script
- Attacker compromises the signing key and signs a malicious artifact
- Attacker uploads a malicious artifact directly to the MinIO bucket

**Impact:** Complete compromise of all tenant nodes — the most severe infrastructure threat.

**Mitigation:**
- **Ed25519 signing** — all artifacts are signed with a private key stored in HSM or cloud KMS
- **Signature verification** — agents verify the Ed25519 signature before applying any update
- **Checksum verification** — agents verify the SHA-256 checksum matches the manifest
- **Manifest integrity** — the release manifest itself is signed and verified
- **Immutable releases** — once published, a release cannot be modified
- **Audit trail** — all release operations are logged
- **Supply chain security** — use `cargo audit` and `cargo deny` in CI
- **Build reproducibility** — publish build hashes and verify independently

**Test:** `cargo test --features integration artifact::signature_verification`

### 7.2 Rollback Attack

**Threat:** An attacker tricks an agent into installing an older, vulnerable version of the software.

**Attack Vector:**
- Attacker modifies the desired state in the Control Plane (if they have admin access)
- Attacker replays an old deployment command with a previous version
- The agent downgrades to the older version, which has a known vulnerability

**Impact:** Installation of a vulnerable version — the attacker can exploit the known vulnerability.

**Mitigation:**
- Implement a minimum version policy — agents refuse to install versions older than their current version (unless explicitly forced by an admin with rollback permission)
- The `minimum_agent_version` field in the release manifest prevents downgrade below a certain version
- Log all rollback attempts and alert on unexpected rollbacks
- Require MFA for rollback operations
- Maintain a list of revoked versions that must never be installed

**Test:** `cargo test --features integration rollback::version_downgrade_prevention`

---

## 8. Logging & Observability Attack Surface

### 8.1 Sensitive Data Leakage via Logs

**Threat:** Sensitive data (passwords, tokens, PII, file contents) is logged in plaintext and exposed to unauthorized parties.

**Attack Vector:**
- A developer adds a `tracing::info!` that logs the full request body, including passwords
- An error handler logs the full SQL query with parameter values
- The file relay logs the file path and contents
- Logs are sent to an external observability platform without filtering

**Impact:** Credential exposure, PII leak, regulatory violation.

**Mitigation:**
- **Never log passwords, tokens, API keys, or file contents** — this is a hard rule
- Use the `ornix-observability` crate's `Sensitive<T>` wrapper type that redacts values in `Debug`/`Display` output
- Log only metadata: request IDs, user IDs, tenant IDs, timestamps, operation types
- Use structured logging (JSON) with explicit field selection — never log entire structs
- Filter sensitive fields in the tracing subscriber (redact `password`, `secret`, `token`, `key` fields)
- Audit log output for sensitive data in code review
- Use a log scrubbing pipeline before sending to external observability platforms

**Test:** `cargo test --features integration logging::no_sensitive_data`

---

## 9. Cross-Cutting Concerns

### 9.1 Cryptographic Key Management

**Risk:** Compromise of any cryptographic key (JWT signing key, artifact signing key, device HMAC key) has catastrophic consequences.

**Current State:**
- JWT secret: stored in `.env` file (development only)
- Artifact signing key: not yet implemented
- Device HMAC keys: not yet implemented

**Mitigation:**
- **Production:** Use AWS KMS, HashiCorp Vault, or HSM for all key storage
- **Key rotation:** Implement a key rotation procedure with a grace period (old key accepted for N days)
- **Key hierarchy:** Use a master key to encrypt data keys; rotate data keys without changing the master key
- **Audit:** Log all key usage and rotation events
- **Access control:** Restrict key access to the minimum number of services and people
- **Backup:** Securely back up keys with encryption

### 9.2 Dependency Vulnerabilities

**Risk:** Third-party dependencies (Rust crates, npm packages) may contain vulnerabilities.

**Current State:**
- `cargo audit` runs in CI
- No npm audit configured

**Mitigation:**
- Run `cargo audit` in every CI build (already configured in `ci-rust.yml`)
- Add `pnpm audit` to `ci-frontend.yml`
- Use `cargo deny` to enforce license compliance and ban known-vulnerable versions
- Use Dependabot or Renovate for automated dependency updates
- Pin all dependency versions in `Cargo.lock` and `pnpm-lock.yaml`
- Review and update dependencies at least monthly
- Subscribe to security advisories for critical dependencies (axum, sqlx, tokio, ring)

### 9.3 Error Handling Information Disclosure

**Risk:** Error messages expose internal implementation details (database schema, file paths, stack traces) that help attackers understand the system.

**Current State:**
- Axum error handlers return generic error messages
- Some internal errors may leak details in development mode

**Mitigation:**
- **Never** return internal error details to the client in production
- Use the `ornix-api::error` module to map all errors to sanitized API responses
- Return `500 Internal Server Error` with a correlation ID — log the full error server-side
- In development mode, return more detail (controlled by `RUST_LOG` and a config flag)
- Validate all error responses in code review — ensure no stack traces, SQL queries, or file paths
- Use the `ErrorBody` OpenAPI schema for all error responses

---

## 10. Security Implementation Checklist

### Sprint 1 — Foundation (Weeks 1-2)

- [ ] Implement RLS policies on all tenant-scoped tables
- [ ] Create `ornix-tenant` crate with `TenantContext` extractor
- [ ] Set `app.current_tenant` before every database query
- [ ] Write integration tests for RLS (cross-tenant access must return 404)
- [ ] Implement JWT authentication with short-lived tokens
- [ ] Store tokens in `httpOnly`, `Secure`, `SameSite=Strict` cookies
- [ ] Add `cargo audit` to CI
- [ ] Add input validation with `validator` crate on all endpoints

### Sprint 2 — Core Security (Weeks 3-4)

- [ ] Implement RBAC with `ornix-permissions` crate
- [ ] Add rate limiting middleware (Redis-backed)
- [ ] Implement separate DTOs for all endpoints (prevent mass assignment)
- [ ] Add `#[serde(deny_unknown_fields)]` on all request structs
- [ ] Implement file upload validation (MIME type, size limit, dangerous types)
- [ ] Generate server-side cache paths using UUIDs only (no user input)
- [ ] Implement file recipient verification on download
- [ ] Add per-user file upload quotas

### Sprint 3 — Advanced Security (Weeks 5-6)

- [ ] Implement Ed25519 artifact signing in the release pipeline
- [ ] Implement artifact signature verification in the agent
- [ ] Implement sync queue with monotonic sequence numbers
- [ ] Sign local SQLite records with device HMAC keys
- [ ] Implement conflict notification for last-write-wins
- [ ] Implement session regeneration after login
- [ ] Implement OIDC PKCE for desktop/mobile clients
- [ ] Add `pnpm audit` to frontend CI

### Sprint 4 — Hardening (Weeks 7-8)

- [ ] Encrypt local SQLite database with SQLCipher
- [ ] Store encryption keys in OS keychain
- [ ] Implement remote wipe capability
- [ ] Implement token revocation denylist in Redis
- [ ] Add `Sensitive<T>` wrapper in `ornix-observability`
- [ ] Audit all log output for sensitive data
- [ ] Implement minimum version policy for agent rollbacks
- [ ] Add CSP headers for Tauri webview
- [ ] Restrict Tauri IPC capabilities to minimum required
- [ ] Security review of all Tauri IPC commands

### Sprint 5 — Production Readiness (Weeks 9-10)

- [ ] Move signing keys to HSM/cloud KMS
- [ ] Implement key rotation procedure
- [ ] Add TLS 1.3 for all connections (PostgreSQL, Redis, NATS, MinIO)
- [ ] Implement `cargo deny` for license compliance
- [ ] Set up Dependabot/Renovate
- [ ] Conduct penetration test
- [ ] Review and update this threat model
- [ ] Create incident response playbook
- [ ] Security training for the team

---

## 11. Top 10 Most Critical Threats

| Rank | Threat | Attack Surface | Impact | Likelihood | Risk |
|---|---|---|---|---|---|
| **1** | **Tenant Breakout via File Access** | Shared Storage | Critical | Medium | 🔴 **Critical** |
| **2** | **RLS Bypass** | Multi-Tenant | Critical | Low | 🔴 **Critical** |
| **3** | **Malicious Artifact / Supply Chain** | Release & Agent | Critical | Low | 🔴 **Critical** |
| **4** | **SQL Injection** | API | Critical | Low | 🟠 **High** |
| **5** | **Token Theft** | Authentication | High | Medium | 🟠 **High** |
| **6** | **Server Temp Cache Path Traversal** | Shared Storage | Critical | Low | 🟠 **High** |
| **7** | **Privilege Escalation Within Tenant** | Multi-Tenant | High | Medium | 🟠 **High** |
| **8** | **Tenant Context Injection** | Multi-Tenant | Critical | Low | 🟠 **High** |
| **9** | **Offline Data Tampering** | Sync & Offline | High | Medium | 🟡 **Medium** |
| **10** | **Tauri IPC Exploitation** | Desktop/Mobile | High | Low | 🟡 **Medium** |

### Risk Assessment Criteria

- **Critical impact:** Cross-tenant data breach, complete system compromise, data destruction
- **High impact:** Account takeover, data integrity violation, service disruption
- **Medium impact:** Data loss for a single user, feature abuse
- **Low impact:** Information disclosure without exploitation

- **High likelihood:** Attack requires no special access and can be automated
- **Medium likelihood:** Attack requires authenticated user access
- **Low likelihood:** Attack requires admin access, physical access, or supply chain compromise

---

## 12. New Crates Needed for Security

### `ornix-crypto` (exists, needs implementation)

The `ornix-crypto` crate provides all cryptographic operations for the platform:

- **Key management** — Generate, store, rotate, and revoke cryptographic keys
- **Signing** — Ed25519 signing for release artifacts and manifests
- **Verification** — Ed25519 signature verification for agents
- **HMAC** — Device-specific HMAC keys for local data integrity
- **Hashing** — SHA-256 for file checksums, bcrypt/argon2 for password hashing
- **Encryption** — AES-256-GCM for local database encryption
- **Key derivation** — HKDF for deriving device-specific keys from master key

**Dependencies:** `ring`, `ed25519-dalek`, `hmac`, `sha2`, `aes-gcm`, `argon2`

### `ornix-tenant` (exists, needs RLS enforcement)

The `ornix-tenant` crate must be extended with:

- **RLS guard** — Middleware that sets `app.current_tenant` before every database query
- **Tenant context extractor** — Axum extractor that derives tenant from JWT (never from headers)
- **Tenant isolation tests** — Integration test harness for verifying RLS policies
- **Tenant audit** — Log all tenant context switches

### `ornix-permissions` (exists, needs RBAC engine)

The `ornix-permissions` crate must be extended with:

- **Permission checker** — Middleware that checks user permissions against the required permission for each endpoint
- **Field whitelist** — Per-endpoint whitelist of allowed fields to prevent mass assignment
- **Organization scoping** — Role evaluation within the context of an organization
- **Caching** — Cache permission checks in Redis for performance

### `ornix-observability` (exists, needs sensitive data handling)

The `ornix-observability` crate must be extended with:

- **`Sensitive<T>` wrapper** — A newtype that redacts the inner value in `Debug`/`Display` output
- **Log scrubbing** — A tracing layer that redacts sensitive fields (password, token, key, secret)
- **Audit logging** — Structured audit events for security-sensitive operations
- **Metrics** — Security-relevant metrics (failed logins, permission denials, RLS violations)

### New: `ornix-sync` (exists, needs security hardening)

The `ornix-sync` crate must be extended with:

- **Sequence number enforcement** — Reject sync operations with stale sequence numbers
- **HMAC signing** — Sign all local records with device-specific keys
- **Signature verification** — Verify record signatures before syncing to the server
- **Conflict detection** — Detect and notify when a local change is overwritten
- **Idempotency** — Ensure sync operations are idempotent (safe to retry)

### New: `ornix-storage` (exists, needs security hardening)

The `ornix-storage` crate must be extended with:

- **MIME type validation** — Content sniffing to verify declared MIME types
- **Dangerous file type rejection** — Block known dangerous file extensions
- **File size enforcement** — Reject files exceeding the configured maximum
- **Cache path sanitization** — Generate cache paths using UUIDs only
- **Checksum verification** — Verify file checksums on relay and download
- **Quota enforcement** — Per-user and per-tenant file upload quotas
- **Virus scanning** — Optional ClamAV integration for file scanning

---

## Appendix: Threat Model Review History

| Date | Version | Author | Changes |
|---|---|---|---|
| 2025-01-15 | 1.0 | Engineering Team | Initial threat model |

---

*This threat model is a living document. It should be reviewed and updated after every major feature release, security incident, or architecture change.*
