import { useState, useEffect } from "react";
import { PageHeader } from "@ornix/ui";
import { Settings as SettingsIcon, Monitor, Palette, Bell, Shield, Database, Globe } from "lucide-react";
import { getDeviceInfo, getNetworkStatus } from "../lib/platform";

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

type SettingsTab = "general" | "appearance" | "notifications" | "security" | "data" | "network";

interface SettingsSection {
  id: SettingsTab;
  label: string;
  icon: React.ReactNode;
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

export default function SettingsPage() {
  const [activeTab, setActiveTab] = useState<SettingsTab>("general");
  const [deviceInfo, setDeviceInfo] = useState<Awaited<ReturnType<typeof getDeviceInfo>> | null>(null);
  const [networkStatus, setNetworkStatus] = useState<Awaited<ReturnType<typeof getNetworkStatus>> | null>(null);

  useEffect(() => {
    async function loadPlatformInfo() {
      const [device, network] = await Promise.all([getDeviceInfo(), getNetworkStatus()]);
      setDeviceInfo(device);
      setNetworkStatus(network);
    }
    loadPlatformInfo();
  }, []);

  const sections: SettingsSection[] = [
    { id: "general", label: "General", icon: <Monitor className="h-4 w-4" /> },
    { id: "appearance", label: "Appearance", icon: <Palette className="h-4 w-4" /> },
    { id: "notifications", label: "Notifications", icon: <Bell className="h-4 w-4" /> },
    { id: "security", label: "Security", icon: <Shield className="h-4 w-4" /> },
    { id: "data", label: "Data & Storage", icon: <Database className="h-4 w-4" /> },
    { id: "network", label: "Network", icon: <Globe className="h-4 w-4" /> },
  ];

  return (
    <div className="space-y-6">
      <PageHeader title="Settings" description="Configure your Ornix desktop application" />

      <div className="grid gap-6 lg:grid-cols-4">
        {/* Settings Navigation */}
        <nav className="lg:col-span-1 space-y-1">
          {sections.map((section) => (
            <button
              key={section.id}
              type="button"
              onClick={() => setActiveTab(section.id)}
              className={`flex w-full items-center gap-3 rounded-md px-3 py-2 text-sm font-medium transition-colors ${
                activeTab === section.id
                  ? "bg-accent text-accent-foreground"
                  : "text-muted-foreground hover:bg-accent/50 hover:text-accent-foreground"
              }`}
            >
              {section.icon}
              {section.label}
            </button>
          ))}
        </nav>

        {/* Settings Content */}
        <div className="lg:col-span-3 rounded-lg border bg-card p-6">
          {activeTab === "general" && (
            <GeneralSettings deviceInfo={deviceInfo} />
          )}
          {activeTab === "appearance" && <AppearanceSettings />}
          {activeTab === "notifications" && <NotificationSettings />}
          {activeTab === "security" && <SecuritySettings />}
          {activeTab === "data" && <DataSettings />}
          {activeTab === "network" && (
            <NetworkSettings networkStatus={networkStatus} />
          )}
        </div>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// General Settings
// ---------------------------------------------------------------------------

function GeneralSettings({ deviceInfo }: { deviceInfo: Awaited<ReturnType<typeof getDeviceInfo>> | null }) {
  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-lg font-semibold">General</h3>
        <p className="text-sm text-muted-foreground mt-1">Basic application settings and device information.</p>
      </div>

      <div className="space-y-4">
        <SettingRow label="Application Version" value="0.1.0" />
        <SettingRow label="Language" value="English (US)" />
        <SettingRow label="Date Format" value="DD/MM/YYYY" />
        <SettingRow label="Currency" value="USD ($)" />
      </div>

      {deviceInfo && (
        <>
          <div className="border-t pt-4">
            <h4 className="text-sm font-semibold mb-3">Device Information</h4>
            <div className="space-y-2">
              <SettingRow label="Hostname" value={deviceInfo.hostname} />
              <SettingRow label="Operating System" value={deviceInfo.os} />
              <SettingRow label="Architecture" value={deviceInfo.arch} />
              <SettingRow label="App Version" value={deviceInfo.app_version} />
            </div>
          </div>
        </>
      )}
    </div>
  );
}

// ---------------------------------------------------------------------------
// Appearance Settings
// ---------------------------------------------------------------------------

function AppearanceSettings() {
  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-lg font-semibold">Appearance</h3>
        <p className="text-sm text-muted-foreground mt-1">Customize how Ornix looks and feels.</p>
      </div>

      <div className="space-y-4">
        <div className="flex items-center justify-between">
          <div>
            <p className="text-sm font-medium">Theme</p>
            <p className="text-xs text-muted-foreground">Choose between light and dark mode</p>
          </div>
          <select className="rounded-md border bg-background px-3 py-1.5 text-sm">
            <option>System</option>
            <option>Light</option>
            <option>Dark</option>
          </select>
        </div>

        <div className="flex items-center justify-between">
          <div>
            <p className="text-sm font-medium">Accent Color</p>
            <p className="text-xs text-muted-foreground">Customize the primary brand color</p>
          </div>
          <div className="flex gap-2">
            {["bg-ornix-brand", "bg-blue-500", "bg-green-500", "bg-purple-500", "bg-orange-500"].map(
              (color) => (
                <button
                  key={color}
                  type="button"
                  className={`h-6 w-6 rounded-full ${color} ring-2 ring-offset-2 ring-transparent hover:ring-ring transition-all`}
                />
              ),
            )}
          </div>
        </div>

        <div className="flex items-center justify-between">
          <div>
            <p className="text-sm font-medium">Sidebar Position</p>
            <p className="text-xs text-muted-foreground">Choose the sidebar position</p>
          </div>
          <select className="rounded-md border bg-background px-3 py-1.5 text-sm">
            <option>Left</option>
            <option>Right</option>
          </select>
        </div>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Notification Settings
// ---------------------------------------------------------------------------

function NotificationSettings() {
  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-lg font-semibold">Notifications</h3>
        <p className="text-sm text-muted-foreground mt-1">Configure notification preferences.</p>
      </div>

      <div className="space-y-4">
        <ToggleRow label="Low Stock Alerts" description="Get notified when products are running low" defaultChecked />
        <ToggleRow label="Sale Confirmations" description="Notification for each completed sale" defaultChecked />
        <ToggleRow label="Sync Status" description="Notify when sync completes or fails" />
        <ToggleRow label="Team Updates" description="Updates from team members" />
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Security Settings
// ---------------------------------------------------------------------------

function SecuritySettings() {
  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-lg font-semibold">Security</h3>
        <p className="text-sm text-muted-foreground mt-1">Manage security and authentication settings.</p>
      </div>

      <div className="space-y-4">
        <ToggleRow label="Auto-lock" description="Lock the application after 5 minutes of inactivity" defaultChecked />
        <ToggleRow label="Require Password on Launch" description="Prompt for password when starting the app" />
        <div className="flex items-center justify-between">
          <div>
            <p className="text-sm font-medium">Session Timeout</p>
            <p className="text-xs text-muted-foreground">Duration before automatic logout</p>
          </div>
          <select className="rounded-md border bg-background px-3 py-1.5 text-sm">
            <option>15 minutes</option>
            <option>30 minutes</option>
            <option>1 hour</option>
            <option>4 hours</option>
            <option>Never</option>
          </select>
        </div>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Data Settings
// ---------------------------------------------------------------------------

function DataSettings() {
  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-lg font-semibold">Data & Storage</h3>
        <p className="text-sm text-muted-foreground mt-1">Manage local data and offline storage.</p>
      </div>

      <div className="space-y-4">
        <ToggleRow label="Offline Mode" description="Cache data for offline use" defaultChecked />
        <ToggleRow label="Auto-sync" description="Automatically sync when online" defaultChecked />
        <div className="flex items-center justify-between">
          <div>
            <p className="text-sm font-medium">Storage Used</p>
            <p className="text-xs text-muted-foreground">Local database and cache</p>
          </div>
          <span className="text-sm text-muted-foreground">24.5 MB</span>
        </div>
        <div className="flex items-center justify-between">
          <div>
            <p className="text-sm font-medium">Clear Cache</p>
            <p className="text-xs text-muted-foreground">Remove all cached data</p>
          </div>
          <button
            type="button"
            className="rounded-md border px-3 py-1.5 text-sm font-medium hover:bg-accent hover:text-accent-foreground transition-colors"
          >
            Clear
          </button>
        </div>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Network Settings
// ---------------------------------------------------------------------------

function NetworkSettings({ networkStatus }: { networkStatus: Awaited<ReturnType<typeof getNetworkStatus>> | null }) {
  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-lg font-semibold">Network</h3>
        <p className="text-sm text-muted-foreground mt-1">Network connectivity and API configuration.</p>
      </div>

      <div className="space-y-4">
        <div className="flex items-center justify-between">
          <div>
            <p className="text-sm font-medium">Connection Status</p>
            <p className="text-xs text-muted-foreground">Current network connectivity</p>
          </div>
          <span className={`inline-flex items-center gap-1.5 text-sm ${networkStatus?.online ? "text-success" : "text-destructive"}`}>
            <span className={`h-2 w-2 rounded-full ${networkStatus?.online ? "bg-success" : "bg-destructive"}`} />
            {networkStatus?.online ? "Online" : "Offline"}
          </span>
        </div>

        {networkStatus?.kind && (
          <SettingRow label="Connection Type" value={networkStatus.kind} />
        )}

        <div className="flex items-center justify-between">
          <div>
            <p className="text-sm font-medium">API Endpoint</p>
            <p className="text-xs text-muted-foreground">Server URL for API requests</p>
          </div>
          <code className="rounded bg-muted px-2 py-1 text-xs">https://api.ornix.dev</code>
        </div>

        <ToggleRow label="WiFi-Only Sync" description="Only sync data when connected to WiFi" />
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Shared components
// ---------------------------------------------------------------------------

function SettingRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between">
      <p className="text-sm font-medium">{label}</p>
      <span className="text-sm text-muted-foreground">{value}</span>
    </div>
  );
}

function ToggleRow({
  label,
  description,
  defaultChecked = false,
}: {
  label: string;
  description: string;
  defaultChecked?: boolean;
}) {
  const [checked, setChecked] = useState(defaultChecked);

  return (
    <div className="flex items-center justify-between">
      <div>
        <p className="text-sm font-medium">{label}</p>
        <p className="text-xs text-muted-foreground">{description}</p>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={() => setChecked(!checked)}
        className={`relative inline-flex h-5 w-9 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors ${
          checked ? "bg-primary" : "bg-input"
        }`}
      >
        <span
          className={`pointer-events-none inline-block h-4 w-4 rounded-full bg-background shadow-lg ring-0 transition-transform ${
            checked ? "translate-x-4" : "translate-x-0"
          }`}
        />
      </button>
    </div>
  );
}
