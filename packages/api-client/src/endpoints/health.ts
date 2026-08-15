import type { OrnixClient } from '../client.js';
import type { ApiResponse } from '../types.js';

/**
 * Health check and system status API endpoints.
 */
export function healthEndpoints(client: OrnixClient) {
  return {
    /** Basic health check — returns OK if the API is reachable. */
    async check(): Promise<ApiResponse<HealthStatus>> {
      return client.get<HealthStatus>('/health');
    },

    /** Detailed health check including all service dependencies. */
    async detailed(): Promise<ApiResponse<DetailedHealthStatus>> {
      return client.get<DetailedHealthStatus>('/health/detailed');
    },

    /** Get the current API version info. */
    async version(): Promise<ApiResponse<VersionInfo>> {
      return client.get<VersionInfo>('/health/version');
    },
  };
}

/** Basic health status response. */
export interface HealthStatus {
  status: 'ok' | 'degraded' | 'down';
  timestamp: string;
}

/** Detailed health status including dependent services. */
export interface DetailedHealthStatus {
  status: 'ok' | 'degraded' | 'down';
  timestamp: string;
  services: {
    database: ServiceHealth;
    redis: ServiceHealth;
    storage: ServiceHealth;
    email: ServiceHealth;
  };
  uptime: number;
}

/** Health of a single dependent service. */
export interface ServiceHealth {
  status: 'ok' | 'degraded' | 'down';
  latencyMs?: number;
  message?: string;
}

/** API version information. */
export interface VersionInfo {
  version: string;
  commit: string;
  buildDate: string;
  environment: string;
}
