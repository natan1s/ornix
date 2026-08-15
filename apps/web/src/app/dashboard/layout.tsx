"use client";

import Link from "next/link";
import {
  LayoutDashboard,
  Package,
  ShoppingCart,
  Truck,
  Calculator,
  Users,
  UserCog,
  Settings,
} from "lucide-react";
import { NavShell, type NavItem, type UserInfo } from "@ornix/ui";
import { TenantSwitcher, type Tenant } from "@ornix/ui";
import { SyncStatus } from "@ornix/ui";

const navItems: NavItem[] = [
  { label: "Dashboard", href: "/dashboard", icon: <LayoutDashboard className="h-4 w-4" />, active: true },
  { label: "Inventory", href: "/dashboard/inventory", icon: <Package className="h-4 w-4" /> },
  { label: "Sales", href: "/dashboard/sales", icon: <ShoppingCart className="h-4 w-4" /> },
  { label: "Purchasing", href: "/dashboard/purchasing", icon: <Truck className="h-4 w-4" /> },
  { label: "Accounting", href: "/dashboard/accounting", icon: <Calculator className="h-4 w-4" /> },
  { label: "CRM", href: "/dashboard/crm", icon: <Users className="h-4 w-4" /> },
  { label: "HR", href: "/dashboard/hr", icon: <UserCog className="h-4 w-4" /> },
  { label: "Settings", href: "/settings", icon: <Settings className="h-4 w-4" /> },
];

const tenants: Tenant[] = [
  { id: "acme-corp", name: "Acme Corp", color: "264 80% 55%" },
  { id: "globex", name: "Globex Inc", color: "145 70% 45%" },
  { id: "wayne-enterprises", name: "Wayne Enterprises", color: "25 90% 55%" },
];

const user: UserInfo = {
  name: "Alex Morgan",
  email: "alex@acmecorp.com",
};

export default function DashboardLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <NavShell
      brand="Ornix"
      items={navItems}
      user={user}
      onSignOut={() => {
        window.location.href = "/auth/login";
      }}
      sidebar={
        <div className="flex h-full flex-col">
          {/* Brand */}
          <div className="flex h-14 items-center border-b border-ornix-sidebar-border px-4">
            <Link href="/" className="flex items-center gap-2">
              <div className="flex h-7 w-7 items-center justify-center rounded-md bg-ornix-brand text-ornix-brand-foreground">
                <LayoutDashboard className="h-3.5 w-3.5" />
              </div>
              <span className="text-lg font-bold tracking-tight">Ornix</span>
            </Link>
          </div>

          {/* Tenant Switcher */}
          <div className="border-b border-ornix-sidebar-border p-3">
            <TenantSwitcher
              tenants={tenants}
              currentTenantId="acme-corp"
              onSwitch={(id) => console.log("Switch to tenant:", id)}
            />
          </div>

          {/* Navigation */}
          <nav className="flex-1 space-y-1 overflow-y-auto p-2">
            {navItems.map((item) => (
              <Link
                key={item.href}
                href={item.href}
                className={`flex items-center gap-3 rounded-md px-3 py-2 text-sm transition-colors hover:bg-ornix-sidebar-accent hover:text-ornix-sidebar-foreground ${
                  item.active
                    ? "bg-ornix-sidebar-accent text-ornix-sidebar-foreground"
                    : ""
                }`}
              >
                {item.icon && <span className="shrink-0">{item.icon}</span>}
                <span className="flex-1">{item.label}</span>
                {item.badge && (
                  <span className="rounded-full bg-primary/20 px-2 py-0.5 text-xs text-primary">
                    {item.badge}
                  </span>
                )}
              </Link>
            ))}
          </nav>

          {/* Sync Status */}
          <div className="border-t border-ornix-sidebar-border p-3">
            <SyncStatus status="synced" lastSyncAt={new Date()} />
          </div>
        </div>
      }
    >
      {children}
    </NavShell>
  );
}
