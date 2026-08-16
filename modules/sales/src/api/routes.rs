use axum::{
    routing::{delete, get, post, put},
    Router,
};

use super::handlers;

use crate::application::SalesService;

pub fn router() -> Router<SalesService> {
    Router::new()
        // Customers
        .route("/customers", post(handlers::create_customer))
        .route("/customers", get(handlers::list_customers))
        .route("/customers/:id", get(handlers::get_customer))
        .route("/customers/:id", put(handlers::update_customer))
        .route("/customers/:id", delete(handlers::delete_customer))
        // Quotations
        .route("/quotations", post(handlers::create_quotation))
        .route("/quotations", get(handlers::list_quotations))
        .route("/quotations/:id", get(handlers::get_quotation))
        .route("/quotations/:id/send", post(handlers::send_quotation))
        .route("/quotations/:id/accept", post(handlers::accept_quotation))
        .route("/quotations/:id/reject", post(handlers::reject_quotation))
        // Sales Orders
        .route("/orders", post(handlers::create_sales_order))
        .route("/orders", get(handlers::list_sales_orders))
        .route("/orders/:id", get(handlers::get_sales_order))
        .route("/orders/:id/confirm", post(handlers::confirm_order))
        .route("/orders/:id/cancel", post(handlers::cancel_order))
        // Invoices
        .route("/invoices", post(handlers::create_invoice))
        .route("/invoices", get(handlers::list_invoices))
        .route("/invoices/:id", get(handlers::get_invoice))
        .route("/invoices/:id/send", post(handlers::send_invoice))
        .route("/invoices/:id/void", post(handlers::void_invoice))
        // Payments
        .route("/payments", post(handlers::create_payment))
        .route("/payments", get(handlers::list_payments))
        .route("/payments/:id", get(handlers::get_payment))
        .route("/payments/:id/complete", post(handlers::complete_payment))
        .route("/payments/:id/refund", post(handlers::refund_payment))
}
