use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerCreated {
    pub customer_id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub code: String,
    pub occurred_at: DateTime<Utc>,
}

impl CustomerCreated {
    pub fn new(customer: &Customer) -> Self {
        Self {
            customer_id: customer.id,
            tenant_id: customer.tenant_id,
            name: customer.name.clone(),
            code: customer.code.clone(),
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotationSent {
    pub quotation_id: Uuid,
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub total_amount: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl QuotationSent {
    pub fn new(quotation: &Quotation) -> Self {
        Self {
            quotation_id: quotation.id,
            tenant_id: quotation.tenant_id,
            customer_id: quotation.customer_id,
            total_amount: quotation.total_amount,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderConfirmed {
    pub order_id: Uuid,
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub total_amount: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl OrderConfirmed {
    pub fn new(order: &SalesOrder) -> Self {
        Self {
            order_id: order.id,
            tenant_id: order.tenant_id,
            customer_id: order.customer_id,
            total_amount: order.total_amount,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceCreated {
    pub invoice_id: Uuid,
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub total_amount: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl InvoiceCreated {
    pub fn new(invoice: &Invoice) -> Self {
        Self {
            invoice_id: invoice.id,
            tenant_id: invoice.tenant_id,
            customer_id: invoice.customer_id,
            total_amount: invoice.total_amount,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentReceived {
    pub payment_id: Uuid,
    pub tenant_id: Uuid,
    pub invoice_id: Uuid,
    pub amount: Decimal,
    pub payment_method: PaymentMethod,
    pub occurred_at: DateTime<Utc>,
}

impl PaymentReceived {
    pub fn new(payment: &Payment) -> Self {
        Self {
            payment_id: payment.id,
            tenant_id: payment.tenant_id,
            invoice_id: payment.invoice_id,
            amount: payment.amount,
            payment_method: payment.payment_method.clone(),
            occurred_at: Utc::now(),
        }
    }
}
