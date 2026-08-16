use sqlx::PgPool;
use sqlx::Row;
use uuid::Uuid;

use crate::application::SalesError;
use crate::application::SalesResult;
use crate::domain::*;

fn db_err(e: sqlx::Error) -> SalesError {
    SalesError::Database(e.to_string())
}

fn row_to_customer(row: &sqlx::postgres::PgRow) -> Result<Customer, SalesError> {
    Ok(Customer {
        id: row.try_get("id").map_err(|e| SalesError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| SalesError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| SalesError::Database(e.to_string()))?,
        code: row.try_get("code").map_err(|e| SalesError::Database(e.to_string()))?,
        email: row.try_get("email").map_err(|e| SalesError::Database(e.to_string()))?,
        phone: row.try_get("phone").map_err(|e| SalesError::Database(e.to_string()))?,
        address: row.try_get("address").map_err(|e| SalesError::Database(e.to_string()))?,
        credit_limit: row
            .try_get("credit_limit")
            .map_err(|e| SalesError::Database(e.to_string()))?,
        payment_terms: row
            .try_get("payment_terms")
            .map_err(|e| SalesError::Database(e.to_string()))?,
        is_active: row.try_get("is_active").map_err(|e| SalesError::Database(e.to_string()))?,
    })
}

fn row_to_quotation(row: &sqlx::postgres::PgRow) -> Result<Quotation, SalesError> {
    let status_str: String =
        row.try_get("status").map_err(|e| SalesError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(QuotationStatus::Draft);
    Ok(Quotation {
        id: row.try_get("id").map_err(|e| SalesError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| SalesError::Database(e.to_string()))?,
        customer_id: row.try_get("customer_id").map_err(|e| SalesError::Database(e.to_string()))?,
        quotation_date: row
            .try_get("quotation_date")
            .map_err(|e| SalesError::Database(e.to_string()))?,
        valid_until: row.try_get("valid_until").map_err(|e| SalesError::Database(e.to_string()))?,
        status,
        total_amount: row
            .try_get("total_amount")
            .map_err(|e| SalesError::Database(e.to_string()))?,
        currency: row.try_get("currency").map_err(|e| SalesError::Database(e.to_string()))?,
        lines: Vec::new(),
    })
}

fn row_to_order(row: &sqlx::postgres::PgRow) -> Result<SalesOrder, SalesError> {
    let status_str: String =
        row.try_get("status").map_err(|e| SalesError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(SalesOrderStatus::Draft);
    Ok(SalesOrder {
        id: row.try_get("id").map_err(|e| SalesError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| SalesError::Database(e.to_string()))?,
        customer_id: row.try_get("customer_id").map_err(|e| SalesError::Database(e.to_string()))?,
        order_date: row.try_get("order_date").map_err(|e| SalesError::Database(e.to_string()))?,
        delivery_date: row
            .try_get("delivery_date")
            .map_err(|e| SalesError::Database(e.to_string()))?,
        status,
        total_amount: row
            .try_get("total_amount")
            .map_err(|e| SalesError::Database(e.to_string()))?,
        currency: row.try_get("currency").map_err(|e| SalesError::Database(e.to_string()))?,
        lines: Vec::new(),
    })
}

fn row_to_invoice(row: &sqlx::postgres::PgRow) -> Result<Invoice, SalesError> {
    let status_str: String =
        row.try_get("status").map_err(|e| SalesError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(InvoiceStatus::Draft);
    Ok(Invoice {
        id: row.try_get("id").map_err(|e| SalesError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| SalesError::Database(e.to_string()))?,
        customer_id: row.try_get("customer_id").map_err(|e| SalesError::Database(e.to_string()))?,
        order_id: row.try_get("order_id").map_err(|e| SalesError::Database(e.to_string()))?,
        invoice_date: row
            .try_get("invoice_date")
            .map_err(|e| SalesError::Database(e.to_string()))?,
        due_date: row.try_get("due_date").map_err(|e| SalesError::Database(e.to_string()))?,
        status,
        subtotal: row.try_get("subtotal").map_err(|e| SalesError::Database(e.to_string()))?,
        tax_amount: row.try_get("tax_amount").map_err(|e| SalesError::Database(e.to_string()))?,
        total_amount: row
            .try_get("total_amount")
            .map_err(|e| SalesError::Database(e.to_string()))?,
        currency: row.try_get("currency").map_err(|e| SalesError::Database(e.to_string()))?,
        lines: Vec::new(),
    })
}

fn row_to_payment(row: &sqlx::postgres::PgRow) -> Result<Payment, SalesError> {
    let payment_method_str: String =
        row.try_get("payment_method").map_err(|e| SalesError::Database(e.to_string()))?;
    let payment_method =
        serde_json::from_str(&format!("\"{}\"", payment_method_str)).unwrap_or(PaymentMethod::Cash);
    let status_str: String =
        row.try_get("status").map_err(|e| SalesError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(PaymentStatus::Pending);
    Ok(Payment {
        id: row.try_get("id").map_err(|e| SalesError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| SalesError::Database(e.to_string()))?,
        invoice_id: row.try_get("invoice_id").map_err(|e| SalesError::Database(e.to_string()))?,
        amount: row.try_get("amount").map_err(|e| SalesError::Database(e.to_string()))?,
        payment_date: row
            .try_get("payment_date")
            .map_err(|e| SalesError::Database(e.to_string()))?,
        payment_method,
        reference: row.try_get("reference").map_err(|e| SalesError::Database(e.to_string()))?,
        status,
    })
}

#[derive(Clone)]
pub struct CustomerRepository {
    pool: PgPool,
}

impl CustomerRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, customer: &Customer) -> SalesResult<()> {
        sqlx::query(r#"INSERT INTO sales_customers (id, tenant_id, name, code, email, phone, address, credit_limit, payment_terms, is_active) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
        ).bind(customer.id).bind(customer.tenant_id).bind(&customer.name).bind(&customer.code)
        .bind(&customer.email).bind(&customer.phone).bind(&customer.address)
        .bind(customer.credit_limit).bind(customer.payment_terms).bind(customer.is_active)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> SalesResult<Option<Customer>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, name, code, email, phone, address, credit_limit, payment_terms, is_active FROM sales_customers WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_customer(&r)).transpose()
    }

    pub async fn update(&self, customer: &Customer) -> SalesResult<()> {
        sqlx::query(r#"UPDATE sales_customers SET name = $3, email = $4, phone = $5, address = $6, credit_limit = $7, payment_terms = $8, is_active = $9 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(customer.id).bind(customer.tenant_id).bind(&customer.name).bind(&customer.email)
        .bind(&customer.phone).bind(&customer.address).bind(customer.credit_limit).bind(customer.payment_terms).bind(customer.is_active)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn delete(&self, id: Uuid, tenant_id: Uuid) -> SalesResult<()> {
        sqlx::query("DELETE FROM sales_customers WHERE id = $1 AND tenant_id = $2")
            .bind(id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct QuotationRepository {
    pool: PgPool,
}

impl QuotationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, quotation: &Quotation) -> SalesResult<()> {
        sqlx::query(r#"INSERT INTO sales_quotations (id, tenant_id, customer_id, quotation_date, valid_until, status, total_amount, currency) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
        ).bind(quotation.id).bind(quotation.tenant_id).bind(quotation.customer_id)
        .bind(quotation.quotation_date).bind(quotation.valid_until).bind(serde_json::to_string(&quotation.status).unwrap().trim_matches('"'))
        .bind(quotation.total_amount).bind(&quotation.currency)
        .execute(&self.pool).await.map_err(db_err)?;
        for line in &quotation.lines {
            sqlx::query(r#"INSERT INTO sales_quotation_lines (id, quotation_id, product_id, description, quantity, unit_price, discount, line_total) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
            ).bind(line.id).bind(line.quotation_id).bind(line.product_id).bind(&line.description)
            .bind(line.quantity).bind(line.unit_price).bind(line.discount).bind(line.line_total)
            .execute(&self.pool).await.map_err(db_err)?;
        }
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> SalesResult<Option<Quotation>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, customer_id, quotation_date, valid_until, status, total_amount, currency FROM sales_quotations WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_quotation(&r)).transpose()
    }

    pub async fn update(&self, quotation: &Quotation) -> SalesResult<()> {
        sqlx::query(r#"UPDATE sales_quotations SET status = $3, total_amount = $4 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(quotation.id).bind(quotation.tenant_id).bind(serde_json::to_string(&quotation.status).unwrap().trim_matches('"')).bind(quotation.total_amount)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct SalesOrderRepository {
    pool: PgPool,
}

impl SalesOrderRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, order: &SalesOrder) -> SalesResult<()> {
        sqlx::query(r#"INSERT INTO sales_orders (id, tenant_id, customer_id, order_date, delivery_date, status, total_amount, currency) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
        ).bind(order.id).bind(order.tenant_id).bind(order.customer_id)
        .bind(order.order_date).bind(order.delivery_date).bind(serde_json::to_string(&order.status).unwrap().trim_matches('"'))
        .bind(order.total_amount).bind(&order.currency)
        .execute(&self.pool).await.map_err(db_err)?;
        for line in &order.lines {
            sqlx::query(r#"INSERT INTO sales_order_lines (id, order_id, product_id, description, quantity, unit_price, discount, line_total, quantity_delivered, quantity_invoiced) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
            ).bind(line.id).bind(line.order_id).bind(line.product_id).bind(&line.description)
            .bind(line.quantity).bind(line.unit_price).bind(line.discount).bind(line.line_total).bind(line.quantity_delivered).bind(line.quantity_invoiced)
            .execute(&self.pool).await.map_err(db_err)?;
        }
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> SalesResult<Option<SalesOrder>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, customer_id, order_date, delivery_date, status, total_amount, currency FROM sales_orders WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_order(&r)).transpose()
    }

    pub async fn update(&self, order: &SalesOrder) -> SalesResult<()> {
        sqlx::query(r#"UPDATE sales_orders SET status = $3, total_amount = $4 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(order.id).bind(order.tenant_id).bind(serde_json::to_string(&order.status).unwrap().trim_matches('"')).bind(order.total_amount)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct InvoiceRepository {
    pool: PgPool,
}

impl InvoiceRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, invoice: &Invoice) -> SalesResult<()> {
        sqlx::query(r#"INSERT INTO sales_invoices (id, tenant_id, customer_id, order_id, invoice_date, due_date, status, subtotal, tax_amount, total_amount, currency) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)"#,
        ).bind(invoice.id).bind(invoice.tenant_id).bind(invoice.customer_id).bind(invoice.order_id)
        .bind(invoice.invoice_date).bind(invoice.due_date).bind(serde_json::to_string(&invoice.status).unwrap().trim_matches('"'))
        .bind(invoice.subtotal).bind(invoice.tax_amount).bind(invoice.total_amount).bind(&invoice.currency)
        .execute(&self.pool).await.map_err(db_err)?;
        for line in &invoice.lines {
            sqlx::query(r#"INSERT INTO sales_invoice_lines (id, invoice_id, product_id, description, quantity, unit_price, discount, tax_rate, line_total, line_tax) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
            ).bind(line.id).bind(line.invoice_id).bind(line.product_id).bind(&line.description)
            .bind(line.quantity).bind(line.unit_price).bind(line.discount).bind(line.tax_rate).bind(line.line_total).bind(line.line_tax)
            .execute(&self.pool).await.map_err(db_err)?;
        }
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> SalesResult<Option<Invoice>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, customer_id, order_id, invoice_date, due_date, status, subtotal, tax_amount, total_amount, currency FROM sales_invoices WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_invoice(&r)).transpose()
    }

    pub async fn update(&self, invoice: &Invoice) -> SalesResult<()> {
        sqlx::query(r#"UPDATE sales_invoices SET status = $3 WHERE id = $1 AND tenant_id = $2"#)
            .bind(invoice.id)
            .bind(invoice.tenant_id)
            .bind(serde_json::to_string(&invoice.status).unwrap().trim_matches('"'))
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct PaymentRepository {
    pool: PgPool,
}

impl PaymentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, payment: &Payment) -> SalesResult<()> {
        sqlx::query(r#"INSERT INTO sales_payments (id, tenant_id, invoice_id, amount, payment_date, payment_method, reference, status) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
        ).bind(payment.id).bind(payment.tenant_id).bind(payment.invoice_id).bind(payment.amount)
        .bind(payment.payment_date).bind(serde_json::to_string(&payment.payment_method).unwrap().trim_matches('"')).bind(&payment.reference)
        .bind(serde_json::to_string(&payment.status).unwrap().trim_matches('"'))
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> SalesResult<Option<Payment>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, invoice_id, amount, payment_date, payment_method, reference, status FROM sales_payments WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_payment(&r)).transpose()
    }
}
