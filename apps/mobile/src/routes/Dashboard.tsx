import { useState, useEffect } from "react";
import { SyncStatus } from "@ornix/ui";
import type { SyncStatusType } from "@ornix/ui";
import {
  Package,
  ShoppingCart,
  TrendingUp,
  ArrowUpRight,
  ArrowDownRight,
  RefreshCw,
  Wifi,
  WifiOff,
  ChevronRight,
} from "lucide-react";
import { getSyncStatus, triggerSync, getNetworkStatus } from "../lib/platform";

// ---------------------------------------------------------------------------
// Dashboard — Mobile-optimized with compact cards
// ---------------------------------------------------------------------------

export default function Dashboard() {
  const [syncState, setSyncState] = useState<SyncStatusType>("idle");
  const [lastSynced, setLastSynced] = useState<string | null>(null);
  const [isOnline, setIsOnline] = useState(true);

  useEffect(() => {
    loadStatus();
  }, []);

  async function loadStatus() {
    const [syncResult, networkResult] = await Promise.all([
      getSyncStatus(),
      getNetworkStatus(),
    ]);
    if (syncResult) {
      setSyncState(syncResult.state as SyncStatusType);
      setLastSynced(syncResult.last_synced_at ?? null);
    }
    if (networkResult) {
      setIsOnline(networkResult.online);
    }
  }

  async function handleSync() {
    setSyncState("syncing");
    await triggerSync();
    await loadStatus();
  }

  return (
    <div className="flex flex-col">
      {/* Status bar */}
      <div className="flex items-center justify-between border-b px-4 py-3">
        <div className="flex items-center gap-2">
          <h1 className="text-lg font-bold">Ornix</h1>
          <span className={`inline-flex items-center gap-1 text-xs ${isOnline ? "text-success" : "text-destructive"}`}>
            {isOnline ? <Wifi className="h-3 w-3" /> : <WifiOff className="h-3 w-3" />}
            {isOnline ? "Online" : "Offline"}
          </span>
        </div>
        <button
          type="button"
          onClick={handleSync}
          disabled={syncState === "syncing"}
          className="inline-flex items-center gap-1 rounded-md bg-primary px-2.5 py-1 text-xs font-medium text-primary-foreground disabled:opacity-50"
        >
          <RefreshCw className={`h-3 w-3 ${syncState === "syncing" ? "animate-spin" : ""}`} />
          Sync
        </button>
      </div>

      <div className="space-y-4 p-4">
        {/* Sync status indicator */}
        <SyncStatus status={syncState} lastSynced={lastSynced} />

        {/* Stats Cards — compact 2x2 grid */}
        <div className="grid grid-cols-2 gap-3">
          <CompactStatCard
            title="Products"
            value="1,284"
            change="+12%"
            positive
            icon={<Package className="h-4 w-4" />}
          />
          <CompactStatCard
            title="Sales"
            value="47"
            change="+8%"
            positive
            icon={<ShoppingCart className="h-4 w-4" />}
          />
          <CompactStatCard
            title="Revenue"
            value="$12.4K"
            change="-3%"
            positive={false}
            icon={<TrendingUp className="h-4 w-4" />}
          />
          <CompactStatCard
            title="Growth"
            value="15.2%"
            change="+2.1%"
            positive
            icon={<TrendingUp className="h-4 w-4" />}
          />
        </div>

        {/* Recent Activity */}
        <div className="rounded-lg border bg-card">
          <div className="flex items-center justify-between border-b px-4 py-3">
            <h2 className="text-sm font-semibold">Recent Activity</h2>
            <button type="button" className="text-xs text-ornix-brand font-medium">
              View All
            </button>
          </div>
          <div className="divide-y">
            {sampleActivity.map((item) => (
              <div key={item.id} className="flex items-center gap-3 px-4 py-3">
                <span
                  className={`shrink-0 rounded-full px-2 py-0.5 text-[10px] font-semibold ${
                    item.type === "sale"
                      ? "bg-success/10 text-success"
                      : item.type === "restock"
                        ? "bg-info/10 text-info"
                        : "bg-warning/10 text-warning"
                  }`}
                >
                  {item.type.toUpperCase()}
                </span>
                <span className="flex-1 text-xs line-clamp-1">{item.description}</span>
                <ChevronRight className="h-3.5 w-3.5 text-muted-foreground shrink-0" />
              </div>
            ))}
          </div>
        </div>

        {/* Quick Actions */}
        <div className="rounded-lg border bg-card">
          <div className="border-b px-4 py-3">
            <h2 className="text-sm font-semibold">Quick Actions</h2>
          </div>
          <div className="grid grid-cols-2 divide-x divide-y">
            <MobileQuickAction label="New Sale" icon={<ShoppingCart className="h-5 w-5" />} />
            <MobileQuickAction label="Add Stock" icon={<Package className="h-5 w-5" />} />
            <MobileQuickAction label="Scan Item" icon={<TrendingUp className="h-5 w-5" />} />
            <MobileQuickAction label="Reports" icon={<TrendingUp className="h-5 w-5" />} />
          </div>
        </div>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// CompactStatCard
// ---------------------------------------------------------------------------

function CompactStatCard({
  title,
  value,
  change,
  positive,
  icon,
}: {
  title: string;
  value: string;
  change: string;
  positive: boolean;
  icon: React.ReactNode;
}) {
  return (
    <div className="rounded-lg border bg-card p-3">
      <div className="flex items-center justify-between">
        <span className="text-[10px] font-medium uppercase tracking-wider text-muted-foreground">
          {title}
        </span>
        <span className="rounded bg-muted p-1 text-muted-foreground">{icon}</span>
      </div>
      <div className="mt-1.5">
        <span className="text-lg font-bold">{value}</span>
        <span
          className={`ml-1 inline-flex items-center text-[10px] font-medium ${
            positive ? "text-success" : "text-destructive"
          }`}
        >
          {positive ? <ArrowUpRight className="h-2.5 w-2.5" /> : <ArrowDownRight className="h-2.5 w-2.5" />}
          {change}
        </span>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// MobileQuickAction
// ---------------------------------------------------------------------------

function MobileQuickAction({ label, icon }: { label: string; icon: React.ReactNode }) {
  return (
    <button
      type="button"
      className="flex flex-col items-center justify-center gap-1.5 py-4 text-muted-foreground hover:bg-accent hover:text-accent-foreground transition-colors"
    >
      {icon}
      <span className="text-xs font-medium">{label}</span>
    </button>
  );
}

// ---------------------------------------------------------------------------
// Sample data
// ---------------------------------------------------------------------------

const sampleActivity = [
  { id: "1", description: "Sale #1042 — 3 items to PT Maju Jaya", type: "sale" as const },
  { id: "2", description: "Restocked 50 units of SKU-00891", type: "restock" as const },
  { id: "3", description: "Low stock alert: SKU-00123", type: "alert" as const },
  { id: "4", description: "Sale #1041 — 1 item to CV Berkah", type: "sale" as const },
];
