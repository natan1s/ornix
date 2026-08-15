import { cn } from "../../lib/utils";
import { ArrowUpDown, ArrowUp, ArrowDown } from "lucide-react";
import { useState, useCallback, type ReactNode } from "react";

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

export interface DataGridColumn<T = Record<string, unknown>> {
  key: keyof T & string;
  label: string;
  sortable?: boolean;
  width?: string;
  render?: (value: T[keyof T], row: T) => ReactNode;
}

export type SortDirection = "asc" | "desc" | null;

export interface DataGridSortState {
  key: string;
  direction: SortDirection;
}

export interface DataGridProps<T = Record<string, unknown>> {
  /** Column definitions */
  columns: DataGridColumn<T>[];
  /** Row data */
  data: T[];
  /** Show loading skeleton */
  loading?: boolean;
  /** Message when data is empty */
  emptyMessage?: string;
  /** Callback when a row is clicked */
  onRowClick?: (row: T, index: number) => void;
  /** Callback when a column is sorted */
  onSort?: (key: string, direction: SortDirection) => void;
  /** Current sort state (controlled) */
  sortState?: DataGridSortState;
  /** Additional class name for the wrapper */
  className?: string;
}

// ---------------------------------------------------------------------------
// Skeleton helpers
// ---------------------------------------------------------------------------

function SkeletonRow({ columns }: { columns: DataGridColumn<Record<string, unknown>>[] }) {
  return (
    <tr className="border-b transition-colors">
      {columns.map((col) => (
        <td key={col.key} className="p-4 align-middle">
          <div className="h-4 w-3/4 animate-pulse rounded bg-muted" />
        </td>
      ))}
    </tr>
  );
}

// ---------------------------------------------------------------------------
// Sort indicator
// ---------------------------------------------------------------------------

function SortIndicator({ direction }: { direction: SortDirection }) {
  if (direction === "asc") return <ArrowUp className="ml-1 inline h-3 w-3" />;
  if (direction === "desc") return <ArrowDown className="ml-1 inline h-3 w-3" />;
  return <ArrowUpDown className="ml-1 inline h-3 w-3 opacity-40" />;
}

// ---------------------------------------------------------------------------
// DataGrid
// ---------------------------------------------------------------------------

export function DataGrid<T extends Record<string, unknown>>({
  columns,
  data,
  loading = false,
  emptyMessage = "No data available",
  onRowClick,
  onSort,
  sortState: controlledSort,
  className,
}: DataGridProps<T>) {
  const [internalSort, setInternalSort] = useState<DataGridSortState>({ key: "", direction: null });
  const sort = controlledSort ?? internalSort;

  const handleSort = useCallback(
    (key: string) => {
      let nextDirection: SortDirection;
      if (sort.key === key) {
        nextDirection = sort.direction === "asc" ? "desc" : sort.direction === "desc" ? null : "asc";
      } else {
        nextDirection = "asc";
      }

      if (!controlledSort) {
        setInternalSort({ key, direction: nextDirection });
      }
      onSort?.(key, nextDirection);
    },
    [sort, controlledSort, onSort],
  );

  return (
    <div className={cn("w-full space-y-4", className)}>
      <div className="rounded-md border">
        <table className="w-full caption-bottom text-sm">
          <thead className="[&_tr]:border-b">
            <tr className="border-b transition-colors hover:bg-muted/50">
              {columns.map((column) => (
                <th
                  key={column.key}
                  className={cn(
                    "h-12 px-4 text-left align-middle font-medium text-muted-foreground",
                    column.sortable && "cursor-pointer select-none hover:text-foreground",
                  )}
                  style={column.width ? { width: column.width } : undefined}
                  onClick={column.sortable ? () => handleSort(column.key) : undefined}
                >
                  {column.label}
                  {column.sortable && <SortIndicator direction={sort.key === column.key ? sort.direction : null} />}
                </th>
              ))}
            </tr>
          </thead>
          <tbody className="[&_tr:last-child]:border-0">
            {loading ? (
              Array.from({ length: 5 }).map((_, i) => <SkeletonRow key={i} columns={columns as DataGridColumn<Record<string, unknown>>[]} />)
            ) : data.length === 0 ? (
              <tr>
                <td colSpan={columns.length} className="p-8 text-center text-muted-foreground">
                  {emptyMessage}
                </td>
              </tr>
            ) : (
              data.map((row, rowIndex) => (
                <tr
                  key={rowIndex}
                  className={cn(
                    "border-b transition-colors hover:bg-muted/50",
                    onRowClick && "cursor-pointer",
                  )}
                  onClick={onRowClick ? () => onRowClick(row, rowIndex) : undefined}
                >
                  {columns.map((column) => (
                    <td key={column.key} className="p-4 align-middle">
                      {column.render
                        ? column.render(row[column.key], row)
                        : String(row[column.key] ?? "\u2014")}
                    </td>
                  ))}
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
