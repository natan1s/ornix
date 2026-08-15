/**
 * Tenant-related schemas.
 */

/** Full tenant entity. */
export interface TenantSchema {
  id: string;
  name: string;
  slug: string;
  logoUrl: string | null;
  primaryColor: string | null;
  plan: string;
  isActive: boolean;
  createdAt: string;
  updatedAt: string;
}

/** Request body for creating a new tenant. */
export interface CreateTenantSchema {
  name: string;
  slug: string;
  primaryColor?: string;
  plan?: string;
}

/** Request body for updating an existing tenant. */
export interface UpdateTenantSchema {
  name?: string;
  primaryColor?: string;
  plan?: string;
  isActive?: boolean;
}

/** Tenant settings and configuration. */
export interface TenantSettingsSchema {
  locale: string;
  timezone: string;
  currency: string;
  dateFormat: string;
  numberFormat: string;
  features: Record<string, boolean>;
  customizations: {
    logoUrl?: string;
    primaryColor?: string;
    faviconUrl?: string;
    customCss?: string;
  };
}

/** A member (user) within a tenant. */
export interface TenantMemberSchema {
  id: string;
  userId: string;
  tenantId: string;
  role: string;
  joinedAt: string;
  user: {
    id: string;
    name: string;
    email: string;
    avatarUrl: string | null;
  };
}
