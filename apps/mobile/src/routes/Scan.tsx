import { useState } from "react";
import { ScanLine, Camera } from "lucide-react";
import { scanBarcode } from "../lib/platform";

// ---------------------------------------------------------------------------
// Scan — Barcode scanner page
// ---------------------------------------------------------------------------

export default function Scan() {
  const [scanning, setScanning] = useState(false);
  const [lastResult, setLastResult] = useState<string | null>(null);

  async function handleScan() {
    setScanning(true);
    try {
      const result = await scanBarcode();
      setLastResult(result);
    } catch (err) {
      console.error("Scan failed:", err);
    } finally {
      setScanning(false);
    }
  }

  return (
    <div className="flex flex-col">
      {/* Header */}
      <div className="border-b px-4 py-3">
        <h1 className="text-lg font-bold">Scan</h1>
        <p className="text-xs text-muted-foreground">Scan product barcodes with your camera</p>
      </div>

      <div className="flex flex-1 flex-col items-center justify-center p-6">
        {/* Scanner area */}
        <div className="flex h-64 w-full max-w-xs items-center justify-center rounded-2xl border-2 border-dashed border-muted-foreground/30 bg-muted/50">
          {scanning ? (
            <div className="flex flex-col items-center gap-3">
              <Camera className="h-12 w-12 text-muted-foreground animate-pulse" />
              <p className="text-sm text-muted-foreground">Scanning...</p>
            </div>
          ) : (
            <div className="flex flex-col items-center gap-3">
              <ScanLine className="h-12 w-12 text-muted-foreground/50" />
              <p className="text-sm text-muted-foreground">Tap below to scan</p>
            </div>
          )}
        </div>

        {/* Scan button */}
        <button
          type="button"
          onClick={handleScan}
          disabled={scanning}
          className="mt-6 inline-flex items-center gap-2 rounded-full bg-ornix-brand px-6 py-3 text-sm font-semibold text-ornix-brand-foreground shadow-lg disabled:opacity-50 transition-all active:scale-95"
        >
          <ScanLine className="h-5 w-5" />
          {scanning ? "Scanning..." : "Start Scan"}
        </button>

        {/* Last result */}
        {lastResult && (
          <div className="mt-6 w-full max-w-xs rounded-lg border bg-card p-4">
            <p className="text-xs font-medium text-muted-foreground uppercase tracking-wider">Last Scan Result</p>
            <p className="mt-1 text-lg font-mono font-bold">{lastResult}</p>
          </div>
        )}

        {/* History placeholder */}
        <div className="mt-8 w-full max-w-xs">
          <h3 className="text-sm font-semibold mb-3">Recent Scans</h3>
          <div className="space-y-2">
            {["SKU-00123", "SKU-00456", "SKU-00891"].map((sku) => (
              <div key={sku} className="flex items-center justify-between rounded-md border px-3 py-2">
                <span className="text-sm font-mono">{sku}</span>
                <span className="text-xs text-muted-foreground">Today</span>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
