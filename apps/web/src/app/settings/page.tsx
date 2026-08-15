"use client";

import { useState } from "react";
import { User, Building2, Shield, Save } from "lucide-react";
import { PageHeader } from "@ornix/ui";
import { Button } from "@/components/ui/button/button";
import { Input } from "@/components/ui/input/input";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card/card";
import {
  Field,
  FieldLabel,
  FieldDescription,
} from "@/components/ui/field/field";
import {
  Tabs,
  TabsList,
  TabsTrigger,
  TabsContent,
} from "@/components/ui/tabs/tabs";
import { Switch, SwitchThumb } from "@/components/ui/switch/switch";
import { Separator } from "@/components/ui/separator/separator";

// ── Profile Tab ───────────────────────────────────────────────────────────

function ProfileTab() {
  const [name, setName] = useState("Alex Morgan");
  const [email, setEmail] = useState("alex@acmecorp.com");

  return (
    <div className="space-y-6">
      <Card>
        <CardHeader>
          <CardTitle>Personal Information</CardTitle>
          <CardDescription>
            Update your personal details and preferences.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <Field name="name">
            <FieldLabel>Full Name</FieldLabel>
            <Input
              value={name}
              onChange={(e: React.ChangeEvent<HTMLInputElement>) =>
                setName(e.target.value)
              }
              placeholder="Your full name"
            />
            <FieldDescription>
              This is how your name will appear across the platform.
            </FieldDescription>
          </Field>

          <Field name="email">
            <FieldLabel>Email Address</FieldLabel>
            <Input
              type="email"
              value={email}
              onChange={(e: React.ChangeEvent<HTMLInputElement>) =>
                setEmail(e.target.value)
              }
              placeholder="you@company.com"
            />
            <FieldDescription>
              Used for notifications and account recovery.
            </FieldDescription>
          </Field>

          <div className="flex justify-end pt-2">
            <Button variant="primary" size="md">
              <Save className="mr-2 h-4 w-4" />
              Save Changes
            </Button>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}

// ── Tenant Tab ────────────────────────────────────────────────────────────

function TenantTab() {
  const [tenantName, setTenantName] = useState("Acme Corp");
  const [tenantSlug, setTenantSlug] = useState("acme-corp");
  const [offlineMode, setOfflineMode] = useState(true);
  const [multiTenant, setMultiTenant] = useState(true);

  return (
    <div className="space-y-6">
      <Card>
        <CardHeader>
          <CardTitle>Tenant Configuration</CardTitle>
          <CardDescription>
            Manage your organization&apos;s settings and feature flags.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <Field name="tenantName">
            <FieldLabel>Tenant Name</FieldLabel>
            <Input
              value={tenantName}
              onChange={(e: React.ChangeEvent<HTMLInputElement>) =>
                setTenantName(e.target.value)
              }
              placeholder="Organization name"
            />
          </Field>

          <Field name="tenantSlug">
            <FieldLabel>Tenant Slug</FieldLabel>
            <Input
              value={tenantSlug}
              onChange={(e: React.ChangeEvent<HTMLInputElement>) =>
                setTenantSlug(e.target.value)
              }
              placeholder="org-slug"
            />
            <FieldDescription>
              Used in URLs and API endpoints. Must be unique.
            </FieldDescription>
          </Field>

          <Separator />

          <div className="space-y-4">
            <h3 className="text-sm font-medium">Feature Flags</h3>

            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium">Offline Mode</p>
                <p className="text-sm text-muted-foreground">
                  Allow the app to work without connectivity.
                </p>
              </div>
              <Switch
                checked={offlineMode}
                onCheckedChange={setOfflineMode}
              >
                <SwitchThumb />
              </Switch>
            </div>

            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium">Multi-Tenant Access</p>
                <p className="text-sm text-muted-foreground">
                  Allow users to switch between organizations.
                </p>
              </div>
              <Switch
                checked={multiTenant}
                onCheckedChange={setMultiTenant}
              >
                <SwitchThumb />
              </Switch>
            </div>
          </div>

          <div className="flex justify-end pt-2">
            <Button variant="primary" size="md">
              <Save className="mr-2 h-4 w-4" />
              Save Changes
            </Button>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}

// ── Security Tab ──────────────────────────────────────────────────────────

function SecurityTab() {
  const [currentPassword, setCurrentPassword] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");

  const sessions = [
    {
      device: "Chrome on macOS",
      location: "San Francisco, US",
      lastActive: "Active now",
      current: true,
    },
    {
      device: "Safari on iPhone",
      location: "San Francisco, US",
      lastActive: "2 hours ago",
      current: false,
    },
    {
      device: "Firefox on Windows",
      location: "New York, US",
      lastActive: "3 days ago",
      current: false,
    },
  ];

  return (
    <div className="space-y-6">
      {/* Change Password */}
      <Card>
        <CardHeader>
          <CardTitle>Change Password</CardTitle>
          <CardDescription>
            Update your password to keep your account secure.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <Field name="currentPassword">
            <FieldLabel>Current Password</FieldLabel>
            <Input
              type="password"
              value={currentPassword}
              onChange={(e: React.ChangeEvent<HTMLInputElement>) =>
                setCurrentPassword(e.target.value)
              }
              placeholder="••••••••"
            />
          </Field>

          <Field name="newPassword">
            <FieldLabel>New Password</FieldLabel>
            <Input
              type="password"
              value={newPassword}
              onChange={(e: React.ChangeEvent<HTMLInputElement>) =>
                setNewPassword(e.target.value)
              }
              placeholder="••••••••"
            />
            <FieldDescription>
              Must be at least 12 characters with mixed case and numbers.
            </FieldDescription>
          </Field>

          <Field name="confirmPassword">
            <FieldLabel>Confirm New Password</FieldLabel>
            <Input
              type="password"
              value={confirmPassword}
              onChange={(e: React.ChangeEvent<HTMLInputElement>) =>
                setConfirmPassword(e.target.value)
              }
              placeholder="••••••••"
            />
          </Field>

          <div className="flex justify-end pt-2">
            <Button variant="primary" size="md">
              <Save className="mr-2 h-4 w-4" />
              Update Password
            </Button>
          </div>
        </CardContent>
      </Card>

      {/* Active Sessions */}
      <Card>
        <CardHeader>
          <CardTitle>Active Sessions</CardTitle>
          <CardDescription>
            Manage devices where you are currently signed in.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <div className="space-y-4">
            {sessions.map((session) => (
              <div
                key={session.device}
                className="flex items-center justify-between rounded-lg border p-4"
              >
                <div>
                  <p className="text-sm font-medium">{session.device}</p>
                  <p className="text-sm text-muted-foreground">
                    {session.location} · {session.lastActive}
                  </p>
                </div>
                {session.current ? (
                  <span className="rounded-full bg-success/10 px-3 py-1 text-xs font-medium text-success">
                    Current
                  </span>
                ) : (
                  <Button variant="ghost" size="sm">
                    Revoke
                  </Button>
                )}
              </div>
            ))}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}

// ── Settings Page ─────────────────────────────────────────────────────────

export default function SettingsPage() {
  return (
    <div className="mx-auto max-w-4xl space-y-8 p-6">
      <PageHeader
        title="Settings"
        description="Manage your account, tenant, and security preferences."
      />

      <Tabs defaultValue="profile">
        <TabsList>
          <TabsTrigger value="profile">
            <User className="mr-2 h-4 w-4" />
            Profile
          </TabsTrigger>
          <TabsTrigger value="tenant">
            <Building2 className="mr-2 h-4 w-4" />
            Tenant
          </TabsTrigger>
          <TabsTrigger value="security">
            <Shield className="mr-2 h-4 w-4" />
            Security
          </TabsTrigger>
        </TabsList>

        <TabsContent value="profile" className="mt-6">
          <ProfileTab />
        </TabsContent>

        <TabsContent value="tenant" className="mt-6">
          <TenantTab />
        </TabsContent>

        <TabsContent value="security" className="mt-6">
          <SecurityTab />
        </TabsContent>
      </Tabs>
    </div>
  );
}
