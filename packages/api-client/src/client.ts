import type {
  ApiResponse,
  ApiError,
  RequestConfig,
  RequestInterceptor,
  ResponseInterceptor,
} from './types.js';

/**
 * Core HTTP client for the Ornix API.
 * Handles authentication, request/response interceptors, and error handling.
 */
export class OrnixClient {
  private baseUrl: string;
  private accessToken: string | null = null;
  private requestInterceptors: RequestInterceptor[] = [];
  private responseInterceptors: ResponseInterceptor[] = [];

  constructor(baseUrl: string) {
    this.baseUrl = baseUrl;
  }

  // ── Token Management ──────────────────────────────────────────────

  /** Set the access token used for authenticated requests. */
  setAccessToken(token: string | null): void {
    this.accessToken = token;
  }

  /** Get the current access token. */
  getAccessToken(): string | null {
    return this.accessToken;
  }

  // ── Interceptors ──────────────────────────────────────────────────

  /** Add a request interceptor (e.g. to inject custom headers). */
  addRequestInterceptor(interceptor: RequestInterceptor): void {
    this.requestInterceptors.push(interceptor);
  }

  /** Add a response interceptor (e.g. to handle token refresh on 401). */
  addResponseInterceptor(interceptor: ResponseInterceptor): void {
    this.responseInterceptors.push(interceptor);
  }

  /** Remove all request interceptors. */
  clearRequestInterceptors(): void {
    this.requestInterceptors = [];
  }

  /** Remove all response interceptors. */
  clearResponseInterceptors(): void {
    this.responseInterceptors = [];
  }

  // ── HTTP Methods ──────────────────────────────────────────────────

  async get<T>(path: string, config?: RequestConfig): Promise<ApiResponse<T>> {
    return this.request<T>('GET', path, undefined, config);
  }

  async post<T>(path: string, body?: unknown, config?: RequestConfig): Promise<ApiResponse<T>> {
    return this.request<T>('POST', path, body, config);
  }

  async put<T>(path: string, body?: unknown, config?: RequestConfig): Promise<ApiResponse<T>> {
    return this.request<T>('PUT', path, body, config);
  }

  async patch<T>(path: string, body?: unknown, config?: RequestConfig): Promise<ApiResponse<T>> {
    return this.request<T>('PATCH', path, body, config);
  }

  async delete<T>(path: string, config?: RequestConfig): Promise<ApiResponse<T>> {
    return this.request<T>('DELETE', path, undefined, config);
  }

  // ── Core Request ──────────────────────────────────────────────────

  private async request<T>(
    method: string,
    path: string,
    body?: unknown,
    config?: RequestConfig,
  ): Promise<ApiResponse<T>> {
    const url = `${this.baseUrl}${path}`;

    let headers: Record<string, string> = {
      'Content-Type': 'application/json',
      ...config?.headers,
    };

    if (this.accessToken) {
      headers['Authorization'] = `Bearer ${this.accessToken}`;
    }

    // Apply request interceptors
    for (const interceptor of this.requestInterceptors) {
      const result = interceptor({ url, method, headers, body });
      headers = result.headers;
    }

    try {
      const response = await fetch(url, {
        method,
        headers,
        body: body !== undefined ? JSON.stringify(body) : undefined,
        signal: config?.signal,
      });

      // Apply response interceptors
      for (const interceptor of this.responseInterceptors) {
        await interceptor(response.clone());
      }

      if (!response.ok) {
        const errorBody = await response.json().catch(() => null);
        const error: ApiError = {
          code: errorBody?.code ?? `HTTP_${response.status}`,
          message: errorBody?.message ?? response.statusText,
          status: response.status,
          details: errorBody?.details,
        };
        return { success: false, error };
      }

      const data: T = await response.json();
      return { success: true, data };
    } catch (err) {
      const error: ApiError = {
        code: 'NETWORK_ERROR',
        message: err instanceof Error ? err.message : 'An unknown network error occurred',
        status: 0,
      };
      return { success: false, error };
    }
  }
}
