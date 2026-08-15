/**
 * Invoice-related schemas.
 */

/** Invoice lifecycle status. */
export type InvoiceStatus = 'draft' | 'sent' | 'viewed' | 'paid' | 'partial' | 'overdue' | 'cancelled';

/** Full invoice entity. */
export interface InvoiceSchema {
  id: string;
  tenantId: string;
  number: string;
  status: InvoiceStatus;
  customerId: string;
  customerName: string;
  issueDate: string;
  dueDate: string;
  subtotal: number;
  taxAmount: number;
  total: number;
  currency: string;
  notes: string | null;
  lines: InvoiceLineSchema[];
  createdAt: string;
  updatedAt: string;
}

/** A single line item within an invoice. */
export interface InvoiceLineSchema {
  id: string;
  invoiceId: string;
  productId: string | null;
  description: string;
  quantity: number;
  unitPrice: number;
  taxRate: number;
  total: number;
  sortOrder: number;
}

/** Request body for creating an invoice. */
export interface CreateInvoiceSchema {
  customerId: string;
  issueDate: string;
  dueDate: string;
  notes?: string;
  lines: Omit<InvoiceLineSchema, 'id' | 'invoiceId' | 'total'>[];
}

/** Request body for updating an invoice. */
export interface UpdateInvoiceSchema {
  status?: InvoiceStatus;
  issueDate?: string;
  dueDate?: string;
  notes?: string;
  lines?: Omit<InvoiceLineSchema, 'id' | 'invoiceId' | 'total'>[];
}
