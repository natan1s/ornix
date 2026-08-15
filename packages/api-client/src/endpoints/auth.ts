import type { OrnixClient } from '../client.js';
import type { ApiResponse } from '../types.js';

/**
 * Authentication API endpoints.
 */
export function authEndpoints(client: OrnixClient) {
  return {
    /** Authenticate with email and password. Returns tokens. */
    async login(email: string, password: string): Promise<ApiResponse<AuthTokens>> {
      return client.post<AuthTokens>('/auth/login', { email, password });
    },

    /** End the current session. */
    async logout(): Promise<ApiResponse<void>> {
      return client.post<void>('/auth/logout');
    },

    /** Exchange a refresh token for a new access token. */
    async refresh(refreshToken: string): Promise<ApiResponse<AuthTokens>> {
      return client.post<AuthTokens>('/auth/refresh', { refreshToken });
    },

    /** Get the currently authenticated user's profile. */
    async me(): Promise<ApiResponse<AuthUser>> {
      return client.get<AuthUser>('/auth/me');
    },
  };
}

/** Tokens returned after successful authentication. */
export interface AuthTokens {
  accessToken: string;
  refreshToken: string;
  expiresIn: number;
  tokenType: string;
}

/** Authenticated user profile. */
export interface AuthUser {
  id: string;
  email: string;
  name: string;
  avatarUrl?: string;
  tenants: AuthUserTenant[];
}

/** A tenant the user has access to. */
export interface AuthUserTenant {
  id: string;
  name: string;
  role: string;
}
