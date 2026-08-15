use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

// ── Customer Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetCustomerQuery {
    pub customer_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListCustomersQuery {
    pub tenant_id: Uuid,
    pub is_active: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerQueryResult {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub credit_limit: Decimal,
    pub payment_terms: Option<i32>,
    pub is_active: bool,
}

impl From<Customer> for CustomerQueryResult {
    fn from(c: Customer) -> Self {
        Self {
            id: c.id,
            name: c.name,
            code: c.code,
            email: c.email,
            phone: c.phone,
            credit_limit: c.credit_limit,
            payment_terms: c.payment_terms,
            is_active: c.is_active,
        }
    }
}

// ── Quotation Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetQuotationQuery {
    pub quotation_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListQuotationsQuery {
    pub tenant_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub status: Option<QuotationStatus>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

// ── Sales Order Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetSalesOrderQuery {
    pub order_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListSalesOrdersQuery {
    pub tenant_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub status: Option<SalesOrderStatus>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

// ── Invoice Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetInvoiceQuery {
    pub invoice_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListInvoicesQuery {
    pub tenant_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub status: Option<InvoiceStatus>,
    pub overdue: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

// ── Payment Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPaymentsQuery {
    pub tenant_id: Uuid,
    pub invoice_id: Option<Uuid>,
    pub status: Option<PaymentStatus>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}
