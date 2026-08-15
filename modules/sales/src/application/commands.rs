use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::*;

// ── Customer Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateCustomerCommand {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub credit_limit: Option<Decimal>,
    pub payment_terms: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateCustomerCommand {
    pub customer_id: Uuid,
    pub tenant_id: Uuid,
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub credit_limit: Option<Decimal>,
    pub payment_terms: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteCustomerCommand {
    pub customer_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Quotation Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateQuotationCommand {
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub quotation_date: NaiveDate,
    pub valid_until: NaiveDate,
    pub currency: String,
    pub lines: Vec<CreateQuotationLineCommand>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateQuotationLineCommand {
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub discount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendQuotationCommand {
    pub quotation_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcceptQuotationCommand {
    pub quotation_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectQuotationCommand {
    pub quotation_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Sales Order Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSalesOrderCommand {
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub order_date: NaiveDate,
    pub delivery_date: Option<NaiveDate>,
    pub currency: String,
    pub lines: Vec<CreateSalesOrderLineCommand>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSalesOrderLineCommand {
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub discount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmSalesOrderCommand {
    pub order_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelSalesOrderCommand {
    pub order_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Invoice Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInvoiceCommand {
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub order_id: Option<Uuid>,
    pub invoice_date: NaiveDate,
    pub due_date: NaiveDate,
    pub currency: String,
    pub lines: Vec<CreateInvoiceLineCommand>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInvoiceLineCommand {
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub discount: Decimal,
    pub tax_rate: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendInvoiceCommand {
    pub invoice_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoidInvoiceCommand {
    pub invoice_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Payment Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePaymentCommand {
    pub tenant_id: Uuid,
    pub invoice_id: Uuid,
    pub amount: Decimal,
    pub payment_date: NaiveDate,
    pub payment_method: PaymentMethod,
    pub reference: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletePaymentCommand {
    pub payment_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefundPaymentCommand {
    pub payment_id: Uuid,
    pub tenant_id: Uuid,
}
