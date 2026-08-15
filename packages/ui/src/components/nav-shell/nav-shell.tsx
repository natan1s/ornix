import { cn } from "../../lib/utils";
import { Menu, LogOut, ChevronDown } from "lucide-react";
import { useState, type ReactNode } from "react";

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

export interface NavItem {
  label: string;
  href: string;
  icon?: ReactNode;
  badge?: string;
  active?: boolean;
}

export interface UserInfo {
  name: string;
  email?: string;
  avatar?: string;
}

export interface NavShellProps {
  /** Content rendered in the main area */
  children: ReactNode;
  /** Brand name displayed in the sidebar header */
  brand?: string;
  /** Navigation items for the sidebar */
  items?: NavItem[];
  /** Current user info shown in the top bar */
  user?: UserInfo;
  /** Callback when user signs out */
  onSignOut?: () => void;
  /** Custom sidebar content — replaces the default sidebar entirely */
  sidebar?: ReactNode;
  /** Custom header content — replaces the default header */
  header?: ReactNode;
  /** Additional class name */
  className?: string;
}

// ---------------------------------------------------------------------------
// Mobile sidebar toggle
// ---------------------------------------------------------------------------

function MobileMenuButton({ onClick, open }: { onClick: () => void; open: boolean }) {
  return (
    <button
      type="button"
      className={cn(
        "inline-flex items-center justify-center rounded-md p-2 text-muted-foreground",
        "hover:bg-accent hover:text-accent-foreground",
        "lg:hidden",
      )}
      onClick={onClick}
      aria-label={open ? "Close sidebar" : "Open sidebar"}
    >
      {open ? (
        <svg className="h-6 w-6" fill="none" viewBox="0 0 24 24" strokeWidth="1.5" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" d="M6 18L18 6M6 6l12 12" />
        </svg>
      ) : (
        <svg className="h-6 w-6" fill="none" viewBox="0 0 24 24" strokeWidth="1.5" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" d="M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5" />
        </svg>
      )}
    </button>
  );
}

// ---------------------------------------------------------------------------
// Default sidebar
// ---------------------------------------------------------------------------

function DefaultSidebar({
  brand,
  items = [],
}: {
  brand: string;
  items: NavItem[];
}) {
  return (
    <>
      {/* Brand */}
      <div className="flex h-14 items-center border-b border-ornix-sidebar-border px-4">
        <span className="text-lg font-bold tracking-tight">{brand}</span>
      </div>

      {/* Navigation */}
      <nav className="flex-1 space-y-1 overflow-y-auto p-2">
        {items.map((item) => (
          <a
            key={item.href}
            href={item.href}
            className={cn(
              "flex items-center gap-3 rounded-md px-3 py-2 text-sm transition-colors",
              "hover:bg-ornix-sidebar-accent hover:text-ornix-sidebar-foreground",
              item.active && "bg-ornix-sidebar-accent text-ornix-sidebar-foreground",
            )}
          >
            {item.icon && <span className="shrink-0">{item.icon}</span>}
            <span className="flex-1">{item.label}</span>
            {item.badge && (
              <span className="rounded-full bg-primary/20 px-2 py-0.5 text-xs text-primary">
                {item.badge}
              </span>
            )}
          </a>
        ))}
      </nav>
    </>
  );
}

// ---------------------------------------------------------------------------
// Default header
// ---------------------------------------------------------------------------

function DefaultHeader({ user, onSignOut }: { user?: UserInfo; onSignOut?: () => void }) {
  const [userMenuOpen, setUserMenuOpen] = useState(false);

  return (
    <div className="flex items-center gap-4">
      <div className="flex-1" />
      {user && (
        <div className="relative">
          <button
            type="button"
            className={cn(
              "flex items-center gap-2 rounded-md px-3 py-1.5 text-sm",
              "hover:bg-accent hover:text-accent-foreground",
              "transition-colors",
            )}
            onClick={() => setUserMenuOpen(!userMenuOpen)}
          >
            <div className="flex h-7 w-7 items-center justify-center rounded-full bg-primary text-primary-foreground text-xs font-medium">
              {user.avatar ? (
                <img src={user.avatar} alt={user.name} className="h-7 w-7 rounded-full" />
              ) : (
                user.name.charAt(0).toUpperCase()
              )}
            </div>
            <span className="hidden sm:inline">{user.name}</span>
            <ChevronDown className="h-3 w-3 opacity-60" />
          </button>

          {userMenuOpen && (
            <div className="absolute right-0 top-full z-50 mt-1 w-48 rounded-md border bg-popover p-1 shadow-md animate-fade-in">
              <div className="px-2 py-1.5 text-sm font-medium">{user.name}</div>
              {user.email && (
                <div className="px-2 pb-1.5 text-xs text-muted-foreground">{user.email}</div>
              )}
              <div className="my-1 h-px bg-border" />
              <button
                type="button"
                className={cn(
                  "flex w-full items-center gap-2 rounded-sm px-2 py-1.5 text-sm",
                  "hover:bg-accent hover:text-accent-foreground",
                )}
                onClick={() => {
                  setUserMenuOpen(false);
                  onSignOut?.();
                }}
              >
                <LogOut className="h-4 w-4" />
                Sign out
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

// ---------------------------------------------------------------------------
// NavShell
// ---------------------------------------------------------------------------

export function NavShell({
  children,
  brand = "Ornix",
  items = [],
  user,
  onSignOut,
  sidebar,
  header,
  className,
}: NavShellProps) {
  const [mobileOpen, setMobileOpen] = useState(false);

  return (
    <div className={cn("flex h-screen overflow-hidden", className)}>
      {/* Mobile overlay */}
      {mobileOpen && (
        <div
          className="fixed inset-0 z-40 bg-black/50 lg:hidden"
          onClick={() => setMobileOpen(false)}
        />
      )}

      {/* Sidebar */}
      <aside
        className={cn(
          "flex h-full w-64 shrink-0 flex-col border-r bg-ornix-sidebar text-ornix-sidebar-foreground",
          "fixed inset-y-0 left-0 z-50 transition-transform lg:static lg:translate-x-0",
          mobileOpen ? "translate-x-0" : "-translate-x-full",
        )}
      >
        {sidebar ?? <DefaultSidebar brand={brand} items={items} />}
      </aside>

      {/* Main content area */}
      <div className="flex flex-1 flex-col overflow-hidden">
        {/* Top bar */}
        <header className="flex h-14 items-center border-b bg-background px-6">
          <MobileMenuButton
            onClick={() => setMobileOpen(!mobileOpen)}
            open={mobileOpen}
          />
          {header ?? <DefaultHeader user={user} onSignOut={onSignOut} />}
        </header>

        {/* Page content */}
        <main className="flex-1 overflow-y-auto p-6">{children}</main>
      </div>
    </div>
  );
}
