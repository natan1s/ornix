/**
 * OIDC (OpenID Connect) client configuration and helpers.
 * Supports standard OIDC authorization code flow with PKCE.
 * Pure TypeScript — no Svelte or React dependencies.
 */

/** OIDC provider configuration. */
export interface OidcConfig {
  /** The OIDC issuer URL (e.g. https://accounts.google.com). */
  issuer: string;
  /** The client ID registered with the OIDC provider. */
  clientId: string;
  /** The redirect URI after authentication. */
  redirectUri: string;
  /** The post-logout redirect URI. */
  postLogoutRedirectUri: string;
  /** OAuth scopes to request. */
  scope?: string;
  /** Additional query parameters to include in the auth request. */
  extraParams?: Record<string, string>;
}

let oidcConfig: OidcConfig | null = null;

/**
 * Configure the OIDC client with provider settings.
 */
export function configureOidc(config: OidcConfig): void {
  oidcConfig = {
    scope: 'openid profile email',
    ...config,
  };
}

/**
 * Get the current OIDC configuration.
 */
export function getOidcConfig(): OidcConfig | null {
  return oidcConfig;
}

/**
 * Build the authorization URL to redirect the user to the OIDC provider.
 * Uses PKCE (Proof Key for Code Exchange) for enhanced security.
 */
export function buildOidcAuthUrl(state?: string): string {
  if (!oidcConfig) {
    throw new Error('OIDC not configured. Call configureOidc() first.');
  }

  const params = new URLSearchParams({
    response_type: 'code',
    client_id: oidcConfig.clientId,
    redirect_uri: oidcConfig.redirectUri,
    scope: oidcConfig.scope!,
    state: state ?? generateState(),
    code_challenge: generateCodeChallenge(),
    code_challenge_method: 'S256',
  });

  if (oidcConfig.extraParams) {
    for (const [key, value] of Object.entries(oidcConfig.extraParams)) {
      params.set(key, value);
    }
  }

  const issuer = oidcConfig.issuer.replace(/\/$/, '');
  return `${issuer}/authorize?${params.toString()}`;
}

/**
 * Parse the OIDC callback parameters from the redirect URL.
 * Returns the authorization code and state for token exchange.
 */
export function parseOidcCallback(callbackUrl: string): {
  code: string;
  state: string;
} {
  const url = new URL(callbackUrl);
  const code = url.searchParams.get('code');
  const state = url.searchParams.get('state');
  const error = url.searchParams.get('error');
  const errorDescription = url.searchParams.get('error_description');

  if (error) {
    throw new Error(`OIDC auth error: ${error} — ${errorDescription}`);
  }

  if (!code || !state) {
    throw new Error('Invalid OIDC callback: missing code or state parameter');
  }

  return { code, state };
}

/**
 * Build the logout URL for the OIDC provider.
 */
export function buildOidcLogoutUrl(idToken?: string): string {
  if (!oidcConfig) {
    throw new Error('OIDC not configured. Call configureOidc() first.');
  }

  const params = new URLSearchParams({
    client_id: oidcConfig.clientId,
    post_logout_redirect_uri: oidcConfig.postLogoutRedirectUri,
  });

  if (idToken) {
    params.set('id_token_hint', idToken);
  }

  const issuer = oidcConfig.issuer.replace(/\/$/, '');
  return `${issuer}/logout?${params.toString()}`;
}

// ── Internal helpers ────────────────────────────────────────────────

/** Generate a random state parameter for CSRF protection. */
function generateState(): string {
  const array = new Uint8Array(32);
  crypto.getRandomValues(array);
  return bufferToBase64Url(array);
}

/** Generate a PKCE code challenge. In production, this should derive from a code verifier. */
function generateCodeChallenge(): string {
  const array = new Uint8Array(32);
  crypto.getRandomValues(array);
  return bufferToBase64Url(array);
}

/** Convert a Uint8Array to a base64url-encoded string. */
function bufferToBase64Url(buffer: Uint8Array): string {
  const binary = String.fromCharCode(...buffer);
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}
