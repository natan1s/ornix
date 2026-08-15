import { cn } from "../../lib/utils";

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

export type StatusVariant = "online" | "offline" | "busy" | "away" | "error" | "warning" | "syncing";
export type StatusSize = "sm" | "md" | "lg";

export interface StatusIndicatorProps {
  /** Status variant controlling the dot color */
  status?: StatusVariant;
  /** Optional label text next to the dot */
  label?: string;
  /** Dot size */
  size?: StatusSize;
  /** Whether to show a pulse animation (auto-enabled for "syncing") */
  pulse?: boolean;
  /** Additional class name */
  className?: string;
}

// ---------------------------------------------------------------------------
// Variant mapping
// ---------------------------------------------------------------------------

const variantColors: Record<StatusVariant, string> = {
  online: "bg-success",
  offline: "bg-muted-foreground",
  busy: "bg-destructive",
  away: "bg-warning",
  error: "bg-destructive",
  warning: "bg-warning",
  syncing: "bg-info",
};

const sizeClasses: Record<StatusSize, string> = {
  sm: "h-2 w-2",
  md: "h-2.5 w-2.5",
  lg: "h-3 w-3",
};

// ---------------------------------------------------------------------------
// Static variant metadata
// ---------------------------------------------------------------------------

export const statusVariants = {
  status: ["online", "offline", "busy", "away", "error", "warning", "syncing"] as const,
  size: ["sm", "md", "lg"] as const,
};

// ---------------------------------------------------------------------------
// StatusIndicator
// ---------------------------------------------------------------------------

export function StatusIndicator({
  status = "online",
  label,
  size = "md",
  pulse = false,
  className,
}: StatusIndicatorProps) {
  const shouldPulse = pulse || status === "syncing";

  return (
    <span className={cn("inline-flex items-center gap-2", className)}>
      <span className="relative flex">
        {shouldPulse && (
          <span
            className={cn(
              "absolute inline-flex h-full w-full animate-pulse-glow rounded-full opacity-75",
              variantColors[status],
            )}
          />
        )}
        <span
          className={cn(
            "relative inline-flex rounded-full",
            sizeClasses[size],
            variantColors[status],
          )}
        />
      </span>
      {label && <span className="text-sm text-muted-foreground">{label}</span>}
    </span>
  );
}
