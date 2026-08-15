/**
 * Common shared schemas used across the application.
 */

/** Sort direction. */
export type SortOrder = 'asc' | 'desc';

/** Pagination parameters for list requests. */
export interface PaginationSchema {
  page: number;
  pageSize: number;
  total: number;
  totalPages: number;
  hasNext: boolean;
  hasPrev: boolean;
}

/** Sort parameters for list requests. */
export interface SortSchema {
  sortBy: string;
  sortOrder: SortOrder;
}

/** Filter parameters for list requests. */
export interface FilterSchema {
  field: string;
  operator: FilterOperator;
  value: unknown;
}

/** Supported filter operators. */
export type FilterOperator =
  | 'eq'
  | 'neq'
  | 'gt'
  | 'gte'
  | 'lt'
  | 'lte'
  | 'contains'
  | 'startsWith'
  | 'endsWith'
  | 'in'
  | 'notIn'
  | 'isNull'
  | 'isNotNull'
  | 'between';
