/**
 * Authentication-related schemas.
 */

/** Request body for login. */
export interface LoginSchema {
  email: string;
  password: string;
}

/** Request body for registration. */
export interface RegisterSchema {
  name: string;
  email: string;
  password: string;
  confirmPassword: string;
  tenantName?: string;
  inviteCode?: string;
}

/** JWT token payload returned after authentication. */
export interface TokenSchema {
  accessToken: string;
  refreshToken: string;
  expiresIn: number;
  tokenType: 'Bearer';
}

/** Request body for refreshing an access token. */
export interface RefreshTokenSchema {
  refreshToken: string;
}

/** Supported authentication providers. */
export type AuthProvider = 'email' | 'google' | 'microsoft' | 'github' | 'oidc';
