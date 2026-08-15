use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::application::commands::*;
use crate::application::queries::*;
use crate::application::SalesService;
use crate::domain::*;

// ── Customer Handlers ──

pub async fn create_customer(
    State(_service): State<SalesService>,
    Json(_cmd): Json<CreateCustomerCommand>,
) -> Result<(StatusCode, Json<Customer>), StatusCode> {
    tracing::info!("Creating customer");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_customers(
    State(_service): State<SalesService>,
    Query(_params): Query<ListCustomersQuery>,
) -> Result<Json<Vec<CustomerQueryResult>>, StatusCode> {
    tracing::info!("Listing customers");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_customer(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<CustomerQueryResult>, StatusCode> {
    tracing::info!("Getting customer");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn update_customer(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
    Json(_cmd): Json<UpdateCustomerCommand>,
) -> Result<Json<CustomerQueryResult>, StatusCode> {
    tracing::info!("Updating customer");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn delete_customer(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("Deleting customer");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Quotation Handlers ──

pub async fn create_quotation(
    State(_service): State<SalesService>,
    Json(_cmd): Json<CreateQuotationCommand>,
) -> Result<(StatusCode, Json<Quotation>), StatusCode> {
    tracing::info!("Creating quotation");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_quotations(
    State(_service): State<SalesService>,
    Query(_params): Query<ListQuotationsQuery>,
) -> Result<Json<Vec<Quotation>>, StatusCode> {
    tracing::info!("Listing quotations");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_quotation(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Quotation>, StatusCode> {
    tracing::info!("Getting quotation");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn send_quotation(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Quotation>, StatusCode> {
    tracing::info!("Sending quotation");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn accept_quotation(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Quotation>, StatusCode> {
    tracing::info!("Accepting quotation");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn reject_quotation(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Quotation>, StatusCode> {
    tracing::info!("Rejecting quotation");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Sales Order Handlers ──

pub async fn create_sales_order(
    State(_service): State<SalesService>,
    Json(_cmd): Json<CreateSalesOrderCommand>,
) -> Result<(StatusCode, Json<SalesOrder>), StatusCode> {
    tracing::info!("Creating sales order");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_sales_orders(
    State(_service): State<SalesService>,
    Query(_params): Query<ListSalesOrdersQuery>,
) -> Result<Json<Vec<SalesOrder>>, StatusCode> {
    tracing::info!("Listing sales orders");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_sales_order(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<SalesOrder>, StatusCode> {
    tracing::info!("Getting sales order");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn confirm_order(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<SalesOrder>, StatusCode> {
    tracing::info!("Confirming sales order");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn cancel_order(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<SalesOrder>, StatusCode> {
    tracing::info!("Cancelling sales order");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Invoice Handlers ──

pub async fn create_invoice(
    State(_service): State<SalesService>,
    Json(_cmd): Json<CreateInvoiceCommand>,
) -> Result<(StatusCode, Json<Invoice>), StatusCode> {
    tracing::info!("Creating invoice");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_invoices(
    State(_service): State<SalesService>,
    Query(_params): Query<ListInvoicesQuery>,
) -> Result<Json<Vec<Invoice>>, StatusCode> {
    tracing::info!("Listing invoices");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_invoice(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Invoice>, StatusCode> {
    tracing::info!("Getting invoice");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn send_invoice(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Invoice>, StatusCode> {
    tracing::info!("Sending invoice");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn void_invoice(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Invoice>, StatusCode> {
    tracing::info!("Voiding invoice");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Payment Handlers ──

pub async fn create_payment(
    State(_service): State<SalesService>,
    Json(_cmd): Json<CreatePaymentCommand>,
) -> Result<(StatusCode, Json<Payment>), StatusCode> {
    tracing::info!("Creating payment");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_payments(
    State(_service): State<SalesService>,
    Query(_params): Query<ListPaymentsQuery>,
) -> Result<Json<Vec<Payment>>, StatusCode> {
    tracing::info!("Listing payments");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_payment(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Payment>, StatusCode> {
    tracing::info!("Getting payment");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn complete_payment(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Payment>, StatusCode> {
    tracing::info!("Completing payment");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn refund_payment(
    State(_service): State<SalesService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Payment>, StatusCode> {
    tracing::info!("Refunding payment");
    Err(StatusCode::NOT_IMPLEMENTED)
}
