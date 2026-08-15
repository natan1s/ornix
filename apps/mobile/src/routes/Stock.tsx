import { useState } from "react";
import { Package, Search, Plus, ChevronRight, Filter } from "lucide-react";

// ---------------------------------------------------------------------------
// Stock — Mobile inventory / stock management
// ---------------------------------------------------------------------------

export default function Stock() {
  const [searchQuery, setSearchQuery] = useState("");

  const filteredProducts = sampleProducts.filter(
    (p) =>
      p.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
      p.sku.toLowerCase().includes(searchQuery.toLowerCase()),
  );

  return (
    <div className="flex flex-col">
      {/* Header */}
      <div className="border-b px-4 py-3">
        <div className="flex items-center justify-between">
          <h1 className="text-lg font-bold">Stock</h1>
          <button
            type="button"
            className="inline-flex items-center gap-1 rounded-md bg-primary px-2.5 py-1 text-xs font-medium text-primary-foreground"
          >
            <Plus className="h-3 w-3" />
            Add
          </button>
        </div>

        {/* Search */}
        <div className="relative mt-3">
          <Search className="absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground" />
          <input
            type="text"
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            placeholder="Search products..."
            className="w-full rounded-md border bg-background py-2 pl-8 pr-8 text-sm outline-none focus:ring-2 focus:ring-ring"
          />
          <button
            type="button"
            className="absolute right-2 top-1/2 -translate-y-1/2 rounded p-0.5 text-muted-foreground hover:text-foreground"
          >
            <Filter className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {/* Product list */}
      <div className="divide-y">
        {filteredProducts.map((product) => (
          <div key={product.id} className="flex items-center gap-3 px-4 py-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-lg bg-muted">
              <Package className="h-5 w-5 text-muted-foreground" />
            </div>
            <div className="flex-1 min-w-0">
              <p className="text-sm font-medium truncate">{product.name}</p>
              <p className="text-xs text-muted-foreground">{product.sku}</p>
            </div>
            <div className="text-right shrink-0">
              <p
                className={`text-sm font-semibold ${
                  product.stock < 10 ? "text-destructive" : ""
                }`}
              >
                {product.stock} units
              </p>
              <p className="text-xs text-muted-foreground">{product.price}</p>
            </div>
            <ChevronRight className="h-4 w-4 text-muted-foreground shrink-0" />
          </div>
        ))}
      </div>

      {filteredProducts.length === 0 && (
        <div className="flex flex-col items-center justify-center py-12 text-center">
          <Package className="h-10 w-10 text-muted-foreground/40" />
          <p className="mt-2 text-sm text-muted-foreground">No products found</p>
        </div>
      )}
    </div>
  );
}

// ---------------------------------------------------------------------------
// Sample data
// ---------------------------------------------------------------------------

const sampleProducts = [
  { id: "1", name: "Widget Pro", sku: "SKU-00123", stock: 3, price: "$29.99" },
  { id: "2", name: "Gadget X", sku: "SKU-00456", stock: 250, price: "$49.99" },
  { id: "3", name: "Component A", sku: "SKU-00891", stock: 120, price: "$9.99" },
  { id: "4", name: "Device Ultra", sku: "SKU-00999", stock: 45, price: "$199.99" },
  { id: "5", name: "Accessory Kit", sku: "SKU-01024", stock: 8, price: "$14.99" },
  { id: "6", name: "Premium Widget", sku: "SKU-01102", stock: 67, price: "$39.99" },
  { id: "7", name: "Starter Pack", sku: "SKU-01200", stock: 0, price: "$19.99" },
];
