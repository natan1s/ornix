# Operations Guide

## Health Checks

### Liveness Probe

The liveness probe determines if the API server process is running.

```
GET /health/live
```

**Response (200):**
```json
{ "status": "ok" }
```

**Usage:** Kubernetes liveness probe, load balancer health check. If this endpoint fails, the process should be restarted.

### Readiness Probe

The readiness probe determines if the API server is ready to accept requests.

```
GET /health/ready
```

**Response (200):**
```json
{
  "status": "ready",
  "checks": {
    "database": "ok",
    "redis": "ok",
    "nats": "ok"
  }
}
```

**Response (503):**
```json
{
  "error": {
    "code": "SERVICE_NOT_READY",
    "message": "One or more dependencies are unavailable"
  }
}
```

**Usage:** Kubernetes readiness probe. If this endpoint fails, the pod should be removed from the load balancer but not restarted.

### Agent Health

Agents report their health to the Control Plane via heartbeat:

```
POST /v1/agents/heartbeat
```

**Alert if:** No heartbeat received from a node within 5 minutes (configurable).

## Monitoring

### Metrics

The Ornix platform exposes OpenTelemetry metrics on a configurable port:

| Metric | Type | Description |
|---|---|---|
| `ornix_http_requests_total` | Counter | Total HTTP requests by method, path, status |
| `ornix_http_request_duration_seconds` | Histogram | Request latency |
| `ornix_db_query_duration_seconds` | Histogram | Database query latency |
| `ornix_nats_publish_total` | Counter | Events published to NATS |
| `ornix_nats_consume_total` | Counter | Events consumed from NATS |
| `ornix_sync_queue_size` | Gauge | Pending sync operations |
| `ornix_file_relay_cache_size_bytes` | Gauge | Server relay cache size |
| `ornix_active_sessions` | Gauge | Active user sessions |
| `ornix_agent_heartbeat_lag_seconds` | Gauge | Time since last agent heartbeat |

### Recommended Dashboards

1. **API Overview** — Request rate, latency percentiles, error rate
2. **Database** — Connection pool usage, query latency, slow queries
3. **NATS** — Publish/consume rates, consumer lag, JetStream stream state
4. **File Relay** — Cache size, cache hit rate, file transfer latency
5. **Sync** — Queue size, sync latency, conflict rate
6. **Agent** — Heartbeat status, deployment status, drift detection

### Logging

All services emit structured JSON logs:

```json
{
  "timestamp": "2025-01-15T10:30:00Z",
  "level": "INFO",
  "target": "ornix_api::routes::tenants",
  "message": "Tenant created",
  "tenant_id": "a0000000-...",
  "actor_id": "c0000000-...",
  "request_id": "req-abc123",
  "trace_id": "trace-xyz789",
  "span": { "method": "POST", "path": "/v1/tenants" }
}
```

**Log levels:**
- `ERROR` — Service failure, requires immediate attention
- `WARN` — Degraded operation, potential issue
- `INFO` — Normal operations (tenant created, deployment started)
- `DEBUG` — Detailed debugging (SQL queries, event payloads)
- `TRACE` — Very verbose (serialization details, internal state)

**Sensitive data is never logged** — passwords, tokens, and file contents are excluded from log output.

### Tracing

Distributed tracing via OpenTelemetry:

- **API requests** — Span per HTTP request with method, path, status
- **Database queries** — Span per SQL query with query text (parameterized)
- **NATS events** — Span per publish/consume with subject and event type
- **Sync operations** — Span per sync cycle with operation count

## Backup

### PostgreSQL Backup

```bash
# Manual base backup
pg_basebackup -h localhost -U ornix -D /backup/$(date +%Y%m%d) -Ft -z

# Continuous WAL archiving (production)
# Configure archive_mode=on and archive_command in postgresql.conf
```

### Restore from Backup

```bash
# Stop the API server
systemctl stop ornix-api

# Restore from base backup
pg_restore -h localhost -U ornix -d ornix /backup/20250115/base.tar.gz

# Replay WAL files
# PostgreSQL will automatically replay archived WAL on startup

# Verify data integrity
./scripts/migrate.sh  # Verify schema is up to date
```

### MinIO Backup

```bash
# Mirror bucket to backup location
mc mirror local/ornix-system /backup/minio/$(date +%Y%m%d)/

# Or enable versioning and lifecycle policies
mc version enable local/ornix-system
```

## Troubleshooting

### API Server Won't Start

| Symptom | Possible Cause | Solution |
|---|---|---|
| Connection refused to PostgreSQL | Database not running | `docker compose up -d postgres` |
| Migration error | Schema drift | Check `sqlx migrate info`, re-run migrations |
| Port already in use | Another process on port 3000 | `lsof -i :3000` and kill the process |
| OIDC connection error | Keycloak not configured | Check `OIDC_ISSUER_URL` in `.env` |

### Database Connection Pool Exhausted

```
ERROR: no available connections in pool
```

**Solutions:**
1. Increase `SQLX_MAX_CONNECTIONS` in `.env`
2. Check for long-running queries: `SELECT * FROM pg_stat_activity WHERE state = 'active'`
3. Add pgBouncer for connection pooling in production

### NATS Connection Issues

```
ERROR: nats: connection refused
```

**Solutions:**
1. Check NATS is running: `curl http://localhost:8222/healthz`
2. Check JetStream state: `curl http://localhost:8222/jsz`
3. Restart NATS: `docker compose restart nats`

### Agent Not Reporting

| Symptom | Possible Cause | Solution |
|---|---|---|
| No heartbeat for 5+ minutes | Agent crashed | SSH into node, check agent logs |
| Deployment stuck in `pending` | Artifact download failed | Check MinIO connectivity, verify artifact signature |
| Agent reports wrong version | Update failed | Check agent logs, verify desired state in Control Plane |

### File Relay Cache Full

```
ERROR: relay cache size exceeded maximum
```

**Solutions:**
1. Reduce `SHARED_STORAGE_CACHE_GRACE_PERIOD_HOURS` in `.env`
2. Reduce `SHARED_STORAGE_MAX_CACHE_SIZE_GB` in `.env`
3. Manually clean cache: `rm -rf /tmp/ornix-cache/*`
4. Check cleanup job is running: search logs for `cache_cleanup`

### Tenant Isolation Breach

If you suspect cross-tenant data access:

1. **Immediate:** Check RLS policies are enabled: `SELECT * FROM pg_policies WHERE schemaname = 'public'`
2. **Audit:** Query `audit_events` for the affected tenant and timeframe
3. **Verify:** Run RLS test suite: `cargo test --features integration rls`
4. **Report:** Follow the security incident response procedure

### Useful Commands

```bash
# Check service health
curl http://localhost:3000/health/ready

# Check database connectivity
psql "$DATABASE_URL" -c "SELECT 1"

# Check NATS status
curl http://localhost:8222/healthz

# Check Redis
redis-cli ping

# View recent audit events
psql "$DATABASE_URL" -c "SELECT * FROM audit_events ORDER BY created_at DESC LIMIT 20"

# Check active sessions
psql "$DATABASE_URL" -c "SELECT * FROM sessions WHERE expires_at > NOW()"

# Monitor outbox lag
psql "$DATABASE_URL" -c "SELECT COUNT(*) FROM outbox_events WHERE published_at IS NULL"

# Force outbox replay (emergency)
psql "$DATABASE_URL" -c "UPDATE outbox_events SET published_at = NULL WHERE retry_count < 3"
```
