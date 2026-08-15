/**
 * User-related schemas.
 */

/** User role within a tenant. */
export type UserRole = 'owner' | 'admin' | 'manager' | 'member' | 'viewer';

/** Full user entity. */
export interface UserSchema {
  id: string;
  email: string;
  name: string;
  avatarUrl: string | null;
  isActive: boolean;
  emailVerified: boolean;
  lastLoginAt: string | null;
  createdAt: string;
  updatedAt: string;
}

/** Request body for creating a user (admin action). */
export interface CreateUserSchema {
  name: string;
  email: string;
  password: string;
  role?: UserRole;
  sendInvite?: boolean;
}

/** Request body for updating a user. */
export interface UpdateUserSchema {
  name?: string;
  email?: string;
  avatarUrl?: string;
  isActive?: boolean;
  role?: UserRole;
}
