# Control Plane

## Overview

The Control Plane is the central management service responsible for tenant lifecycle, node registration, agent coordination, desired state management, and feature flag distribution. It is the brain of the Ornix platform, ensuring that every deployed node converges toward its declared desired state.

## Responsibilities

### Tenant Management
- Create, suspend, and decommission tenants
- Manage tenant configuration (settings, feature flags, resource limits)
- Enforce tenant isolation at the database level via Row-Level Security (RLS)
- Tenant onboarding workflows (invites, provisioning, seeding)

### Deployment Management
- Define desired state: which release version should be running on which nodes
- Track deployment status: pending → in_progress → completed / failed
- Rollback support: revert to previous desired version
- Deployment strategies: rolling update, blue-green, canary

### Node Management
- Register new nodes (hostname, OS, architecture, IP)
- Track node health via heartbeat protocol
- Monitor agent version running on each node
- Node lifecycle: registered → active → draining → decommissioned

### Agent Coordination
- Agents report state to the Control Plane on a configurable interval
- Control Plane pushes desired state changes via NATS
- Agents reconcile: download artifacts, verify signatures, apply updates
- Conflict resolution when agent state diverges from desired state

### Desired State Model
- Declarative: operators declare *what* should run, not *how*
- Versioned: every desired state change is recorded
- Reconciled: agents continuously converge toward desired state
- Observable: drift detection triggers alerts when actual ≠ desired

### Feature Flags
- Global flags (cross-tenant) and per-tenant flags
- Gradual rollout via percentage-based distribution
- Kill switches for emergency feature disabling
- Removal plans attached to each flag

## Reconciliation Model

The Control Plane follows a **declarative reconciliation** pattern inspired by Kubernetes:

```
┌──────────────┐     desired state      ┌──────────────┐
│   Control    │ ──────────────────────→ │     Agent    │
│    Plane     │                         │  (on Node)   │
│              │ ←──────────────────────  │              │
└──────────────┘     actual state        └──────────────┘
        │                                       │
        │          NATS JetStream               │
        │  ┌─────────────────────────┐          │
        └──┤  desired.state.{tenant}  ├──────────┘
           │  actual.state.{node}     │
           └─────────────────────────┘
```

### Reconciliation Loop (Agent-side)

1. **Observe** — Agent reads current local state (installed version, running services, module status)
2. **Compare** — Agent fetches desired state from Control Plane (via NATS or HTTP pull)
3. **Act** — If drift detected:
   - Download new artifact from Registry
   - Verify signature and checksum
   - Apply update (swap binary, restart service)
   - Report new actual state
4. **Report** — Agent publishes actual state to Control Plane

### Reconciliation Triggers

| Trigger | Mechanism |
|---|---|
| New deployment created | NATS push notification |
| Heartbeat interval | Periodic pull (every 60s default) |
| Manual agent restart | Pull on startup |
| Admin force-sync | API endpoint → NATS broadcast |

## API Overview

### Tenant Endpoints

| Method | Path | Description |
|---|---|---|
| `POST` | `/v1/tenants` | Create a new tenant |
| `GET` | `/v1/tenants` | List tenants (admin) |
| `GET` | `/v1/tenants/{id}` | Get tenant details |
| `PATCH` | `/v1/tenants/{id}` | Update tenant settings |
| `DELETE` | `/v1/tenants/{id}` | Suspend/decommission tenant |

### Node Endpoints

| Method | Path | Description |
|---|---|---|
| `POST` | `/v1/nodes` | Register a new node |
| `GET` | `/v1/nodes` | List nodes for tenant |
| `GET` | `/v1/nodes/{id}` | Get node details |
| `PATCH` | `/v1/nodes/{id}` | Update node metadata |
| `DELETE` | `/v1/nodes/{id}` | Decommission node |

### Deployment Endpoints

| Method | Path | Description |
|---|---|---|
| `POST` | `/v1/deployments` | Create deployment |
| `GET` | `/v1/deployments` | List deployments |
| `GET` | `/v1/deployments/{id}` | Get deployment status |
| `POST` | `/v1/deployments/{id}/rollback` | Rollback deployment |

### Feature Flag Endpoints

| Method | Path | Description |
|---|---|---|
| `POST` | `/v1/feature-flags` | Create feature flag |
| `GET` | `/v1/feature-flags` | List feature flags |
| `PATCH` | `/v1/feature-flags/{id}` | Update flag (enable, rollout%) |
| `DELETE` | `/v1/feature-flags/{id}` | Remove feature flag |

### Agent Endpoints

| Method | Path | Description |
|---|---|---|
| `POST` | `/v1/agents/heartbeat` | Report agent state |
| `GET` | `/v1/agents/desired-state` | Fetch desired state |
| `POST` | `/v1/agents/report` | Report reconciliation result |
