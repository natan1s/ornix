use sqlx::PgPool;
use sqlx::Row;
use uuid::Uuid;

use crate::application::InventoryError;
use crate::application::InventoryResult;
use crate::domain::*;

fn db_err(e: sqlx::Error) -> InventoryError {
    InventoryError::Database(e.to_string())
}

fn row_to_product(row: &sqlx::postgres::PgRow) -> Result<Product, InventoryError> {
    let product_type_str: String =
        row.try_get("product_type").map_err(|e| InventoryError::Database(e.to_string()))?;
    let product_type =
        serde_json::from_str(&format!("\"{}\"", product_type_str)).unwrap_or(ProductType::Physical);
    Ok(Product {
        id: row.try_get("id").map_err(|e| InventoryError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| InventoryError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| InventoryError::Database(e.to_string()))?,
        sku: row.try_get("sku").map_err(|e| InventoryError::Database(e.to_string()))?,
        description: row
            .try_get("description")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        product_type,
        category_id: row
            .try_get("category_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        unit_id: row.try_get("unit_id").map_err(|e| InventoryError::Database(e.to_string()))?,
        is_active: row.try_get("is_active").map_err(|e| InventoryError::Database(e.to_string()))?,
        barcode: row.try_get("barcode").map_err(|e| InventoryError::Database(e.to_string()))?,
    })
}

fn row_to_warehouse(row: &sqlx::postgres::PgRow) -> Result<Warehouse, InventoryError> {
    Ok(Warehouse {
        id: row.try_get("id").map_err(|e| InventoryError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| InventoryError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| InventoryError::Database(e.to_string()))?,
        code: row.try_get("code").map_err(|e| InventoryError::Database(e.to_string()))?,
        address: row.try_get("address").map_err(|e| InventoryError::Database(e.to_string()))?,
        is_active: row.try_get("is_active").map_err(|e| InventoryError::Database(e.to_string()))?,
    })
}

fn row_to_location(row: &sqlx::postgres::PgRow) -> Result<Location, InventoryError> {
    let location_type_str: String =
        row.try_get("location_type").map_err(|e| InventoryError::Database(e.to_string()))?;
    let location_type = serde_json::from_str(&format!("\"{}\"", location_type_str))
        .unwrap_or(LocationType::Storage);
    Ok(Location {
        id: row.try_get("id").map_err(|e| InventoryError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| InventoryError::Database(e.to_string()))?,
        warehouse_id: row
            .try_get("warehouse_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        code: row.try_get("code").map_err(|e| InventoryError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| InventoryError::Database(e.to_string()))?,
        location_type,
    })
}

fn row_to_stock(row: &sqlx::postgres::PgRow) -> Result<Stock, InventoryError> {
    Ok(Stock {
        id: row.try_get("id").map_err(|e| InventoryError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| InventoryError::Database(e.to_string()))?,
        product_id: row
            .try_get("product_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        warehouse_id: row
            .try_get("warehouse_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        location_id: row
            .try_get("location_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        quantity_on_hand: row
            .try_get("quantity_on_hand")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        quantity_reserved: row
            .try_get("quantity_reserved")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        quantity_available: row
            .try_get("quantity_available")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        reorder_point: row
            .try_get("reorder_point")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        reorder_quantity: row
            .try_get("reorder_quantity")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
    })
}

fn row_to_reservation(row: &sqlx::postgres::PgRow) -> Result<StockReservation, InventoryError> {
    let status_str: String =
        row.try_get("status").map_err(|e| InventoryError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(ReservationStatus::Pending);
    Ok(StockReservation {
        id: row.try_get("id").map_err(|e| InventoryError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| InventoryError::Database(e.to_string()))?,
        product_id: row
            .try_get("product_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        warehouse_id: row
            .try_get("warehouse_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        quantity: row.try_get("quantity").map_err(|e| InventoryError::Database(e.to_string()))?,
        reference_type: row
            .try_get("reference_type")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        reference_id: row
            .try_get("reference_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        status,
        expires_at: row
            .try_get("expires_at")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
    })
}

fn row_to_adjustment(row: &sqlx::postgres::PgRow) -> Result<StockAdjustment, InventoryError> {
    let status_str: String =
        row.try_get("status").map_err(|e| InventoryError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(AdjustmentStatus::Pending);
    Ok(StockAdjustment {
        id: row.try_get("id").map_err(|e| InventoryError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| InventoryError::Database(e.to_string()))?,
        product_id: row
            .try_get("product_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        warehouse_id: row
            .try_get("warehouse_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        location_id: row
            .try_get("location_id")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        quantity_before: row
            .try_get("quantity_before")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        quantity_after: row
            .try_get("quantity_after")
            .map_err(|e| InventoryError::Database(e.to_string()))?,
        reason: row.try_get("reason").map_err(|e| InventoryError::Database(e.to_string()))?,
        status,
    })
}

// ── Product Repository ──

#[derive(Clone)]
pub struct ProductRepository {
    pool: PgPool,
}

impl ProductRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, product: &Product) -> InventoryResult<()> {
        sqlx::query(
            r#"INSERT INTO inventory_products (id, tenant_id, name, sku, description, product_type, category_id, unit_id, is_active, barcode)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#,
        )
        .bind(product.id).bind(product.tenant_id).bind(&product.name).bind(&product.sku)
        .bind(&product.description).bind(serde_json::to_string(&product.product_type).unwrap().trim_matches('"'))
        .bind(product.category_id).bind(product.unit_id).bind(product.is_active).bind(&product.barcode)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> InventoryResult<Option<Product>> {
        let row = sqlx::query(
            r#"SELECT id, tenant_id, name, sku, description, product_type, category_id, unit_id, is_active, barcode
               FROM inventory_products WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_product(&r)).transpose()
    }

    pub async fn update(&self, product: &Product) -> InventoryResult<()> {
        sqlx::query(r#"UPDATE inventory_products SET name = $3, description = $4, is_active = $5 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(product.id).bind(product.tenant_id).bind(&product.name).bind(&product.description).bind(product.is_active)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn delete(&self, id: Uuid, tenant_id: Uuid) -> InventoryResult<()> {
        sqlx::query("DELETE FROM inventory_products WHERE id = $1 AND tenant_id = $2")
            .bind(id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

// ── Warehouse Repository ──

#[derive(Clone)]
pub struct WarehouseRepository {
    pool: PgPool,
}

impl WarehouseRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, warehouse: &Warehouse) -> InventoryResult<()> {
        sqlx::query(r#"INSERT INTO inventory_warehouses (id, tenant_id, name, code, address, is_active) VALUES ($1, $2, $3, $4, $5, $6)"#,
        ).bind(warehouse.id).bind(warehouse.tenant_id).bind(&warehouse.name).bind(&warehouse.code).bind(&warehouse.address).bind(warehouse.is_active)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(
        &self,
        id: Uuid,
        tenant_id: Uuid,
    ) -> InventoryResult<Option<Warehouse>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, name, code, address, is_active FROM inventory_warehouses WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_warehouse(&r)).transpose()
    }
}

// ── Location Repository ──

#[derive(Clone)]
pub struct LocationRepository {
    pool: PgPool,
}

impl LocationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, location: &Location) -> InventoryResult<()> {
        sqlx::query(r#"INSERT INTO inventory_locations (id, tenant_id, warehouse_id, code, name, location_type) VALUES ($1, $2, $3, $4, $5, $6)"#,
        ).bind(location.id).bind(location.tenant_id).bind(location.warehouse_id).bind(&location.code).bind(&location.name)
        .bind(serde_json::to_string(&location.location_type).unwrap().trim_matches('"'))
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> InventoryResult<Option<Location>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, warehouse_id, code, name, location_type FROM inventory_locations WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_location(&r)).transpose()
    }
}

// ── Stock Repository ──

#[derive(Clone)]
pub struct StockRepository {
    pool: PgPool,
}

impl StockRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_product_location(
        &self,
        tenant_id: Uuid,
        product_id: Uuid,
        location_id: Uuid,
    ) -> InventoryResult<Option<Stock>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, product_id, warehouse_id, location_id, quantity_on_hand, quantity_reserved, quantity_available, reorder_point, reorder_quantity FROM inventory_stock WHERE tenant_id = $1 AND product_id = $2 AND location_id = $3"#,
        ).bind(tenant_id).bind(product_id).bind(location_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_stock(&r)).transpose()
    }

    pub async fn find_by_product_warehouse(
        &self,
        tenant_id: Uuid,
        product_id: Uuid,
        warehouse_id: Uuid,
    ) -> InventoryResult<Option<Stock>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, product_id, warehouse_id, location_id, quantity_on_hand, quantity_reserved, quantity_available, reorder_point, reorder_quantity FROM inventory_stock WHERE tenant_id = $1 AND product_id = $2 AND warehouse_id = $3"#,
        ).bind(tenant_id).bind(product_id).bind(warehouse_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_stock(&r)).transpose()
    }

    pub async fn update(&self, stock: &Stock) -> InventoryResult<()> {
        sqlx::query(r#"UPDATE inventory_stock SET quantity_on_hand = $3, quantity_reserved = $4, quantity_available = $5 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(stock.id).bind(stock.tenant_id).bind(stock.quantity_on_hand).bind(stock.quantity_reserved).bind(stock.quantity_available)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}

// ── Stock Movement Repository ──

#[derive(Clone)]
pub struct StockMovementRepository {
    pool: PgPool,
}

impl StockMovementRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, movement: &StockMovement) -> InventoryResult<()> {
        sqlx::query(r#"INSERT INTO inventory_stock_movements (id, tenant_id, product_id, from_location_id, to_location_id, quantity, movement_type, reference_type, reference_id) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
        ).bind(movement.id).bind(movement.tenant_id).bind(movement.product_id).bind(movement.from_location_id).bind(movement.to_location_id)
        .bind(movement.quantity).bind(serde_json::to_string(&movement.movement_type).unwrap().trim_matches('"'))
        .bind(&movement.reference_type).bind(movement.reference_id)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}

// ── Stock Reservation Repository ──

#[derive(Clone)]
pub struct StockReservationRepository {
    pool: PgPool,
}

impl StockReservationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, reservation: &StockReservation) -> InventoryResult<()> {
        sqlx::query(r#"INSERT INTO inventory_stock_reservations (id, tenant_id, product_id, warehouse_id, quantity, reference_type, reference_id, status, expires_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
        ).bind(reservation.id).bind(reservation.tenant_id).bind(reservation.product_id).bind(reservation.warehouse_id)
        .bind(reservation.quantity).bind(&reservation.reference_type).bind(reservation.reference_id)
        .bind(serde_json::to_string(&reservation.status).unwrap().trim_matches('"')).bind(reservation.expires_at)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(
        &self,
        id: Uuid,
        tenant_id: Uuid,
    ) -> InventoryResult<Option<StockReservation>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, product_id, warehouse_id, quantity, reference_type, reference_id, status, expires_at FROM inventory_stock_reservations WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_reservation(&r)).transpose()
    }

    pub async fn update(&self, reservation: &StockReservation) -> InventoryResult<()> {
        sqlx::query(r#"UPDATE inventory_stock_reservations SET status = $3 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(reservation.id).bind(reservation.tenant_id).bind(serde_json::to_string(&reservation.status).unwrap().trim_matches('"'))
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}

// ── Stock Adjustment Repository ──

#[derive(Clone)]
pub struct StockAdjustmentRepository {
    pool: PgPool,
}

impl StockAdjustmentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, adjustment: &StockAdjustment) -> InventoryResult<()> {
        sqlx::query(r#"INSERT INTO inventory_stock_adjustments (id, tenant_id, product_id, warehouse_id, location_id, quantity_before, quantity_after, reason, status) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
        ).bind(adjustment.id).bind(adjustment.tenant_id).bind(adjustment.product_id).bind(adjustment.warehouse_id)
        .bind(adjustment.location_id).bind(adjustment.quantity_before).bind(adjustment.quantity_after).bind(&adjustment.reason)
        .bind(serde_json::to_string(&adjustment.status).unwrap().trim_matches('"'))
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(
        &self,
        id: Uuid,
        tenant_id: Uuid,
    ) -> InventoryResult<Option<StockAdjustment>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, product_id, warehouse_id, location_id, quantity_before, quantity_after, reason, status FROM inventory_stock_adjustments WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_adjustment(&r)).transpose()
    }

    pub async fn update(&self, adjustment: &StockAdjustment) -> InventoryResult<()> {
        sqlx::query(r#"UPDATE inventory_stock_adjustments SET status = $3 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(adjustment.id).bind(adjustment.tenant_id).bind(serde_json::to_string(&adjustment.status).unwrap().trim_matches('"'))
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}
