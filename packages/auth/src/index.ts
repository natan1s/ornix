// ── Context & Hooks ─────────────────────────────────────────────────
export {
  AuthProvider,
  useAuth,
  type AuthProviderProps,
  type AuthContextValue,
  type AuthState,
  type AuthUser,
  type AuthTenant,
} from "./context.js";

// ── Custom Hooks ────────────────────────────────────────────────────
export {
  useAuthState,
  useIsAuthenticated,
  useCurrentTenant,
  useCurrentRole,
  useRequireAuth,
} from "./hooks.js";

// ── OIDC ────────────────────────────────────────────────────────────
export {
  configureOidc,
  getOidcConfig,
  buildOidcAuthUrl,
  parseOidcCallback,
  buildOidcLogoutUrl,
  type OidcConfig,
} from "./oidc.js";

// ── Token Management ────────────────────────────────────────────────
export {
  TokenManager,
  tokenManager,
  type TokenInfo,
  type TokenExpiryState,
} from "./tokens.js";
