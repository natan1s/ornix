import type { OrnixClient } from '../client.js';
import type { ApiResponse, PaginatedRequest, PaginatedResponse } from '../types.js';

/**
 * Tenant management API endpoints.
 */
export function tenantEndpoints(client: OrnixClient) {
  return {
    /** List all tenants the user has access to. */
    async list(params?: PaginatedRequest): Promise<ApiResponse<PaginatedResponse<Tenant>>> {
      const query = buildQueryString(params);
      return client.get<PaginatedResponse<Tenant>>(`/tenants${query}`);
    },

    /** Get a single tenant by ID. */
    async get(id: string): Promise<ApiResponse<Tenant>> {
      return client.get<Tenant>(`/tenants/${id}`);
    },

    /** Create a new tenant. */
    async create(data: CreateTenantRequest): Promise<ApiResponse<Tenant>> {
      return client.post<Tenant>('/tenants', data);
    },

    /** Update an existing tenant. */
    async update(id: string, data: UpdateTenantRequest): Promise<ApiResponse<Tenant>> {
      return client.patch<Tenant>(`/tenants/${id}`, data);
    },

    /** Delete a tenant. */
    async delete(id: string): Promise<ApiResponse<void>> {
      return client.delete<void>(`/tenants/${id}`);
    },

    /** Get the tenant's settings/configuration. */
    async getSettings(id: string): Promise<ApiResponse<TenantSettings>> {
      return client.get<TenantSettings>(`/tenants/${id}/settings`);
    },

    /** Update tenant settings. */
    async updateSettings(id: string, settings: Partial<TenantSettings>): Promise<ApiResponse<TenantSettings>> {
      return client.patch<TenantSettings>(`/tenants/${id}/settings`, settings);
    },
  };
}

/** A tenant entity. */
export interface Tenant {
  id: string;
  name: string;
  slug: string;
  logoUrl?: string;
  primaryColor?: string;
  plan: string;
  isActive: boolean;
  createdAt: string;
  updatedAt: string;
}

/** Request body for creating a tenant. */
export interface CreateTenantRequest {
  name: string;
  slug: string;
  primaryColor?: string;
  plan?: string;
}

/** Request body for updating a tenant. */
export interface UpdateTenantRequest {
  name?: string;
  primaryColor?: string;
  plan?: string;
}

/** Tenant settings/configuration. */
export interface TenantSettings {
  locale: string;
  timezone: string;
  currency: string;
  dateFormat: string;
  features: Record<string, boolean>;
  customizations: {
    logoUrl?: string;
    primaryColor?: string;
    faviconUrl?: string;
  };
}

/** Build a query string from paginated request params. */
function buildQueryString(params?: PaginatedRequest): string {
  if (!params) return '';
  const searchParams = new URLSearchParams();
  if (params.page !== undefined) searchParams.set('page', String(params.page));
  if (params.pageSize !== undefined) searchParams.set('pageSize', String(params.pageSize));
  if (params.sortBy) searchParams.set('sortBy', params.sortBy);
  if (params.sortOrder) searchParams.set('sortOrder', params.sortOrder);
  if (params.search) searchParams.set('search', params.search);
  const qs = searchParams.toString();
  return qs ? `?${qs}` : '';
}
