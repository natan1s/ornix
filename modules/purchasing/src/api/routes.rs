use axum::{
    routing::{delete, get, post, put},
    Router,
};

use super::handlers;

use crate::application::PurchasingService;

pub fn router() -> Router<PurchasingService> {
    Router::new()
        // Suppliers
        .route("/suppliers", post(handlers::create_supplier))
        .route("/suppliers", get(handlers::list_suppliers))
        .route("/suppliers/:id", get(handlers::get_supplier))
        .route("/suppliers/:id", put(handlers::update_supplier))
        .route("/suppliers/:id", delete(handlers::delete_supplier))
        // Purchase Orders
        .route("/purchase-orders", post(handlers::create_purchase_order))
        .route("/purchase-orders", get(handlers::list_purchase_orders))
        .route("/purchase-orders/:id", get(handlers::get_purchase_order))
        .route("/purchase-orders/:id/submit", post(handlers::submit_purchase_order))
        .route("/purchase-orders/:id/approve", post(handlers::approve_purchase_order))
        .route("/purchase-orders/:id/cancel", post(handlers::cancel_purchase_order))
        // Goods Receipts
        .route("/goods-receipts", post(handlers::create_goods_receipt))
        .route("/goods-receipts", get(handlers::list_goods_receipts))
        .route("/goods-receipts/:id", get(handlers::get_goods_receipt))
        // Purchase Invoices
        .route("/purchase-invoices", post(handlers::create_purchase_invoice))
        .route("/purchase-invoices", get(handlers::list_purchase_invoices))
        .route("/purchase-invoices/:id", get(handlers::get_purchase_invoice))
        .route("/purchase-invoices/:id/approve", post(handlers::approve_purchase_invoice))
}
