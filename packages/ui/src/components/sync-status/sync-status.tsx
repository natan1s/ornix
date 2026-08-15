import { cn } from "../../lib/utils";
import { CheckCircle2, Loader2, WifiOff, AlertCircle } from "lucide-react";

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

export type SyncStatusType = "synced" | "syncing" | "offline" | "error";

export interface SyncStatusProps {
  /** Current sync status */
  status: SyncStatusType;
  /** Timestamp of the last successful sync */
  lastSyncAt?: Date | string;
  /** Additional class name */
  className?: string;
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

function formatRelativeTime(date: Date | string): string {
  const d = typeof date === "string" ? new Date(date) : date;
  const now = new Date();
  const diffMs = now.getTime() - d.getTime();
  const diffSec = Math.floor(diffMs / 1000);
  const diffMin = Math.floor(diffSec / 60);
  const diffHour = Math.floor(diffMin / 60);

  if (diffSec < 60) return "just now";
  if (diffMin < 60) return `${diffMin}m ago`;
  if (diffHour < 24) return `${diffHour}h ago`;
  return d.toLocaleDateString();
}

// ---------------------------------------------------------------------------
// Status config
// ---------------------------------------------------------------------------

const statusConfig: Record<
  SyncStatusType,
  { icon: typeof CheckCircle2; label: string; className: string }
> = {
  synced: {
    icon: CheckCircle2,
    label: "Synced",
    className: "text-success",
  },
  syncing: {
    icon: Loader2,
    label: "Syncing",
    className: "text-info",
  },
  offline: {
    icon: WifiOff,
    label: "Offline",
    className: "text-muted-foreground",
  },
  error: {
    icon: AlertCircle,
    label: "Sync error",
    className: "text-destructive",
  },
};

// ---------------------------------------------------------------------------
// SyncStatus
// ---------------------------------------------------------------------------

export function SyncStatus({
  status,
  lastSyncAt,
  className,
}: SyncStatusProps) {
  const config = statusConfig[status];
  const Icon = config.icon;

  return (
    <div className={cn("inline-flex items-center gap-2 text-sm", className)}>
      <Icon
        className={cn(
          "h-4 w-4",
          config.className,
          status === "syncing" && "animate-spin",
        )}
      />
      <span className={config.className}>{config.label}</span>
      {lastSyncAt && status !== "syncing" && (
        <span className="text-muted-foreground">
          · {formatRelativeTime(lastSyncAt)}
        </span>
      )}
    </div>
  );
}
