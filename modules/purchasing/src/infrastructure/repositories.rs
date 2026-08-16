use sqlx::PgPool;
use sqlx::Row;
use uuid::Uuid;

use crate::application::PurchasingError;
use crate::application::PurchasingResult;
use crate::domain::*;

fn db_err(e: sqlx::Error) -> PurchasingError {
    PurchasingError::Database(e.to_string())
}

fn row_to_supplier(row: &sqlx::postgres::PgRow) -> Result<Supplier, PurchasingError> {
    Ok(Supplier {
        id: row.try_get("id").map_err(|e| PurchasingError::Database(e.to_string()))?,
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| PurchasingError::Database(e.to_string()))?,
        code: row.try_get("code").map_err(|e| PurchasingError::Database(e.to_string()))?,
        email: row.try_get("email").map_err(|e| PurchasingError::Database(e.to_string()))?,
        phone: row.try_get("phone").map_err(|e| PurchasingError::Database(e.to_string()))?,
        address: row.try_get("address").map_err(|e| PurchasingError::Database(e.to_string()))?,
        payment_terms: row
            .try_get("payment_terms")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        is_active: row
            .try_get("is_active")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        lead_time_days: row
            .try_get("lead_time_days")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
    })
}

fn row_to_purchase_order(row: &sqlx::postgres::PgRow) -> Result<PurchaseOrder, PurchasingError> {
    let status_str: String =
        row.try_get("status").map_err(|e| PurchasingError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(PurchaseOrderStatus::Draft);
    Ok(PurchaseOrder {
        id: row.try_get("id").map_err(|e| PurchasingError::Database(e.to_string()))?,
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        supplier_id: row
            .try_get("supplier_id")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        order_date: row
            .try_get("order_date")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        expected_delivery_date: row
            .try_get("expected_delivery_date")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        status,
        total_amount: row
            .try_get("total_amount")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        currency: row.try_get("currency").map_err(|e| PurchasingError::Database(e.to_string()))?,
        lines: Vec::new(),
    })
}

fn row_to_goods_receipt(row: &sqlx::postgres::PgRow) -> Result<GoodsReceipt, PurchasingError> {
    let status_str: String =
        row.try_get("status").map_err(|e| PurchasingError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(GoodsReceiptStatus::Pending);
    Ok(GoodsReceipt {
        id: row.try_get("id").map_err(|e| PurchasingError::Database(e.to_string()))?,
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        purchase_order_id: row
            .try_get("purchase_order_id")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        received_date: row
            .try_get("received_date")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        status,
        lines: Vec::new(),
    })
}

fn row_to_purchase_invoice(
    row: &sqlx::postgres::PgRow,
) -> Result<PurchaseInvoice, PurchasingError> {
    let status_str: String =
        row.try_get("status").map_err(|e| PurchasingError::Database(e.to_string()))?;
    let status = serde_json::from_str(&format!("\"{}\"", status_str))
        .unwrap_or(PurchaseInvoiceStatus::Draft);
    Ok(PurchaseInvoice {
        id: row.try_get("id").map_err(|e| PurchasingError::Database(e.to_string()))?,
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        supplier_id: row
            .try_get("supplier_id")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        purchase_order_id: row
            .try_get("purchase_order_id")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        invoice_date: row
            .try_get("invoice_date")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        due_date: row.try_get("due_date").map_err(|e| PurchasingError::Database(e.to_string()))?,
        status,
        subtotal: row.try_get("subtotal").map_err(|e| PurchasingError::Database(e.to_string()))?,
        tax_amount: row
            .try_get("tax_amount")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
        total_amount: row
            .try_get("total_amount")
            .map_err(|e| PurchasingError::Database(e.to_string()))?,
    })
}

#[derive(Clone)]
pub struct SupplierRepository {
    pool: PgPool,
}

impl SupplierRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, supplier: &Supplier) -> PurchasingResult<()> {
        sqlx::query(r#"INSERT INTO purchasing_suppliers (id, tenant_id, name, code, email, phone, address, payment_terms, is_active, lead_time_days) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
        ).bind(supplier.id).bind(supplier.tenant_id).bind(&supplier.name).bind(&supplier.code)
        .bind(&supplier.email).bind(&supplier.phone).bind(&supplier.address)
        .bind(supplier.payment_terms).bind(supplier.is_active).bind(supplier.lead_time_days)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(
        &self,
        id: Uuid,
        tenant_id: Uuid,
    ) -> PurchasingResult<Option<Supplier>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, name, code, email, phone, address, payment_terms, is_active, lead_time_days FROM purchasing_suppliers WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_supplier(&r)).transpose()
    }

    pub async fn update(&self, supplier: &Supplier) -> PurchasingResult<()> {
        sqlx::query(r#"UPDATE purchasing_suppliers SET name = $3, email = $4, phone = $5, address = $6, payment_terms = $7, is_active = $8, lead_time_days = $9 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(supplier.id).bind(supplier.tenant_id).bind(&supplier.name).bind(&supplier.email)
        .bind(&supplier.phone).bind(&supplier.address).bind(supplier.payment_terms).bind(supplier.is_active).bind(supplier.lead_time_days)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn delete(&self, id: Uuid, tenant_id: Uuid) -> PurchasingResult<()> {
        sqlx::query("DELETE FROM purchasing_suppliers WHERE id = $1 AND tenant_id = $2")
            .bind(id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct PurchaseOrderRepository {
    pool: PgPool,
}

impl PurchaseOrderRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, order: &PurchaseOrder) -> PurchasingResult<()> {
        sqlx::query(r#"INSERT INTO purchasing_orders (id, tenant_id, supplier_id, order_date, expected_delivery_date, status, total_amount, currency) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
        ).bind(order.id).bind(order.tenant_id).bind(order.supplier_id)
        .bind(order.order_date).bind(order.expected_delivery_date).bind(serde_json::to_string(&order.status).unwrap().trim_matches('"'))
        .bind(order.total_amount).bind(&order.currency)
        .execute(&self.pool).await.map_err(db_err)?;
        for line in &order.lines {
            sqlx::query(r#"INSERT INTO purchasing_order_lines (id, order_id, product_id, description, quantity, unit_price, discount, line_total, quantity_received) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
            ).bind(line.id).bind(line.order_id).bind(line.product_id).bind(&line.description)
            .bind(line.quantity).bind(line.unit_price).bind(line.discount).bind(line.line_total).bind(line.quantity_received)
            .execute(&self.pool).await.map_err(db_err)?;
        }
        Ok(())
    }

    pub async fn find_by_id(
        &self,
        id: Uuid,
        tenant_id: Uuid,
    ) -> PurchasingResult<Option<PurchaseOrder>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, supplier_id, order_date, expected_delivery_date, status, total_amount, currency FROM purchasing_orders WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_purchase_order(&r)).transpose()
    }

    pub async fn update(&self, order: &PurchaseOrder) -> PurchasingResult<()> {
        sqlx::query(r#"UPDATE purchasing_orders SET status = $3, total_amount = $4 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(order.id).bind(order.tenant_id).bind(serde_json::to_string(&order.status).unwrap().trim_matches('"')).bind(order.total_amount)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct GoodsReceiptRepository {
    pool: PgPool,
}

impl GoodsReceiptRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, receipt: &GoodsReceipt) -> PurchasingResult<()> {
        sqlx::query(r#"INSERT INTO purchasing_goods_receipts (id, tenant_id, purchase_order_id, received_date, status) VALUES ($1, $2, $3, $4, $5)"#,
        ).bind(receipt.id).bind(receipt.tenant_id).bind(receipt.purchase_order_id)
        .bind(receipt.received_date).bind(serde_json::to_string(&receipt.status).unwrap().trim_matches('"'))
        .execute(&self.pool).await.map_err(db_err)?;
        for line in &receipt.lines {
            sqlx::query(r#"INSERT INTO purchasing_goods_receipt_lines (id, receipt_id, purchase_order_line_id, product_id, description, quantity_ordered, quantity_received) VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
            ).bind(line.id).bind(line.receipt_id).bind(line.purchase_order_line_id)
            .bind(line.product_id).bind(&line.description).bind(line.quantity_ordered).bind(line.quantity_received)
            .execute(&self.pool).await.map_err(db_err)?;
        }
        Ok(())
    }

    pub async fn find_by_id(
        &self,
        id: Uuid,
        tenant_id: Uuid,
    ) -> PurchasingResult<Option<GoodsReceipt>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, purchase_order_id, received_date, status FROM purchasing_goods_receipts WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_goods_receipt(&r)).transpose()
    }
}

#[derive(Clone)]
pub struct PurchaseInvoiceRepository {
    pool: PgPool,
}

impl PurchaseInvoiceRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, invoice: &PurchaseInvoice) -> PurchasingResult<()> {
        sqlx::query(r#"INSERT INTO purchasing_invoices (id, tenant_id, supplier_id, purchase_order_id, invoice_date, due_date, status, subtotal, tax_amount, total_amount) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
        ).bind(invoice.id).bind(invoice.tenant_id).bind(invoice.supplier_id).bind(invoice.purchase_order_id)
        .bind(invoice.invoice_date).bind(invoice.due_date).bind(serde_json::to_string(&invoice.status).unwrap().trim_matches('"'))
        .bind(invoice.subtotal).bind(invoice.tax_amount).bind(invoice.total_amount)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(
        &self,
        id: Uuid,
        tenant_id: Uuid,
    ) -> PurchasingResult<Option<PurchaseInvoice>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, supplier_id, purchase_order_id, invoice_date, due_date, status, subtotal, tax_amount, total_amount FROM purchasing_invoices WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_purchase_invoice(&r)).transpose()
    }

    pub async fn update(&self, invoice: &PurchaseInvoice) -> PurchasingResult<()> {
        sqlx::query(
            r#"UPDATE purchasing_invoices SET status = $3 WHERE id = $1 AND tenant_id = $2"#,
        )
        .bind(invoice.id)
        .bind(invoice.tenant_id)
        .bind(serde_json::to_string(&invoice.status).unwrap().trim_matches('"'))
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }
}
