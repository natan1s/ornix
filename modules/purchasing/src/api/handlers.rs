use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::application::commands::*;
use crate::application::queries::*;
use crate::application::PurchasingService;
use crate::domain::*;

// ── Supplier Handlers ──

pub async fn create_supplier(
    State(_service): State<PurchasingService>,
    Json(_cmd): Json<CreateSupplierCommand>,
) -> Result<(StatusCode, Json<Supplier>), StatusCode> {
    tracing::info!("Creating supplier");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_suppliers(
    State(_service): State<PurchasingService>,
    Query(_params): Query<ListSuppliersQuery>,
) -> Result<Json<Vec<SupplierQueryResult>>, StatusCode> {
    tracing::info!("Listing suppliers");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_supplier(
    State(_service): State<PurchasingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<SupplierQueryResult>, StatusCode> {
    tracing::info!("Getting supplier");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn update_supplier(
    State(_service): State<PurchasingService>,
    Path(_id): Path<Uuid>,
    Json(_cmd): Json<UpdateSupplierCommand>,
) -> Result<Json<SupplierQueryResult>, StatusCode> {
    tracing::info!("Updating supplier");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn delete_supplier(
    State(_service): State<PurchasingService>,
    Path(_id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("Deleting supplier");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Purchase Order Handlers ──

pub async fn create_purchase_order(
    State(_service): State<PurchasingService>,
    Json(_cmd): Json<CreatePurchaseOrderCommand>,
) -> Result<(StatusCode, Json<PurchaseOrder>), StatusCode> {
    tracing::info!("Creating purchase order");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_purchase_orders(
    State(_service): State<PurchasingService>,
    Query(_params): Query<ListPurchaseOrdersQuery>,
) -> Result<Json<Vec<PurchaseOrder>>, StatusCode> {
    tracing::info!("Listing purchase orders");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_purchase_order(
    State(_service): State<PurchasingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<PurchaseOrder>, StatusCode> {
    tracing::info!("Getting purchase order");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn submit_purchase_order(
    State(_service): State<PurchasingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<PurchaseOrder>, StatusCode> {
    tracing::info!("Submitting purchase order");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn approve_purchase_order(
    State(_service): State<PurchasingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<PurchaseOrder>, StatusCode> {
    tracing::info!("Approving purchase order");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn cancel_purchase_order(
    State(_service): State<PurchasingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<PurchaseOrder>, StatusCode> {
    tracing::info!("Cancelling purchase order");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Goods Receipt Handlers ──

pub async fn create_goods_receipt(
    State(_service): State<PurchasingService>,
    Json(_cmd): Json<CreateGoodsReceiptCommand>,
) -> Result<(StatusCode, Json<GoodsReceipt>), StatusCode> {
    tracing::info!("Creating goods receipt");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_goods_receipts(
    State(_service): State<PurchasingService>,
    Query(_params): Query<ListGoodsReceiptsQuery>,
) -> Result<Json<Vec<GoodsReceipt>>, StatusCode> {
    tracing::info!("Listing goods receipts");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_goods_receipt(
    State(_service): State<PurchasingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<GoodsReceipt>, StatusCode> {
    tracing::info!("Getting goods receipt");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Purchase Invoice Handlers ──

pub async fn create_purchase_invoice(
    State(_service): State<PurchasingService>,
    Json(_cmd): Json<CreatePurchaseInvoiceCommand>,
) -> Result<(StatusCode, Json<PurchaseInvoice>), StatusCode> {
    tracing::info!("Creating purchase invoice");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_purchase_invoices(
    State(_service): State<PurchasingService>,
    Query(_params): Query<ListPurchaseInvoicesQuery>,
) -> Result<Json<Vec<PurchaseInvoiceQueryResult>>, StatusCode> {
    tracing::info!("Listing purchase invoices");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_purchase_invoice(
    State(_service): State<PurchasingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<PurchaseInvoiceQueryResult>, StatusCode> {
    tracing::info!("Getting purchase invoice");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn approve_purchase_invoice(
    State(_service): State<PurchasingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<PurchaseInvoiceQueryResult>, StatusCode> {
    tracing::info!("Approving purchase invoice");
    Err(StatusCode::NOT_IMPLEMENTED)
}
