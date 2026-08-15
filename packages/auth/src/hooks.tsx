"use client";

import { useAuth, type AuthTenant } from "./context.js";

/**
 * Returns the full auth state and actions.
 * Must be used within an <AuthProvider>.
 *
 * Usage:
 *   const { user, isAuthenticated, logout } = useAuthState();
 */
export function useAuthState() {
  return useAuth();
}

/**
 * Returns whether the user is currently authenticated.
 *
 * Usage:
 *   const isLoggedIn = useIsAuthenticated();
 */
export function useIsAuthenticated(): boolean {
  const { isAuthenticated } = useAuth();
  return isAuthenticated;
}

/**
 * Returns the currently active tenant, or null if none is selected.
 *
 * Usage:
 *   const tenant = useCurrentTenant();
 */
export function useCurrentTenant(): AuthTenant | null {
  const { currentTenant } = useAuth();
  return currentTenant;
}

/**
 * Returns the current user's role in the active tenant.
 *
 * Usage:
 *   const role = useCurrentRole();
 */
export function useCurrentRole(): string | null {
  const { currentRole } = useAuth();
  return currentRole;
}

/**
 * Hook that requires authentication. If the user is not authenticated
 * and loading is complete, it calls the provided redirect callback.
 *
 * Usage:
 *   useRequireAuth(() => navigate('/login'));
 *
 * @param onUnauthenticated - Callback invoked when the user is not authenticated
 *                             and the auth state has finished loading.
 */
export function useRequireAuth(onUnauthenticated: () => void): void {
  const { isAuthenticated, isLoading } = useAuth();

  // We use a micro-effect so the redirect doesn't happen during render
  // but still fires synchronously enough to prevent protected content flash.
  if (!isAuthenticated && !isLoading) {
    // Queue the redirect for after the current render
    // Using a microtask-like approach via queueMicrotask
    queueMicrotask(() => {
      onUnauthenticated();
    });
  }
}
