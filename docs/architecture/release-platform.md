# Release Platform

## Overview

The Release Platform manages the lifecycle of Ornix releases — from artifact creation and signing, through registry storage, to agent deployment. It ensures that every piece of software running on tenant nodes is verified, versioned, and auditable.

## Release Registry

The Release Registry is the central authority for all software artifacts distributed to Ornix nodes. It is served by the `ornix-registry` service.

### Responsibilities

- **Store** release metadata and artifact references
- **Serve** artifacts to agents on demand
- **Verify** artifact integrity via checksums and signatures
- **Track** release channels and version history
- **Enforce** immutability — once published, a release cannot be modified

### Registry API

| Method | Path | Description |
|---|---|---|
| `POST` | `/v1/releases` | Create a new release (draft) |
| `GET` | `/v1/releases` | List releases (filter by channel) |
| `GET` | `/v1/releases/{version}` | Get release details |
| `PATCH` | `/v1/releases/{version}` | Update release metadata |
| `POST` | `/v1/releases/{version}/publish` | Publish release (immutable) |
| `POST` | `/v1/releases/{version}/artifacts` | Upload artifact |
| `GET` | `/v1/releases/{version}/artifacts` | List artifacts for release |
| `GET` | `/v1/releases/{version}/manifest` | Download release manifest |

## Artifact Model

An artifact is a platform-specific binary or package distributed as part of a release.

### Artifact Schema

```rust
struct Artifact {
    id: Uuid,
    release_id: Uuid,
    platform: String,       // "linux", "windows", "macos"
    architecture: String,   // "x86_64", "aarch64"
    object_key: String,     // S3/MinIO object key
    checksum_sha256: String,
    signature: String,      // Ed25519 signature
    size_bytes: i64,
    created_at: DateTime<Utc>,
}
```

### Artifact Storage

Artifacts are stored in MinIO (or S3 in production) under a structured key format:

```
ornix-releases/{version}/{platform}/{architecture}/ornix-agent-{version}-{platform}-{arch}.tar.gz
```

### Artifact Verification

Every artifact undergoes three-step verification before deployment:

1. **Checksum** — SHA-256 hash verified against the stored checksum
2. **Signature** — Ed25519 signature verified against the release signing key
3. **Manifest** — Artifact must appear in the release manifest with matching metadata

## Manifest Format

The release manifest is a JSON document describing all artifacts and metadata for a release.

```json
{
  "version": "1.2.0",
  "channel": "stable",
  "core_version": "1.2.0",
  "schema_version": "1.2.0",
  "minimum_agent_version": "1.0.0",
  "created_at": "2025-01-15T10:00:00Z",
  "artifacts": [
    {
      "platform": "linux",
      "architecture": "x86_64",
      "object_key": "ornix-releases/1.2.0/linux/x86_64/ornix-agent-1.2.0-linux-x86_64.tar.gz",
      "checksum_sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
      "signature": "ed25519:...",
      "size_bytes": 45678912
    },
    {
      "platform": "linux",
      "architecture": "aarch64",
      "object_key": "ornix-releases/1.2.0/linux/aarch64/ornix-agent-1.2.0-linux-aarch64.tar.gz",
      "checksum_sha256": "...",
      "signature": "ed25519:...",
      "size_bytes": 42345678
    }
  ],
  "modules": {
    "accounting": "1.2.0",
    "inventory": "1.2.0",
    "sales": "1.2.0",
    "purchasing": "1.2.0",
    "crm": "1.2.0",
    "hr": "1.2.0"
  },
  "signature": "ed25519:..."
}
```

## Release Channels

| Channel | Purpose | Stability |
|---|---|---|
| `stable` | Production-ready releases | Fully tested, no known critical bugs |
| `rc` | Release candidates | Feature-complete, undergoing final testing |
| `beta` | Beta builds | New features, may have issues |
| `alpha` | Internal builds | Bleeding edge, unstable |
| `nightly` | Automated nightly builds | Unvalidated, for testing only |

### Channel Promotion

```
nightly → alpha → beta → rc → stable
```

Releases are promoted through channels via manual approval. Each promotion requires:
- QA sign-off
- Integration test pass
- Security review (for stable channel)
- Release manager approval

## Agent Deployment Flow

The following sequence describes how an agent receives and applies a new release:

```
┌──────────┐      ┌───────────┐      ┌───────────┐      ┌──────────┐
│  Control  │      │  Registry  │      │    NATS    │      │   Agent  │
│   Plane   │      │  Service   │      │  JetStream │      │  (Node)  │
└─────┬─────┘      └─────┬─────┘      └─────┬─────┘      └────┬─────┘
      │                   │                   │                  │
      │ 1. Create         │                   │                  │
      │ deployment        │                   │                  │
      │───────────────────│                   │                  │
      │                   │                   │                  │
      │ 2. Publish desired│                   │                  │
      │ state change      │                   │                  │
      │──────────────────────────────────────────────────────────│
      │                   │                   │                  │
      │                   │                   │ 3. Receive       │
      │                   │                   │ notification     │
      │                   │                   │──────────────────│
      │                   │                   │                  │
      │                   │                   │ 4. Fetch         │
      │                   │                   │ desired state    │
      │←────────────────────────────────────────────────────────│
      │                   │                   │                  │
      │                   │ 5. Download       │                  │
      │                   │ manifest          │                  │
      │                   │←──────────────────│──────────────────│
      │                   │                   │                  │
      │                   │ 6. Download       │                  │
      │                   │ artifact          │                  │
      │                   │←──────────────────│──────────────────│
      │                   │                   │                  │
      │                   │                   │ 7. Verify        │
      │                   │                   │ checksum +       │
      │                   │                   │ signature        │
      │                   │                   │──────────────────│
      │                   │                   │                  │
      │                   │                   │ 8. Apply update  │
      │                   │                   │                  │
      │                   │                   │ 9. Restart       │
      │                   │                   │                  │
      │ 10. Report actual │                   │                  │
      │ state             │                   │                  │
      │←────────────────────────────────────────────────────────│
      │                   │                   │                  │
      │ 11. Deployment    │                   │                  │
      │ marked complete   │                   │                  │
      │───────────────────│                   │                  │
```

### Rollback

If an agent fails to apply an update (crash loop, verification failure, health check failure):

1. Agent detects failure after configurable timeout
2. Agent reverts to previous version (kept on disk until next successful update)
3. Agent reports rollback to Control Plane
4. Control Plane marks deployment as `failed`
5. Alert is triggered for operators
