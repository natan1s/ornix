import { BrowserRouter, Routes, Route, Navigate } from "react-router-dom";
import { NavShell } from "@ornix/ui";
import type { NavItem, UserInfo } from "@ornix/ui";
import {
  LayoutDashboard,
  Package,
  Settings,
  FileText,
  BarChart3,
  Users,
} from "lucide-react";
import Dashboard from "./routes/Dashboard";
import Inventory from "./routes/Inventory";
import SettingsPage from "./routes/Settings";

// ---------------------------------------------------------------------------
// Navigation items
// ---------------------------------------------------------------------------

const navItems: NavItem[] = [
  { label: "Dashboard", href: "/dashboard", icon: <LayoutDashboard className="h-4 w-4" /> },
  { label: "Inventory", href: "/inventory", icon: <Package className="h-4 w-4" /> },
  { label: "Invoices", href: "/invoices", icon: <FileText className="h-4 w-4" />, badge: "3" },
  { label: "Reports", href: "/reports", icon: <BarChart3 className="h-4 w-4" /> },
  { label: "Team", href: "/team", icon: <Users className="h-4 w-4" /> },
  { label: "Settings", href: "/settings", icon: <Settings className="h-4 w-4" /> },
];

// ---------------------------------------------------------------------------
// Placeholder user info (in production, fetched from auth context)
// ---------------------------------------------------------------------------

const currentUser: UserInfo = {
  name: "Admin",
  email: "admin@ornix.dev",
};

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

export default function App() {
  return (
    <BrowserRouter>
      <NavShell
        brand="Ornix"
        items={navItems}
        user={currentUser}
        onSignOut={() => {
          // In production, call auth.signOut() and redirect
          console.info("Sign out clicked");
        }}
      >
        <Routes>
          <Route path="/dashboard" element={<Dashboard />} />
          <Route path="/inventory" element={<Inventory />} />
          <Route path="/settings" element={<SettingsPage />} />
          {/* Placeholder routes */}
          <Route
            path="/invoices"
            element={<PlaceholderPage title="Invoices" description="Invoice management coming soon." />}
          />
          <Route
            path="/reports"
            element={<PlaceholderPage title="Reports" description="Reporting and analytics coming soon." />}
          />
          <Route
            path="/team"
            element={<PlaceholderPage title="Team" description="Team management coming soon." />}
          />
          <Route path="/" element={<Navigate to="/dashboard" replace />} />
          <Route path="*" element={<Navigate to="/dashboard" replace />} />
        </Routes>
      </NavShell>
    </BrowserRouter>
  );
}

// ---------------------------------------------------------------------------
// Placeholder page for routes not yet implemented
// ---------------------------------------------------------------------------

function PlaceholderPage({ title, description }: { title: string; description: string }) {
  return (
    <div className="flex flex-col items-center justify-center py-24 text-center">
      <div className="rounded-full bg-muted p-4 mb-4">
        <Package className="h-8 w-8 text-muted-foreground" />
      </div>
      <h2 className="text-2xl font-semibold">{title}</h2>
      <p className="mt-2 text-sm text-muted-foreground max-w-md">{description}</p>
    </div>
  );
}
