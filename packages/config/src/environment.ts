/**
 * Environment configuration for the Ornix platform.
 * Reads from environment variables with sensible defaults.
 */

/** The current runtime environment. */
export type Environment = 'development' | 'staging' | 'production' | 'test';

/** OIDC provider configuration. */
export interface OidcProviderConfig {
  issuer: string;
  clientId: string;
  redirectUri: string;
  postLogoutRedirectUri: string;
  scope?: string;
}

/** Full environment configuration. */
export interface EnvironmentConfig {
  /** The runtime environment. */
  environment: Environment;
  /** The base URL for the Ornix API. */
  apiBaseUrl: string;
  /** The base URL for the Ornix web app. */
  appBaseUrl: string;
  /** Whether the app is running in development mode. */
  isDev: boolean;
  /** Whether the app is running in production mode. */
  isProd: boolean;
  /** Whether the app is running in test mode. */
  isTest: boolean;
  /** OIDC provider configuration. */
  oidc: OidcProviderConfig;
  /** Feature flags. */
  features: {
    enableOfflineMode: boolean;
    enableBarcodeScanning: boolean;
    enablePrinting: boolean;
    enableMultiTenant: boolean;
  };
  /** Logging configuration. */
  logging: {
    level: 'debug' | 'info' | 'warn' | 'error';
    enableRemoteLogging: boolean;
  };
}

/**
 * Safely read an environment variable from import.meta.env or process.env.
 */
function getEnvVar(key: string): string | undefined {
  // Try import.meta.env (Vite-style)
  try {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const meta = import.meta as any;
    if (meta?.env && typeof meta.env === 'object' && key in meta.env) {
      return String(meta.env[key]);
    }
  } catch {
    // import.meta not available
  }

  // Try process.env (Node.js / Next.js)
  try {
    if (typeof process !== 'undefined' && process.env && key in process.env) {
      return process.env[key];
    }
  } catch {
    // process not available
  }

  return undefined;
}

/**
 * Get the current environment name.
 */
export function getEnvironment(): Environment {
  const env = getEnvVar('VITE_ENV') ?? getEnvVar('NODE_ENV') ?? 'development';

  if (env === 'production' || env === 'staging' || env === 'test') {
    return env;
  }
  return 'development';
}

/**
 * Get the API base URL.
 */
export function getApiUrl(): string {
  const envUrl = getEnvVar('VITE_API_URL') ?? getEnvVar('NEXT_PUBLIC_API_URL');

  if (envUrl) return envUrl;

  const environment = getEnvironment();
  switch (environment) {
    case 'production':
      return 'https://api.ornix.app';
    case 'staging':
      return 'https://api-staging.ornix.app';
    case 'test':
      return 'http://localhost:3000';
    default:
      return 'http://localhost:3000';
  }
}

/**
 * Get the OIDC provider configuration.
 */
export function getOidcConfig(): OidcProviderConfig {
  const appBaseUrl = getEnvVar('VITE_APP_BASE_URL') ?? getEnvVar('NEXT_PUBLIC_APP_BASE_URL') ?? 'http://localhost:5173';

  return {
    issuer: getEnvVar('VITE_OIDC_ISSUER') ?? 'https://auth.ornix.app',
    clientId: getEnvVar('VITE_OIDC_CLIENT_ID') ?? 'ornix-web',
    redirectUri: getEnvVar('VITE_OIDC_REDIRECT_URI') ?? `${appBaseUrl}/auth/callback`,
    postLogoutRedirectUri: getEnvVar('VITE_OIDC_POST_LOGOUT_URI') ?? `${appBaseUrl}/auth/login`,
    scope: getEnvVar('VITE_OIDC_SCOPE') ?? 'openid profile email',
  };
}

/** Whether the app is running in development mode. */
export function isDevelopment(): boolean {
  return getEnvironment() === 'development';
}

/** Whether the app is running in production mode. */
export function isProduction(): boolean {
  return getEnvironment() === 'production';
}

/** Whether the app is running in test mode. */
export function isTest(): boolean {
  return getEnvironment() === 'test';
}

/**
 * Fully resolved environment configuration.
 * Lazy-evaluated on first access.
 */
let _config: EnvironmentConfig | null = null;

export function config(): EnvironmentConfig {
  if (_config) return _config;

  const environment = getEnvironment();
  const apiBaseUrl = getApiUrl();
  const appBaseUrl = getEnvVar('VITE_APP_BASE_URL') ?? getEnvVar('NEXT_PUBLIC_APP_BASE_URL') ?? 'http://localhost:5173';

  _config = {
    environment,
    apiBaseUrl,
    appBaseUrl,
    isDev: environment === 'development',
    isProd: environment === 'production',
    isTest: environment === 'test',
    oidc: getOidcConfig(),
    features: {
      enableOfflineMode: getEnvVar('VITE_FEATURE_OFFLINE') === 'true' || environment === 'production',
      enableBarcodeScanning: getEnvVar('VITE_FEATURE_BARCODE') === 'true',
      enablePrinting: getEnvVar('VITE_FEATURE_PRINTING') !== 'false',
      enableMultiTenant: getEnvVar('VITE_FEATURE_MULTI_TENANT') !== 'false',
    },
    logging: {
      level: environment === 'production' ? 'warn' : environment === 'test' ? 'error' : 'debug',
      enableRemoteLogging: environment === 'production',
    },
  };

  return _config;
}
