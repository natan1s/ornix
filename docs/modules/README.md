# ERP Modules

## Overview

Ornix includes six integrated ERP modules that cover the full business lifecycle. Each module is implemented as a separate Cargo crate under `modules/` and exposes its domain types, business logic, and database queries through a well-defined public API.

All modules share a common foundation:

- **Tenant-scoped** — All data is isolated by tenant via RLS
- **Audit-tracked** — All mutations are recorded in `audit_events`
- **Event-driven** — Domain events are published to the outbox and relayed via NATS
- **Permission-guarded** — All operations are checked against the RBAC engine

## Module List

### 1. Accounting (`modules/accounting`)

Financial management and reporting.

**Domain Entities:**

| Entity | Description |
|---|---|
| `Account` | Chart of accounts (asset, liability, equity, revenue, expense) |
| `JournalEntry` | Double-entry bookkeeping records |
| `JournalLine` | Individual debit/credit lines within a journal entry |
| `FiscalPeriod` | Accounting periods (open, closed, locked) |
| `TaxRate` | Tax rate definitions and rules |
| `Budget` | Budget allocations per account and period |
| `Reconciliation` | Bank reconciliation records |

**Key Features:**
- Multi-currency support with configurable exchange rates
- Period closing with audit lock
- Budget vs. actual reporting
- Tax calculation engine
- General ledger, accounts payable, accounts receivable

### 2. Inventory (`modules/inventory`)

Warehouse management and stock tracking.

**Domain Entities:**

| Entity | Description |
|---|---|
| `Product` | Products and services (SKU, name, category, unit) |
| `Warehouse` | Storage locations |
| `WarehouseZone` | Zones within a warehouse |
| `StockLevel` | Current quantity on hand per product/warehouse |
| `StockMovement` | Inbound, outbound, transfer, adjustment records |
| `StockLot` | Batch/lot tracking with expiration dates |
| `InventoryCount` | Cycle count and physical inventory sessions |

**Key Features:**
- Multi-warehouse with zone management
- FIFO, LIFO, and weighted average costing methods
- Lot and serial number tracking
- Stock movement audit trail
- Low stock alerts and reorder points
- Integration with Purchasing (receipts) and Sales (shipments)

### 3. Sales (`modules/sales`)

Order management and invoicing.

**Domain Entities:**

| Entity | Description |
|---|---|
| `Customer` | Customer records (linked to CRM contacts) |
| `SalesOrder` | Sales order header |
| `SalesOrderLine` | Line items on a sales order |
| `Invoice` | Sales invoice header |
| `InvoiceLine` | Line items on an invoice |
| `Quote` | Sales quotes/proposals |
| `Payment` | Customer payment records |
| `CreditNote` | Credit notes and refunds |

**Key Features:**
- Quote → Order → Invoice → Payment workflow
- Multi-currency invoicing
- Automatic stock reservation on order confirmation
- Payment terms and due date tracking
- Invoice PDF generation
- Integration with Accounting (revenue posting) and Inventory (stock deduction)

### 4. Purchasing (`modules/purchasing`)

Vendor management and procurement.

**Domain Entities:**

| Entity | Description |
|---|---|
| `Vendor` | Vendor/supplier records |
| `PurchaseOrder` | Purchase order header |
| `PurchaseOrderLine` | Line items on a purchase order |
| `GoodsReceipt` | Goods received record |
| `VendorInvoice` | Vendor invoice for AP |
| `VendorPayment` | Payment to vendor |

**Key Features:**
- Purchase requisition → PO → Receipt → Invoice → Payment workflow
- Multi-vendor price comparison
- Automatic stock addition on goods receipt
- Three-way matching (PO, receipt, invoice)
- Integration with Accounting (expense posting) and Inventory (stock addition)

### 5. CRM (`modules/crm`)

Contact management and sales pipeline.

**Domain Entities:**

| Entity | Description |
|---|---|
| `Contact` | People and organizations |
| `Lead` | Sales leads with qualification status |
| `Opportunity` | Sales opportunities with stage tracking |
| `Activity` | Calls, emails, meetings, tasks |
| `Pipeline` | Sales pipeline stage definitions |
| `Tag` | Categorization tags |

**Key Features:**
- Lead → Opportunity → Customer conversion
- Pipeline stage management with win probability
- Activity logging and reminders
- Contact segmentation and tagging
- Integration with Sales (customer creation) and HR (employee contacts)

### 6. HR (`modules/hr`)

Human resources and payroll.

**Domain Entities:**

| Entity | Description |
|---|---|
| `Employee` | Employee records (linked to users) |
| `Department` | Organizational departments |
| `Position` | Job positions and grades |
| `LeaveRequest` | Leave/vacation requests |
| `LeaveBalance` | Leave entitlements and balances |
| `PayrollRun` | Payroll processing batch |
| `Payslip` | Individual payslip |
| `Attendance` | Time and attendance records |

**Key Features:**
- Employee lifecycle (onboarding → active → offboarding)
- Leave management with approval workflow
- Payroll calculation with tax and deduction rules
- Attendance tracking
- Integration with Accounting (salary expense posting) and CRM (employee contacts)

## Cross-Module Integration

```
                    ┌──────────────┐
                    │  Accounting  │
                    │  (GL, AP, AR)│
                    └──┬───┬───┬───┘
                       │   │   │
          ┌────────────┘   │   └────────────┐
          │                │                │
   ┌──────┴──────┐  ┌──────┴──────┐  ┌──────┴──────┐
   │  Purchasing │  │     HR      │  │    Sales    │
   │  (AP post)  │  │ (Payroll)   │  │  (AR post)  │
   └──────┬──────┘  └─────────────┘  └──────┬──────┘
          │                                  │
   ┌──────┴──────┐                    ┌──────┴──────┐
   │  Inventory  │←──────────────────→│    CRM      │
   │ (Receipts)  │                    │ (Customers) │
   └─────────────┘                    └─────────────┘
```

All cross-module communication flows through domain events on NATS:

- `Sales.invoice.created` → Accounting creates revenue journal entry
- `Purchasing.goods-receipt.confirmed` → Inventory adds stock
- `Sales.order.confirmed` → Inventory reserves stock
- `HR.payrun.completed` → Accounting creates salary expense entries
- `CRM.opportunity.won` → Sales creates customer and order
