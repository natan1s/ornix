"use client";

import {
  DollarSign,
  ShoppingCart,
  Users,
  Package,
  TrendingUp,
  TrendingDown,
} from "lucide-react";
import { PageHeader } from "@ornix/ui";
import { StatusIndicator } from "@ornix/ui";
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  CardIcon,
} from "@/components/ui/card/card";
import {
  Table,
  TableHeader,
  TableBody,
  TableRow,
  TableHead,
  TableCell,
} from "@/components/ui/table/table";
import { Badge } from "@/components/ui/badge/badge";

// ── Stats Data ────────────────────────────────────────────────────────────

const stats = [
  {
    title: "Revenue",
    value: "$48,290",
    change: "+12.5%",
    trend: "up" as const,
    icon: <DollarSign className="h-5 w-5" />,
  },
  {
    title: "Orders",
    value: "1,847",
    change: "+8.2%",
    trend: "up" as const,
    icon: <ShoppingCart className="h-5 w-5" />,
  },
  {
    title: "Customers",
    value: "3,621",
    change: "-2.1%",
    trend: "down" as const,
    icon: <Users className="h-5 w-5" />,
  },
  {
    title: "Inventory",
    value: "12,493",
    change: "+4.7%",
    trend: "up" as const,
    icon: <Package className="h-5 w-5" />,
  },
];

// ── Activity Data ─────────────────────────────────────────────────────────

type ActivityStatus = "online" | "offline" | "busy" | "away" | "error" | "warning" | "syncing";

const recentActivity = [
  {
    id: "ACT-001",
    action: "Order #1847 processed",
    user: "Sarah Chen",
    time: "2 min ago",
    status: "online" as ActivityStatus,
    statusLabel: "Completed",
  },
  {
    id: "ACT-002",
    action: "Inventory sync — 43 items updated",
    user: "System",
    time: "15 min ago",
    status: "syncing" as ActivityStatus,
    statusLabel: "Syncing",
  },
  {
    id: "ACT-003",
    action: "Invoice #INV-2094 generated",
    user: "Alex Morgan",
    time: "1 hr ago",
    status: "online" as ActivityStatus,
    statusLabel: "Completed",
  },
  {
    id: "ACT-004",
    action: "Payment gateway timeout",
    user: "System",
    time: "2 hr ago",
    status: "warning" as ActivityStatus,
    statusLabel: "Warning",
  },
  {
    id: "ACT-005",
    action: "New customer onboarding — Globex Inc",
    user: "James Park",
    time: "3 hr ago",
    status: "online" as ActivityStatus,
    statusLabel: "Completed",
  },
  {
    id: "ACT-006",
    action: "Purchase order #PO-412 pending approval",
    user: "Maria Lopez",
    time: "5 hr ago",
    status: "away" as ActivityStatus,
    statusLabel: "Pending",
  },
];

// ── Dashboard Page ────────────────────────────────────────────────────────

export default function DashboardPage() {
  return (
    <div className="space-y-8">
      <PageHeader
        title="Dashboard"
        description="Overview of your business performance and recent activity."
      />

      {/* ── Stats Grid ──────────────────────────────────────────────── */}
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {stats.map((stat) => (
          <Card key={stat.title}>
            <CardHeader>
              <CardIcon>
                <span className="text-muted-foreground">{stat.icon}</span>
              </CardIcon>
              <CardTitle className="text-sm font-medium text-muted-foreground">
                {stat.title}
              </CardTitle>
            </CardHeader>
            <CardContent>
              <div className="flex items-end justify-between">
                <span className="text-2xl font-bold">{stat.value}</span>
                <span
                  className={`inline-flex items-center gap-1 text-sm font-medium ${
                    stat.trend === "up" ? "text-success" : "text-destructive"
                  }`}
                >
                  {stat.trend === "up" ? (
                    <TrendingUp className="h-4 w-4" />
                  ) : (
                    <TrendingDown className="h-4 w-4" />
                  )}
                  {stat.change}
                </span>
              </div>
            </CardContent>
          </Card>
        ))}
      </div>

      {/* ── Recent Activity ─────────────────────────────────────────── */}
      <Card>
        <CardHeader>
          <CardTitle>Recent Activity</CardTitle>
        </CardHeader>
        <CardContent>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Action</TableHead>
                <TableHead>User</TableHead>
                <TableHead>Time</TableHead>
                <TableHead>Status</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {recentActivity.map((activity) => (
                <TableRow key={activity.id}>
                  <TableCell className="font-medium">
                    {activity.action}
                  </TableCell>
                  <TableCell className="text-muted-foreground">
                    {activity.user}
                  </TableCell>
                  <TableCell className="text-muted-foreground">
                    {activity.time}
                  </TableCell>
                  <TableCell>
                    <StatusIndicator
                      status={activity.status}
                      label={activity.statusLabel}
                      size="sm"
                    />
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </CardContent>
      </Card>
    </div>
  );
}
