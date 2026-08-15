import { useState, useEffect } from "react";
import { PageHeader, SyncStatus } from "@ornix/ui";
import type { SyncStatusType } from "@ornix/ui";
import {
  LayoutDashboard,
  Package,
  ShoppingCart,
  DollarSign,
  TrendingUp,
  ArrowUpRight,
  ArrowDownRight,
  RefreshCw,
} from "lucide-react";
import { getSyncStatus, triggerSync } from "../lib/platform";

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

interface StatCardProps {
  title: string;
  value: string;
  change?: string;
  changeType?: "positive" | "negative" | "neutral";
  icon: React.ReactNode;
}

interface ActivityItem {
  id: string;
  description: string;
  timestamp: string;
  type: "sale" | "restock" | "alert";
}

// ---------------------------------------------------------------------------
// Dashboard
// ---------------------------------------------------------------------------

export default function Dashboard() {
  const [syncState, setSyncState] = useState<SyncStatusType>("idle");
  const [lastSynced, setLastSynced] = useState<string | null>(null);

  useEffect(() => {
    loadSyncStatus();
  }, []);

  async function loadSyncStatus() {
    const result = await getSyncStatus();
    if (result) {
      setSyncState(result.state as SyncStatusType);
      setLastSynced(result.last_synced_at ?? null);
    }
  }

  async function handleSync() {
    setSyncState("syncing");
    await triggerSync();
    await loadSyncStatus();
  }

  return (
    <div className="space-y-6">
      <PageHeader title="Dashboard" description="Overview of your business">
        <div className="flex items-center gap-3">
          <SyncStatus status={syncState} lastSynced={lastSynced} />
          <button
            type="button"
            onClick={handleSync}
            disabled={syncState === "syncing"}
            className="inline-flex items-center gap-1.5 rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-50 transition-colors"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${syncState === "syncing" ? "animate-spin" : ""}`} />
            Sync
          </button>
        </div>
      </PageHeader>

      {/* Stats Grid */}
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <StatCard
          title="Total Products"
          value="1,284"
          change="+12%"
          changeType="positive"
          icon={<Package className="h-4 w-4" />}
        />
        <StatCard
          title="Sales Today"
          value="47"
          change="+8%"
          changeType="positive"
          icon={<ShoppingCart className="h-4 w-4" />}
        />
        <StatCard
          title="Revenue"
          value="$12,430"
          change="-3%"
          changeType="negative"
          icon={<DollarSign className="h-4 w-4" />}
        />
        <StatCard
          title="Growth"
          value="15.2%"
          change="+2.1%"
          changeType="positive"
          icon={<TrendingUp className="h-4 w-4" />}
        />
      </div>

      {/* Activity & Quick Actions */}
      <div className="grid gap-6 lg:grid-cols-3">
        {/* Recent Activity */}
        <div className="lg:col-span-2 rounded-lg border bg-card p-6">
          <h3 className="text-lg font-semibold mb-4">Recent Activity</h3>
          <div className="space-y-3">
            {sampleActivity.map((item) => (
              <ActivityRow key={item.id} item={item} />
            ))}
          </div>
        </div>

        {/* Quick Actions */}
        <div className="rounded-lg border bg-card p-6">
          <h3 className="text-lg font-semibold mb-4">Quick Actions</h3>
          <div className="space-y-2">
            <QuickAction label="Add New Product" icon={<Package className="h-4 w-4" />} />
            <QuickAction label="Create Invoice" icon={<ShoppingCart className="h-4 w-4" />} />
            <QuickAction label="View Reports" icon={<TrendingUp className="h-4 w-4" />} />
            <QuickAction label="Manage Team" icon={<LayoutDashboard className="h-4 w-4" />} />
          </div>
        </div>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// StatCard
// ---------------------------------------------------------------------------

function StatCard({ title, value, change, changeType = "neutral", icon }: StatCardProps) {
  return (
    <div className="rounded-lg border bg-card p-6">
      <div className="flex items-center justify-between">
        <span className="text-sm font-medium text-muted-foreground">{title}</span>
        <span className="rounded-md bg-muted p-2 text-muted-foreground">{icon}</span>
      </div>
      <div className="mt-3">
        <span className="text-2xl font-bold">{value}</span>
        {change && (
          <span
            className={`ml-2 inline-flex items-center text-xs font-medium ${
              changeType === "positive"
                ? "text-success"
                : changeType === "negative"
                  ? "text-destructive"
                  : "text-muted-foreground"
            }`}
          >
            {changeType === "positive" ? (
              <ArrowUpRight className="mr-0.5 h-3 w-3" />
            ) : changeType === "negative" ? (
              <ArrowDownRight className="mr-0.5 h-3 w-3" />
            ) : null}
            {change}
          </span>
        )}
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// ActivityRow
// ---------------------------------------------------------------------------

function ActivityRow({ item }: { item: ActivityItem }) {
  const typeStyles: Record<ActivityItem["type"], string> = {
    sale: "bg-success/10 text-success",
    restock: "bg-info/10 text-info",
    alert: "bg-warning/10 text-warning",
  };

  return (
    <div className="flex items-center gap-3 rounded-md border p-3">
      <span className={`rounded-full px-2 py-0.5 text-xs font-medium ${typeStyles[item.type]}`}>
        {item.type}
      </span>
      <span className="flex-1 text-sm">{item.description}</span>
      <span className="text-xs text-muted-foreground">{item.timestamp}</span>
    </div>
  );
}

// ---------------------------------------------------------------------------
// QuickAction
// ---------------------------------------------------------------------------

function QuickAction({ label, icon }: { label: string; icon: React.ReactNode }) {
  return (
    <button
      type="button"
      className="flex w-full items-center gap-3 rounded-md border px-3 py-2.5 text-sm font-medium hover:bg-accent hover:text-accent-foreground transition-colors"
    >
      {icon}
      {label}
    </button>
  );
}

// ---------------------------------------------------------------------------
// Sample data
// ---------------------------------------------------------------------------

const sampleActivity: ActivityItem[] = [
  {
    id: "1",
    description: "Sale #1042 — 3 items to PT Maju Jaya",
    timestamp: "2 min ago",
    type: "sale",
  },
  {
    id: "2",
    description: "Restocked 50 units of SKU-00891",
    timestamp: "15 min ago",
    type: "restock",
  },
  {
    id: "3",
    description: "Low stock alert: SKU-00123 (3 remaining)",
    timestamp: "1 hr ago",
    type: "alert",
  },
  {
    id: "4",
    description: "Sale #1041 — 1 item to CV Berkah",
    timestamp: "2 hrs ago",
    type: "sale",
  },
  {
    id: "5",
    description: "Restocked 200 units of SKU-00456",
    timestamp: "3 hrs ago",
    type: "restock",
  },
];
