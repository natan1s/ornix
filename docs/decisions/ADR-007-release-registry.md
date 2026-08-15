# ADR-007: Release Registry with Signed Artifacts

**Status:** Accepted

**Date:** 2025-01-01

## Context

The Ornix platform distributes software to agents running on tenant nodes. This distribution mechanism must be secure — a compromised artifact could give an attacker control over every node in a tenant's fleet.

Requirements:

- **Integrity** — Artifacts must not be tampered with during transit or at rest
- **Authenticity** — Agents must verify that artifacts come from a trusted source
- **Immutability** — Published releases cannot be modified after publication
- **Auditability** — Every release and artifact must be traceable to its creator
- **Rollback safety** — Previous versions must be available for rollback

Alternatives considered:

- **Unsigned artifacts with HTTPS** — TLS protects transit, but not at rest. A compromised registry could serve malicious artifacts.
- **Artifact signing with GPG** — Established, but GPG is complex, key management is hard, and verification is slow.
- **Container image signing (cosign)** — Good for container-based deployments. But Ornix agents are native binaries, not containers.
- **Ed25519 signatures on artifacts** — Fast verification, small signatures, and well-supported by the `ring` crate.

## Decision

We will implement a **Release Registry** with **Ed25519-signed artifacts**.

Every release artifact is signed with an Ed25519 private key held by the release pipeline. Agents verify the signature against the corresponding public key before applying any update.

### Signing Process

1. Release pipeline builds artifacts for all platforms
2. Each artifact is hashed with SHA-256
3. The hash is signed with the Ed25519 private key
4. The signature is stored alongside the artifact metadata in the registry
5. The release manifest includes all artifact checksums and signatures
6. The manifest itself is signed with the Ed25519 key

### Verification Process (Agent-side)

1. Agent downloads the release manifest
2. Agent verifies the manifest signature against the embedded public key
3. Agent downloads the artifact
4. Agent verifies the artifact SHA-256 checksum against the manifest
5. Agent verifies the artifact signature against the embedded public key
6. Only after all verifications pass, the agent applies the update

### Key Management

- **Signing key** — Stored in a hardware security module (HSM) or cloud KMS in production. In development, stored in a local file.
- **Verification key** — Embedded in the agent binary at compile time. Cannot be updated without a new agent release.
- **Key rotation** — New signing keys are supported by shipping a new agent version with the updated verification key. The old key is maintained for a transition period.

## Consequences

### Positive

- **Supply chain security** — Agents will not install tampered or unauthorized artifacts
- **Fast verification** — Ed25519 signature verification is ~100x faster than RSA
- **Small signatures** — Ed25519 signatures are 64 bytes, minimal overhead
- **Immutable releases** — Once published, a release cannot be modified
- **Audit trail** — Every release is signed, traceable, and versioned

### Negative

- **Key management complexity** — The signing key must be protected carefully
- **Key rotation requires agent updates** — Changing the verification key requires shipping a new agent
- **Build pipeline complexity** — Signing must be integrated into the CI/CD pipeline
- **No revocation mechanism** — If a key is compromised, there is no built-in way to revoke it — must ship a new agent with a new key

### Mitigations

- Store signing keys in HSM or cloud KMS, never in source code
- Support multiple verification keys in the agent (current + previous) for key rotation
- Implement key rotation procedure with a grace period
- Audit all signing operations
- Use a dedicated release signing CI job with restricted access
