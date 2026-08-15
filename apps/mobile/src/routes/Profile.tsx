import { useState, useEffect } from "react";
import {
  User,
  Shield,
  Bell,
  Palette,
  Database,
  HelpCircle,
  LogOut,
  ChevronRight,
  Fingerprint,
} from "lucide-react";
import { getDeviceInfo, biometricAuth } from "../lib/platform";

// ---------------------------------------------------------------------------
// Profile — Mobile profile and settings page
// ---------------------------------------------------------------------------

export default function Profile() {
  const [deviceInfo, setDeviceInfo] = useState<Awaited<ReturnType<typeof getDeviceInfo>> | null>(null);

  useEffect(() => {
    getDeviceInfo().then(setDeviceInfo);
  }, []);

  return (
    <div className="flex flex-col">
      {/* Profile header */}
      <div className="border-b px-4 py-4">
        <div className="flex items-center gap-3">
          <div className="flex h-14 w-14 items-center justify-center rounded-full bg-primary text-primary-foreground text-lg font-bold">
            A
          </div>
          <div>
            <h2 className="text-base font-semibold">Admin</h2>
            <p className="text-xs text-muted-foreground">admin@ornix.dev</p>
          </div>
        </div>
      </div>

      {/* Settings sections */}
      <div className="space-y-4 p-4">
        {/* Account */}
        <div className="rounded-lg border bg-card">
          <div className="border-b px-4 py-2.5">
            <h3 className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Account</h3>
          </div>
          <ProfileMenuItem icon={<User className="h-4 w-4" />} label="Edit Profile" />
          <ProfileMenuItem icon={<Shield className="h-4 w-4" />} label="Security" />
          <ProfileMenuItem icon={<Fingerprint className="h-4 w-4" />} label="Biometric Login" onClick={handleBiometric} />
        </div>

        {/* Preferences */}
        <div className="rounded-lg border bg-card">
          <div className="border-b px-4 py-2.5">
            <h3 className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Preferences</h3>
          </div>
          <ProfileMenuItem icon={<Palette className="h-4 w-4" />} label="Appearance" />
          <ProfileMenuItem icon={<Bell className="h-4 w-4" />} label="Notifications" />
          <ProfileMenuItem icon={<Database className="h-4 w-4" />} label="Data & Storage" />
        </div>

        {/* Device Info */}
        {deviceInfo && (
          <div className="rounded-lg border bg-card">
            <div className="border-b px-4 py-2.5">
              <h3 className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Device</h3>
            </div>
            <div className="px-4 py-3 space-y-1.5">
              <DeviceInfoRow label="Model" value={deviceInfo.device_model} />
              <DeviceInfoRow label="OS" value={`${deviceInfo.os} ${deviceInfo.os_version}`} />
              <DeviceInfoRow label="Arch" value={deviceInfo.arch} />
              <DeviceInfoRow label="App Version" value={deviceInfo.app_version} />
            </div>
          </div>
        )}

        {/* Support */}
        <div className="rounded-lg border bg-card">
          <div className="border-b px-4 py-2.5">
            <h3 className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Support</h3>
          </div>
          <ProfileMenuItem icon={<HelpCircle className="h-4 w-4" />} label="Help & FAQ" />
        </div>

        {/* Sign out */}
        <button
          type="button"
          className="flex w-full items-center justify-center gap-2 rounded-lg border border-destructive/30 bg-destructive/5 py-3 text-sm font-medium text-destructive hover:bg-destructive/10 transition-colors"
        >
          <LogOut className="h-4 w-4" />
          Sign Out
        </button>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

async function handleBiometric() {
  try {
    const result = await biometricAuth("Authenticate to access Ornix");
    if (result) {
      console.info("Biometric auth successful");
    }
  } catch (err) {
    console.error("Biometric auth failed:", err);
  }
}

// ---------------------------------------------------------------------------
// Sub-components
// ---------------------------------------------------------------------------

function ProfileMenuItem({
  icon,
  label,
  onClick,
}: {
  icon: React.ReactNode;
  label: string;
  onClick?: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="flex w-full items-center gap-3 px-4 py-3 text-sm hover:bg-accent/50 transition-colors"
    >
      <span className="text-muted-foreground">{icon}</span>
      <span className="flex-1 text-left font-medium">{label}</span>
      <ChevronRight className="h-4 w-4 text-muted-foreground" />
    </button>
  );
}

function DeviceInfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between">
      <span className="text-xs text-muted-foreground">{label}</span>
      <span className="text-xs font-medium">{value}</span>
    </div>
  );
}
