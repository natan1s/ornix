/**
 * Token management for the Ornix auth system.
 * Handles access tokens, refresh tokens, and expiry tracking.
 * Pure TypeScript — no Svelte or React dependencies.
 * Uses sessionStorage for persistence across page reloads within the same session.
 */

/** Stored token information. */
export interface TokenInfo {
  accessToken: string;
  refreshToken: string;
  expiresIn: number;
  tokenType: string;
  obtainedAt: number;
}

/** The current state of token expiry. */
export type TokenExpiryState = 'valid' | 'expiring' | 'expired' | 'none';

/** Buffer time (in seconds) before actual expiry to consider a token "expiring". */
const EXPIRY_BUFFER_SECONDS = 60;

/** Session storage key for persisted tokens. */
const STORAGE_KEY = 'ornix:tokens';

/**
 * Token manager class.
 * Stores tokens in memory and provides methods for expiry tracking and persistence.
 * Uses sessionStorage for persistence across page reloads within the same browser session.
 */
export class TokenManager {
  private _tokens: TokenInfo | null = null;
  private _refreshTimer: ReturnType<typeof setTimeout> | null = null;
  private _onRefreshNeeded: (() => Promise<void>) | null = null;

  // ── Storage ─────────────────────────────────────────────────────

  /** Store tokens after a successful authentication. */
  setTokens(tokens: Omit<TokenInfo, 'obtainedAt'>): void {
    this._tokens = {
      ...tokens,
      obtainedAt: Date.now(),
    };
    this.scheduleRefresh();
  }

  /** Get the current access token. */
  getAccessToken(): string | null {
    return this._tokens?.accessToken ?? null;
  }

  /** Get the current refresh token. */
  getRefreshToken(): string | null {
    return this._tokens?.refreshToken ?? null;
  }

  /** Get the full token info. */
  getTokenInfo(): TokenInfo | null {
    return this._tokens;
  }

  /** Clear all stored tokens. */
  clearTokens(): void {
    this._tokens = null;
    if (this._refreshTimer) {
      clearTimeout(this._refreshTimer);
      this._refreshTimer = null;
    }
  }

  // ── Expiry Tracking ─────────────────────────────────────────────

  /** Check if the access token is expired. */
  isTokenExpired(): boolean {
    if (!this._tokens) return true;
    const expiresAt = this._tokens.obtainedAt + this._tokens.expiresIn * 1000;
    return Date.now() >= expiresAt;
  }

  /** Check if the access token will expire within the buffer period. */
  isTokenExpiring(): boolean {
    if (!this._tokens) return true;
    const expiresAt = this._tokens.obtainedAt + this._tokens.expiresIn * 1000;
    const bufferMs = EXPIRY_BUFFER_SECONDS * 1000;
    return Date.now() >= expiresAt - bufferMs;
  }

  /** Check if the access token is valid (not expired). */
  isTokenValid(): boolean {
    if (!this._tokens) return false;
    return !this.isTokenExpired();
  }

  /** Get the current expiry state of the token. */
  getExpiryState(): TokenExpiryState {
    if (!this._tokens) return 'none';
    if (this.isTokenExpired()) return 'expired';
    if (this.isTokenExpiring()) return 'expiring';
    return 'valid';
  }

  /** Get the number of seconds until the token expires. */
  getSecondsUntilExpiry(): number {
    if (!this._tokens) return 0;
    const expiresAt = this._tokens.obtainedAt + this._tokens.expiresIn * 1000;
    return Math.max(0, Math.floor((expiresAt - Date.now()) / 1000));
  }

  // ── Refresh Scheduling ──────────────────────────────────────────

  /** Set the callback to invoke when a token refresh is needed. */
  setOnRefreshNeeded(callback: (() => Promise<void>) | null): void {
    this._onRefreshNeeded = callback;
  }

  /** Schedule an automatic token refresh before the token expires. */
  scheduleRefresh(): void {
    if (this._refreshTimer) {
      clearTimeout(this._refreshTimer);
    }

    if (!this._tokens) return;

    const secondsUntilExpiry = this.getSecondsUntilExpiry();
    const refreshAt = Math.max(0, secondsUntilExpiry - EXPIRY_BUFFER_SECONDS);

    this._refreshTimer = setTimeout(() => {
      this._onRefreshNeeded?.();
    }, refreshAt * 1000);
  }

  // ── Persistence ─────────────────────────────────────────────────

  /** Persist tokens to sessionStorage (for the current session only). */
  persistToSession(): void {
    if (!this._tokens) {
      sessionStorage.removeItem(STORAGE_KEY);
      return;
    }
    sessionStorage.setItem(STORAGE_KEY, JSON.stringify(this._tokens));
  }

  /** Restore tokens from sessionStorage. */
  restoreFromSession(): boolean {
    const stored = sessionStorage.getItem(STORAGE_KEY);
    if (!stored) return false;

    try {
      const tokens = JSON.parse(stored) as TokenInfo;
      this._tokens = tokens;
      this.scheduleRefresh();
      return !this.isTokenExpired();
    } catch {
      sessionStorage.removeItem(STORAGE_KEY);
      return false;
    }
  }
}

/** Default singleton instance for convenience. */
export const tokenManager = new TokenManager();
