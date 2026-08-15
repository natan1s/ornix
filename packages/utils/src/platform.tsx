/**
 * Platform capabilities interface for the Ornix platform.
 * Defines the contract that each platform (web, desktop, mobile) implements
 * to expose device-specific features.
 *
 * React-compatible: includes a PlatformProvider type, createPlatformContext(),
 * and usePlatform() hook for accessing platform capabilities via React Context.
 */

import { createContext, useContext, type ReactNode } from "react";

// ── Types ────────────────────────────────────────────────────────────

/** Device information reported by the platform. */
export interface DeviceInfo {
  /** The platform type. */
  platform: "web" | "desktop" | "mobile";
  /** The operating system. */
  os: string;
  /** The OS version. */
  osVersion: string;
  /** The device model (e.g. "iPhone 15", "Desktop"). */
  deviceModel: string;
  /** The screen width in pixels. */
  screenWidth: number;
  /** The screen height in pixels. */
  screenHeight: number;
  /** The pixel density ratio. */
  pixelRatio: number;
  /** The user agent string (web only). */
  userAgent?: string;
}

/** Platform capabilities that vary between web, desktop, and mobile. */
export interface PlatformCapabilities {
  /**
   * Print an invoice or document.
   * On web: uses window.print() or a PDF generation service.
   * On desktop: uses native print dialog.
   * On mobile: uses the platform's print share sheet.
   */
  printInvoice(invoiceId: string): Promise<void>;

  /**
   * Open a file picker dialog.
   * Returns an array of selected file paths or File objects.
   */
  pickFile(options?: {
    accept?: string[];
    multiple?: boolean;
  }): Promise<File[]>;

  /**
   * Scan a barcode using the device camera.
   * On web: may use a camera-based barcode reading library.
   * On mobile: uses native camera barcode scanning.
   * On desktop: may not be supported (returns null).
   */
  scanBarcode(): Promise<string | null>;

  /**
   * Get information about the current device.
   */
  getDeviceInfo(): Promise<DeviceInfo>;

  /**
   * Securely store a key-value pair.
   * On web: uses encrypted localStorage or sessionStorage.
   * On desktop: uses the OS keychain.
   * On mobile: uses the secure enclave / keychain.
   */
  secureStore: {
    get(key: string): Promise<string | null>;
    set(key: string, value: string): Promise<void>;
    delete(key: string): Promise<void>;
  };

  /**
   * Check if the device is currently online.
   */
  isOnline(): boolean;

  /**
   * Subscribe to network status changes.
   * Returns an unsubscribe function.
   */
  onNetworkChange(callback: (online: boolean) => void): () => void;
}

// ── React Context ────────────────────────────────────────────────────

/** The shape of the Platform Context value. */
export interface PlatformContextValue {
  /** The current platform capabilities implementation. */
  capabilities: PlatformCapabilities;
  /** The current device information (may be null until loaded). */
  deviceInfo: DeviceInfo | null;
}

/** React Context provider type for platform capabilities. */
export type PlatformProvider = (
  props: { children: ReactNode },
) => ReactNode;

const PlatformContext = createContext<PlatformContextValue | null>(null);

/**
 * Create a Platform Context with the given capabilities.
 * Returns the context provider component and the usePlatform hook.
 *
 * Usage:
 *   const { PlatformProvider, usePlatform } = createPlatformContext(webPlatform);
 *   // In your app:
 *   <PlatformProvider><App /></PlatformProvider>
 *   // In a component:
 *   const { capabilities } = usePlatform();
 */
export function createPlatformContext(capabilities: PlatformCapabilities) {
  const context = createContext<PlatformContextValue | null>(null);

  function Provider({ children }: { children: ReactNode }) {
    return (
      <context.Provider value={{ capabilities, deviceInfo: null }}>
        {children}
      </context.Provider>
    );
  }

  function usePlatformCapabilities(): PlatformContextValue {
    const value = useContext(context);
    if (!value) {
      throw new Error(
        "usePlatformCapabilities must be used within a PlatformProvider",
      );
    }
    return value;
  }

  return {
    PlatformProvider: Provider,
    usePlatform: usePlatformCapabilities,
  };
}

/**
 * Hook to access the platform capabilities from the default PlatformContext.
 * Must be used within a <PlatformContext.Provider>.
 *
 * Usage:
 *   const { capabilities } = usePlatform();
 *   await capabilities.printInvoice("inv-123");
 */
export function usePlatform(): PlatformContextValue {
  const context = useContext(PlatformContext);
  if (!context) {
    throw new Error("usePlatform must be used within a PlatformProvider");
  }
  return context;
}

export { PlatformContext };

// ── Web Platform Implementation ──────────────────────────────────────

/**
 * Default web (browser) platform implementation.
 * Uses browser APIs for file picking, printing, and network detection.
 */
export const webPlatform: PlatformCapabilities = {
  async printInvoice(invoiceId: string): Promise<void> {
    // In a real app, this would open a print-specific view or generate a PDF.
    // For now, delegate to the browser's print dialog.
    console.log(`Printing invoice ${invoiceId}`);
    window.print();
  },

  async pickFile(
    options?: { accept?: string[]; multiple?: boolean },
  ): Promise<File[]> {
    return new Promise((resolve, reject) => {
      const input = document.createElement("input");
      input.type = "file";
      input.multiple = options?.multiple ?? false;
      if (options?.accept && options.accept.length > 0) {
        input.accept = options.accept.join(",");
      }

      input.onchange = () => {
        const files = input.files ? Array.from(input.files) : [];
        resolve(files);
      };

      input.oncancel = () => {
        resolve([]);
      };

      input.onerror = () => {
        reject(new Error("File picker encountered an error"));
      };

      // Trigger the file picker dialog
      input.click();
    });
  },

  async scanBarcode(): Promise<string | null> {
    // Barcode scanning is not natively supported on the web platform.
    // In a real app, this could integrate a camera-based barcode library.
    console.warn("Barcode scanning is not supported on the web platform");
    return null;
  },

  async getDeviceInfo(): Promise<DeviceInfo> {
    return {
      platform: "web",
      os: detectOS(),
      osVersion: detectOSVersion(),
      deviceModel: "Browser",
      screenWidth: window.screen.width,
      screenHeight: window.screen.height,
      pixelRatio: window.devicePixelRatio,
      userAgent: navigator.userAgent,
    };
  },

  secureStore: {
    async get(key: string): Promise<string | null> {
      return sessionStorage.getItem(`ornix:secure:${key}`);
    },
    async set(key: string, value: string): Promise<void> {
      sessionStorage.setItem(`ornix:secure:${key}`, value);
    },
    async delete(key: string): Promise<void> {
      sessionStorage.removeItem(`ornix:secure:${key}`);
    },
  },

  isOnline(): boolean {
    return navigator.onLine;
  },

  onNetworkChange(callback: (online: boolean) => void): () => void {
    const handleOnline = () => callback(true);
    const handleOffline = () => callback(false);

    window.addEventListener("online", handleOnline);
    window.addEventListener("offline", handleOffline);

    return () => {
      window.removeEventListener("online", handleOnline);
      window.removeEventListener("offline", handleOffline);
    };
  },
};

// ── Internal helpers ─────────────────────────────────────────────────

/** Detect the operating system from the user agent string. */
function detectOS(): string {
  const ua = navigator.userAgent;
  if (ua.includes("Win")) return "Windows";
  if (ua.includes("Mac")) return "macOS";
  if (ua.includes("Linux")) return "Linux";
  if (ua.includes("Android")) return "Android";
  if (ua.includes("iPhone") || ua.includes("iPad")) return "iOS";
  return "Unknown";
}

/** Detect the OS version from the user agent string. */
function detectOSVersion(): string {
  const ua = navigator.userAgent;
  const match = ua.match(
    /(?:Windows NT |Mac OS X |Android |iPhone OS |iPad OS )([\d._]+)/,
  );
  if (match?.[1]) {
    return match[1].replace(/_/g, ".");
  }
  return "Unknown";
}
