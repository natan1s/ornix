import { PageHeader } from "@ornix/ui";
import { Package, Search, Plus, Filter } from "lucide-react";

export default function Inventory() {
  return (
    <div className="space-y-6">
      <PageHeader title="Inventory" description="Manage your products and stock levels">
        <button
          type="button"
          className="inline-flex items-center gap-1.5 rounded-md bg-primary px-3 py-1.5 text-sm font-medium text-primary-foreground hover:bg-primary/90 transition-colors"
        >
          <Plus className="h-3.5 w-3.5" />
          Add Product
        </button>
      </PageHeader>

      {/* Search & Filter Bar */}
      <div className="flex items-center gap-3">
        <div className="relative flex-1">
          <Search className="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
          <input
            type="text"
            placeholder="Search products by name, SKU, or category..."
            className="w-full rounded-md border bg-background py-2 pl-9 pr-3 text-sm outline-none focus:ring-2 focus:ring-ring"
          />
        </div>
        <button
          type="button"
          className="inline-flex items-center gap-1.5 rounded-md border px-3 py-2 text-sm font-medium hover:bg-accent hover:text-accent-foreground transition-colors"
        >
          <Filter className="h-3.5 w-3.5" />
          Filters
        </button>
      </div>

      {/* Placeholder Grid */}
      <div className="rounded-lg border bg-card">
        <div className="border-b px-6 py-3">
          <div className="grid grid-cols-5 gap-4 text-xs font-medium text-muted-foreground uppercase tracking-wider">
            <span>Product</span>
            <span>SKU</span>
            <span>Category</span>
            <span>Stock</span>
            <span>Price</span>
          </div>
        </div>
        <div className="divide-y">
          {sampleProducts.map((product) => (
            <div key={product.id} className="grid grid-cols-5 gap-4 px-6 py-4 text-sm hover:bg-muted/50 transition-colors">
              <span className="font-medium">{product.name}</span>
              <span className="text-muted-foreground">{product.sku}</span>
              <span className="text-muted-foreground">{product.category}</span>
              <span className={product.stock < 10 ? "text-destructive font-medium" : ""}>{product.stock}</span>
              <span>{product.price}</span>
            </div>
          ))}
        </div>
      </div>

      {/* Empty state hint */}
      <div className="flex flex-col items-center justify-center py-8 text-center">
        <Package className="h-10 w-10 text-muted-foreground/40" />
        <p className="mt-2 text-sm text-muted-foreground">
          Inventory management features will be available in the next update.
        </p>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Sample data
// ---------------------------------------------------------------------------

const sampleProducts = [
  { id: "1", name: "Widget Pro", sku: "SKU-00123", category: "Widgets", stock: 3, price: "$29.99" },
  { id: "2", name: "Gadget X", sku: "SKU-00456", category: "Gadgets", stock: 250, price: "$49.99" },
  { id: "3", name: "Component A", sku: "SKU-00891", category: "Components", stock: 120, price: "$9.99" },
  { id: "4", name: "Device Ultra", sku: "SKU-00999", category: "Devices", stock: 45, price: "$199.99" },
  { id: "5", name: "Accessory Kit", sku: "SKU-01024", category: "Accessories", stock: 8, price: "$14.99" },
];
