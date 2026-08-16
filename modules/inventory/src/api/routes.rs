use axum::{
    routing::{delete, get, post, put},
    Router,
};

use super::handlers;

use crate::application::InventoryService;

pub fn router() -> Router<InventoryService> {
    Router::new()
        // Products
        .route("/products", post(handlers::create_product))
        .route("/products", get(handlers::list_products))
        .route("/products/:id", get(handlers::get_product))
        .route("/products/:id", put(handlers::update_product))
        .route("/products/:id", delete(handlers::delete_product))
        // Warehouses
        .route("/warehouses", post(handlers::create_warehouse))
        .route("/warehouses", get(handlers::list_warehouses))
        .route("/warehouses/:id", get(handlers::get_warehouse))
        // Locations
        .route("/locations", post(handlers::create_location))
        .route("/warehouses/:warehouse_id/locations", get(handlers::list_locations))
        // Stock
        .route("/stock", get(handlers::list_stock))
        .route("/stock/:product_id/:warehouse_id", get(handlers::get_stock))
        // Stock Movements
        .route("/stock/receive", post(handlers::receive_stock))
        .route("/stock/issue", post(handlers::issue_stock))
        .route("/stock/transfer", post(handlers::transfer_stock))
        .route("/stock/movements", get(handlers::list_movements))
        // Stock Reservations
        .route("/stock/reserve", post(handlers::reserve_stock))
        .route("/stock/reservations/:id/release", post(handlers::release_reservation))
        // Stock Adjustments
        .route("/stock/adjustments", post(handlers::create_adjustment))
        .route("/stock/adjustments", get(handlers::list_adjustments))
        .route("/stock/adjustments/:id/approve", post(handlers::approve_adjustment))
        .route("/stock/adjustments/:id/reject", post(handlers::reject_adjustment))
}
