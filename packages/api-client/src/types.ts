/**
 * Standard API response wrapper.
 * Every API call returns either a successful data payload or an error.
 */
export type ApiResponse<T> = {
  success: true;
  data: T;
  error?: undefined;
} | {
  success: false;
  data?: undefined;
  error: ApiError;
};

/**
 * Structured API error returned by the server or client.
 */
export interface ApiError {
  code: string;
  message: string;
  status: number;
  details?: unknown;
}

/**
 * Paginated response wrapping a list of items with metadata.
 */
export interface PaginatedResponse<T> {
  items: T[];
  total: number;
  page: number;
  pageSize: number;
  totalPages: number;
  hasNext: boolean;
  hasPrev: boolean;
}

/**
 * Parameters for paginated requests.
 */
export interface PaginatedRequest {
  page?: number;
  pageSize?: number;
  sortBy?: string;
  sortOrder?: 'asc' | 'desc';
  search?: string;
  filters?: Record<string, unknown>;
}

/**
 * Configuration for individual HTTP requests.
 */
export interface RequestConfig {
  headers?: Record<string, string>;
  signal?: AbortSignal;
  timeout?: number;
}

/**
 * Request interceptor — can modify headers before a request is sent.
 */
export interface RequestInterceptor {
  (context: {
    url: string;
    method: string;
    headers: Record<string, string>;
    body?: unknown;
  }): { headers: Record<string, string> };
}

/**
 * Response interceptor — can observe or react to a response.
 * Useful for global error handling (e.g. token refresh on 401).
 */
export interface ResponseInterceptor {
  (response: Response): Promise<void>;
}
