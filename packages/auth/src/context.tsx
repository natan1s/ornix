"use client";

import {
  createContext,
  useContext,
  useState,
  useCallback,
  useEffect,
  type ReactNode,
} from "react";
import { tokenManager } from "./tokens.js";
import type { TokenInfo } from "./tokens.js";

// ── Types ────────────────────────────────────────────────────────────

/** A tenant the user has access to. */
export interface AuthTenant {
  id: string;
  name: string;
  slug: string;
  role: string;
  primaryColor?: string;
  logoUrl?: string;
}

/** Authenticated user profile. */
export interface AuthUser {
  id: string;
  email: string;
  name: string;
  avatarUrl?: string;
  tenants: AuthTenant[];
}

/** The full auth state shape. */
export interface AuthState {
  /** The currently authenticated user, or null if not logged in. */
  user: AuthUser | null;
  /** Whether the user is authenticated. */
  isAuthenticated: boolean;
  /** Whether auth state is still being loaded (e.g. on app startup). */
  isLoading: boolean;
  /** The currently selected/active tenant. */
  currentTenant: AuthTenant | null;
  /** The user's role in the current tenant. */
  currentRole: string | null;
  /** Any error that occurred during auth operations. */
  error: string | null;
}

/** Methods exposed by the AuthProvider. */
export interface AuthActions {
  /** Set the authenticated user and update derived state. */
  setUser: (user: AuthUser | null) => void;
  /** Switch the active tenant context. */
  selectTenant: (tenantId: string) => void;
  /** Set an auth error message. */
  setAuthError: (message: string) => void;
  /** Reset the auth state to its initial (logged-out) state. */
  resetAuthState: () => void;
  /** Store tokens after a successful login. */
  setTokens: (tokens: Omit<TokenInfo, "obtainedAt">) => void;
  /** Clear tokens and reset auth state (full logout). */
  logout: () => void;
}

/** Combined shape of the auth context value. */
export interface AuthContextValue extends AuthState, AuthActions {}

// ── Initial state ────────────────────────────────────────────────────

const initialAuthState: AuthState = {
  user: null,
  isAuthenticated: false,
  isLoading: true,
  currentTenant: null,
  currentRole: null,
  error: null,
};

// ── Context ──────────────────────────────────────────────────────────

const AuthContext = createContext<AuthContextValue | null>(null);

// ── Provider ─────────────────────────────────────────────────────────

export interface AuthProviderProps {
  children: ReactNode;
  /** Optional callback invoked when a token refresh is needed. */
  onRefreshNeeded?: () => Promise<void>;
}

/**
 * AuthProvider wraps the application and provides auth state + actions
 * to all child components via React Context.
 *
 * Usage:
 *   <AuthProvider onRefreshNeeded={handleRefresh}>
 *     <App />
 *   </AuthProvider>
 */
export function AuthProvider({ children, onRefreshNeeded }: AuthProviderProps) {
  const [state, setState] = useState<AuthState>(initialAuthState);

  // Wire up token refresh callback
  useEffect(() => {
    if (onRefreshNeeded) {
      tokenManager.setOnRefreshNeeded(onRefreshNeeded);
    }
    return () => {
      tokenManager.setOnRefreshNeeded(null);
    };
  }, [onRefreshNeeded]);

  // Attempt to restore tokens from sessionStorage on mount
  useEffect(() => {
    const restored = tokenManager.restoreFromSession();
    if (!restored) {
      setState((prev) => ({ ...prev, isLoading: false }));
    }
  }, []);

  const setUser = useCallback((user: AuthUser | null) => {
    setState((prev) => {
      // Auto-select the first tenant if none is selected
      let currentTenant = prev.currentTenant;
      let currentRole = prev.currentRole;
      if (user && !currentTenant) {
        const firstTenant = user.tenants[0];
        if (firstTenant) {
          currentTenant = firstTenant;
          currentRole = firstTenant.role;
        }
      }
      if (!user) {
        currentTenant = null;
        currentRole = null;
      }

      return {
        user,
        isAuthenticated: user !== null,
        isLoading: false,
        currentTenant,
        currentRole,
        error: null,
      };
    });
  }, []);

  const selectTenant = useCallback((tenantId: string) => {
    setState((prev) => {
      if (!prev.user) return prev;
      const tenant = prev.user.tenants.find((t) => t.id === tenantId) ?? null;
      return {
        ...prev,
        currentTenant: tenant,
        currentRole: tenant?.role ?? null,
      };
    });
  }, []);

  const setAuthError = useCallback((message: string) => {
    setState((prev) => ({
      ...prev,
      error: message,
      isLoading: false,
    }));
  }, []);

  const resetAuthState = useCallback(() => {
    setState({
      user: null,
      isAuthenticated: false,
      isLoading: false,
      currentTenant: null,
      currentRole: null,
      error: null,
    });
  }, []);

  const setTokens = useCallback((tokens: Omit<TokenInfo, "obtainedAt">) => {
    tokenManager.setTokens(tokens);
    tokenManager.persistToSession();
  }, []);

  const logout = useCallback(() => {
    tokenManager.clearTokens();
    tokenManager.persistToSession();
    setState({
      user: null,
      isAuthenticated: false,
      isLoading: false,
      currentTenant: null,
      currentRole: null,
      error: null,
    });
  }, []);

  const value: AuthContextValue = {
    ...state,
    setUser,
    selectTenant,
    setAuthError,
    resetAuthState,
    setTokens,
    logout,
  };

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

// ── Hook ─────────────────────────────────────────────────────────────

/**
 * useAuth hook — returns the full auth context value (state + actions).
 * Must be used within an <AuthProvider>.
 *
 * Usage:
 *   const { user, isAuthenticated, login, logout } = useAuth();
 */
export function useAuth(): AuthContextValue {
  const context = useContext(AuthContext);
  if (!context) {
    throw new Error("useAuth must be used within an <AuthProvider>");
  }
  return context;
}
