# ADR-008: Offline Sync with Device-Local Storage

**Status:** Accepted

**Date:** 2025-01-01

## Context

Ornix targets organizations that operate in environments with limited or intermittent connectivity — field operations, remote sites, and mobile workers. Key requirements:

- **Offline-first** — Users must be able to create, edit, and view data without network access
- **Eventual consistency** — When connectivity is restored, local changes must be synchronized with the server
- **Conflict resolution** — When the same record is modified offline on multiple devices, conflicts must be resolved
- **File sharing** — Large files (documents, images, reports) must be shared between users without requiring cloud storage
- **Selective sync** — Users should not need to download the entire database; they sync only the data relevant to their role

Alternatives considered:

- **Cloud-only storage** — All data lives on the server. Simple, but unusable without connectivity.
- **Offline cache with manual sync** — Cache data locally, but require manual sync. Poor UX, data loss risk.
- **CRDT-based sync** — Conflict-free replicated data types. Elegant, but complex to implement, requires CRDT-compatible data models, and doesn't work well for relational data.
- **Operation-based sync with last-write-wins** — Track operations (create, update, delete) in a local queue, sync when online, resolve conflicts with last-write-wins. Simple, proven, works with relational data.

## Decision

We will implement **operation-based offline sync** with **device-local storage** and **last-write-wins** conflict resolution.

### Sync Architecture

1. **Local database** — Each device (desktop, mobile) maintains a local SQLite database via Tauri's `sqlx` integration
2. **Operation log** — Every local mutation is recorded in a sync queue (table: `sync_queue`) with a monotonic sequence number
3. **Sync engine** — When connectivity is available, the sync engine pushes pending operations to the server and pulls remote changes
4. **Conflict resolution** — Last-write-wins based on server timestamps. The server is the authority.
5. **Selective sync** — Users configure which modules and entities to sync locally (e.g., "sync inventory for my warehouse")

### File Sharing Model

Files are stored on user devices, not in cloud storage:

1. **Sender** uploads file metadata to the server (name, size, checksum, recipients)
2. **Server** stores metadata + temporary relay cache (configurable TTL)
3. **Recipient** downloads the file from the relay cache or directly from the sender's device (peer-to-peer)
4. **After confirmation** — The server's relay cache is cleaned up after the grace period

### Sync Queue

```sql
CREATE TABLE sync_queue (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    table_name TEXT NOT NULL,
    record_id TEXT NOT NULL,
    operation TEXT NOT NULL,  -- 'insert', 'update', 'delete'
    data JSON NOT NULL,
    timestamp TEXT NOT NULL,
    synced INTEGER NOT NULL DEFAULT 0
);
```

### Conflict Resolution

- **Last-write-wins** — The operation with the latest server timestamp wins
- **No automatic merge** — We do not attempt field-level merging; the entire record is replaced
- **Conflict notification** — If a local change is overwritten by a remote change, the user is notified
- **Manual resolution** — Users can view the conflict history and restore a previous version

## Consequences

### Positive

- Users can work fully offline — no network required for core operations
- Reduced cloud storage costs — files are stored on devices, not in S3
- Data sovereignty — files never leave the organization's devices unless explicitly shared
- Fast local access — reads and writes hit local SQLite, no network latency
- Peer-to-peer file sharing — no cloud dependency for file transfer

### Negative

- **Last-write-wins can lose data** — If two users edit the same record offline, the earlier change is silently overwritten
- **Sync complexity** — The sync engine must handle ordering, idempotency, and partial failures
- **Local storage management** — Devices must manage disk space, especially for large files
- **No real-time collaboration** — Offline-first means no simultaneous editing
- **SQLite on device** — Adds complexity to the Tauri app, requires careful migration management

### Mitigations

- Notify users when their local changes are overwritten by a remote change
- Implement conflict history so users can review and restore previous versions
- Use soft deletes instead of hard deletes to prevent accidental data loss
- Implement selective sync with priority-based eviction (LRU for least-recently-used data)
- Compress sync queue operations to reduce bandwidth
- Test the sync engine extensively with simulated network failures and concurrent edits
