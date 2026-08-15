import { cn } from "../../lib/utils";
import { Menu } from "@base-ui/react/menu";
import { Check, ChevronDown } from "lucide-react";
import { type ReactNode } from "react";

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

export interface Tenant {
  id: string;
  name: string;
  color?: string;
  icon?: ReactNode;
}

export interface TenantSwitcherProps {
  /** Available tenants */
  tenants: Tenant[];
  /** ID of the currently selected tenant */
  currentTenantId?: string;
  /** Callback when a tenant is selected */
  onSwitch?: (tenantId: string) => void;
  /** Additional class name */
  className?: string;
}

// ---------------------------------------------------------------------------
// TenantSwitcher
// ---------------------------------------------------------------------------

export function TenantSwitcher({
  tenants,
  currentTenantId,
  onSwitch,
  className,
}: TenantSwitcherProps) {
  const currentTenant = tenants.find((t) => t.id === currentTenantId);

  return (
    <Menu.Root>
      <Menu.Trigger
        className={cn(
          "flex w-full items-center gap-2 rounded-md border border-ornix-sidebar-border",
          "bg-ornix-sidebar-accent px-3 py-2 text-sm text-ornix-sidebar-foreground",
          "transition-colors hover:bg-ornix-sidebar-accent/80",
          "outline-none focus-visible:ring-2 focus-visible:ring-ring",
          className,
        )}
      >
        {currentTenant?.color && (
          <span
            className="h-3 w-3 shrink-0 rounded-full"
            style={{ backgroundColor: `hsl(${currentTenant.color})` }}
          />
        )}
        {currentTenant?.icon}
        <span className="flex-1 truncate text-left">
          {currentTenant?.name ?? "Select tenant"}
        </span>
        <ChevronDown className="h-4 w-4 opacity-60" />
      </Menu.Trigger>

      <Menu.Portal>
        <Menu.Positioner
          className="z-50"
          sideOffset={4}
        >
          <Menu.Popup
            className={cn(
              "animate-fade-in rounded-md border bg-popover p-1 shadow-md",
              "min-w-[var(--trigger-width)]",
            )}
          >
            {tenants.map((tenant) => {
              const isActive = tenant.id === currentTenantId;
              return (
                <Menu.Item
                  key={tenant.id}
                  className={cn(
                    "flex w-full items-center gap-2 rounded-sm px-2 py-1.5 text-sm",
                    "outline-none transition-colors",
                    "hover:bg-accent hover:text-accent-foreground",
                    "focus-visible:bg-accent focus-visible:text-accent-foreground",
                    "data-[highlighted]:bg-accent data-[highlighted]:text-accent-foreground",
                    isActive && "bg-accent text-accent-foreground",
                  )}
                  onClick={() => onSwitch?.(tenant.id)}
                >
                  {tenant.color && (
                    <span
                      className="h-3 w-3 shrink-0 rounded-full"
                      style={{ backgroundColor: `hsl(${tenant.color})` }}
                    />
                  )}
                  {tenant.icon}
                  <span className="flex-1 truncate">{tenant.name}</span>
                  {isActive && <Check className="h-4 w-4 text-primary" />}
                </Menu.Item>
              );
            })}
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  );
}
