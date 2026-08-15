/**
 * Product and stock-related schemas.
 */

/** Full product entity. */
export interface ProductSchema {
  id: string;
  tenantId: string;
  sku: string;
  name: string;
  description: string | null;
  category: string | null;
  unitPrice: number;
  costPrice: number | null;
  currency: string;
  isActive: boolean;
  stock: StockSchema | null;
  createdAt: string;
  updatedAt: string;
}

/** Current stock level for a product. */
export interface StockSchema {
  productId: string;
  quantity: number;
  reservedQuantity: number;
  availableQuantity: number;
  reorderPoint: number;
  warehouseLocation: string | null;
  lastCountedAt: string | null;
}

/** Request body for creating a product. */
export interface CreateProductSchema {
  sku: string;
  name: string;
  description?: string;
  category?: string;
  unitPrice: number;
  costPrice?: number;
  currency?: string;
  initialStock?: number;
  reorderPoint?: number;
}

/** Request body for updating a product. */
export interface UpdateProductSchema {
  name?: string;
  description?: string;
  category?: string;
  unitPrice?: number;
  costPrice?: number;
  isActive?: boolean;
}

/** A stock movement record (in/out adjustment). */
export interface StockMovementSchema {
  id: string;
  productId: string;
  type: StockMovementType;
  quantity: number;
  previousQuantity: number;
  newQuantity: number;
  reason: string;
  reference: string | null;
  performedBy: string;
  performedAt: string;
}

/** Types of stock movements. */
export type StockMovementType = 'in' | 'out' | 'adjustment' | 'return' | 'transfer';
