import { useState } from "react";
import { BrowserRouter, Routes, Route, Navigate } from "react-router-dom";
import {
  Home,
  ScanLine,
  Package,
  User,
} from "lucide-react";
import Dashboard from "./routes/Dashboard";
import Scan from "./routes/Scan";
import Stock from "./routes/Stock";
import Profile from "./routes/Profile";

// ---------------------------------------------------------------------------
// Tab definition
// ---------------------------------------------------------------------------

interface Tab {
  label: string;
  href: string;
  icon: React.ReactNode;
}

const tabs: Tab[] = [
  { label: "Home", href: "/home", icon: <Home className="h-5 w-5" /> },
  { label: "Scan", href: "/scan", icon: <ScanLine className="h-5 w-5" /> },
  { label: "Stock", href: "/stock", icon: <Package className="h-5 w-5" /> },
  { label: "Profile", href: "/profile", icon: <User className="h-5 w-5" /> },
];

// ---------------------------------------------------------------------------
// App — Mobile-optimized layout with bottom tab navigation
// ---------------------------------------------------------------------------

export default function App() {
  return (
    <BrowserRouter>
      <div className="flex h-screen flex-col bg-background">
        {/* Main content area — scrollable */}
        <main className="flex-1 overflow-y-auto">
          <Routes>
            <Route path="/home" element={<Dashboard />} />
            <Route path="/scan" element={<Scan />} />
            <Route path="/stock" element={<Stock />} />
            <Route path="/profile" element={<Profile />} />
            <Route path="/" element={<Navigate to="/home" replace />} />
            <Route path="*" element={<Navigate to="/home" replace />} />
          </Routes>
        </main>

        {/* Bottom tab bar */}
        <BottomTabBar tabs={tabs} />
      </div>
    </BrowserRouter>
  );
}

// ---------------------------------------------------------------------------
// BottomTabBar
// ---------------------------------------------------------------------------

function BottomTabBar({ tabs }: { tabs: Tab[] }) {
  const [active, setActive] = useState("/home");

  return (
    <nav className="flex items-center border-t bg-background safe-area-bottom">
      {tabs.map((tab) => {
        const isActive = active === tab.href;
        return (
          <a
            key={tab.href}
            href={tab.href}
            onClick={(e) => {
              e.preventDefault();
              setActive(tab.href);
              // In production, use react-router navigation
              window.history.pushState({}, "", tab.href);
              window.dispatchEvent(new PopStateEvent("popstate"));
            }}
            className={`flex flex-1 flex-col items-center gap-0.5 py-2 text-xs transition-colors ${
              isActive
                ? "text-ornix-brand"
                : "text-muted-foreground"
            }`}
          >
            {tab.icon}
            <span className="font-medium">{tab.label}</span>
          </a>
        );
      })}
    </nav>
  );
}
