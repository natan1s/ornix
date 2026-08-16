use crate::application::commands::*;
use crate::domain::*;
use crate::infrastructure::repositories::*;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum InventoryError {
    #[error("Product not found: {0}")]
    ProductNotFound(Uuid),
    #[error("Warehouse not found: {0}")]
    WarehouseNotFound(Uuid),
    #[error("Location not found: {0}")]
    LocationNotFound(Uuid),
    #[error("Stock not found")]
    StockNotFound,
    #[error("Reservation not found: {0}")]
    ReservationNotFound(Uuid),
    #[error("Adjustment not found: {0}")]
    AdjustmentNotFound(Uuid),
    #[error("Insufficient stock: {0}")]
    InsufficientStock(String),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Business rule violation: {0}")]
    BusinessRule(String),
    #[error("Database error: {0}")]
    Database(String),
}

pub type InventoryResult<T> = Result<T, InventoryError>;

#[derive(Clone)]
pub struct InventoryService {
    product_repo: ProductRepository,
    #[allow(dead_code)]
    warehouse_repo: WarehouseRepository,
    #[allow(dead_code)]
    location_repo: LocationRepository,
    stock_repo: StockRepository,
    movement_repo: StockMovementRepository,
    reservation_repo: StockReservationRepository,
    adjustment_repo: StockAdjustmentRepository,
}

impl InventoryService {
    pub fn new(
        product_repo: ProductRepository,
        warehouse_repo: WarehouseRepository,
        location_repo: LocationRepository,
        stock_repo: StockRepository,
        movement_repo: StockMovementRepository,
        reservation_repo: StockReservationRepository,
        adjustment_repo: StockAdjustmentRepository,
    ) -> Self {
        Self {
            product_repo,
            warehouse_repo,
            location_repo,
            stock_repo,
            movement_repo,
            reservation_repo,
            adjustment_repo,
        }
    }

    // ── Product Operations ──

    pub async fn create_product(&self, cmd: CreateProductCommand) -> InventoryResult<Product> {
        let mut product = Product::new(cmd.tenant_id, cmd.name, cmd.sku, cmd.product_type);
        if let Some(desc) = cmd.description {
            product = product.with_description(desc);
        }
        if let Some(category_id) = cmd.category_id {
            product = product.with_category(category_id);
        }
        if let Some(barcode) = cmd.barcode {
            product = product.with_barcode(barcode);
        }
        self.product_repo.create(&product).await?;
        Ok(product)
    }

    pub async fn update_product(&self, cmd: UpdateProductCommand) -> InventoryResult<Product> {
        let mut product = self
            .product_repo
            .find_by_id(cmd.product_id, cmd.tenant_id)
            .await?
            .ok_or(InventoryError::ProductNotFound(cmd.product_id))?;
        if let Some(name) = cmd.name {
            product.name = name;
        }
        if let Some(description) = cmd.description {
            product.description = Some(description);
        }
        if let Some(is_active) = cmd.is_active {
            product.is_active = is_active;
        }
        self.product_repo.update(&product).await?;
        Ok(product)
    }

    // ── Stock Operations ──

    pub async fn receive_stock(&self, cmd: ReceiveStockCommand) -> InventoryResult<StockMovement> {
        let mut stock = self
            .stock_repo
            .find_by_product_location(cmd.tenant_id, cmd.product_id, cmd.to_location_id)
            .await?
            .ok_or(InventoryError::StockNotFound)?;

        stock.add_quantity(cmd.quantity);
        self.stock_repo.update(&stock).await?;

        let movement = StockMovement::receipt(
            cmd.tenant_id,
            cmd.product_id,
            cmd.to_location_id,
            cmd.quantity,
            cmd.reference_type,
            cmd.reference_id,
        );
        self.movement_repo.create(&movement).await?;
        Ok(movement)
    }

    pub async fn issue_stock(&self, cmd: IssueStockCommand) -> InventoryResult<StockMovement> {
        let mut stock = self
            .stock_repo
            .find_by_product_location(cmd.tenant_id, cmd.product_id, cmd.from_location_id)
            .await?
            .ok_or(InventoryError::StockNotFound)?;

        stock.subtract_quantity(cmd.quantity).map_err(InventoryError::BusinessRule)?;
        self.stock_repo.update(&stock).await?;

        let movement = StockMovement::issue(
            cmd.tenant_id,
            cmd.product_id,
            cmd.from_location_id,
            cmd.quantity,
            cmd.reference_type,
            cmd.reference_id,
        );
        self.movement_repo.create(&movement).await?;
        Ok(movement)
    }

    pub async fn transfer_stock(
        &self,
        cmd: TransferStockCommand,
    ) -> InventoryResult<StockMovement> {
        let mut from_stock = self
            .stock_repo
            .find_by_product_location(cmd.tenant_id, cmd.product_id, cmd.from_location_id)
            .await?
            .ok_or(InventoryError::StockNotFound)?;

        from_stock.subtract_quantity(cmd.quantity).map_err(InventoryError::BusinessRule)?;

        let mut to_stock = self
            .stock_repo
            .find_by_product_location(cmd.tenant_id, cmd.product_id, cmd.to_location_id)
            .await?
            .ok_or(InventoryError::StockNotFound)?;

        to_stock.add_quantity(cmd.quantity);

        self.stock_repo.update(&from_stock).await?;
        self.stock_repo.update(&to_stock).await?;

        let movement = StockMovement::transfer(
            cmd.tenant_id,
            cmd.product_id,
            cmd.from_location_id,
            cmd.to_location_id,
            cmd.quantity,
        );
        self.movement_repo.create(&movement).await?;
        Ok(movement)
    }

    // ── Reservation Operations ──

    pub async fn reserve_stock(
        &self,
        cmd: ReserveStockCommand,
    ) -> InventoryResult<StockReservation> {
        let mut stock = self
            .stock_repo
            .find_by_product_warehouse(cmd.tenant_id, cmd.product_id, cmd.warehouse_id)
            .await?
            .ok_or(InventoryError::StockNotFound)?;

        stock.reserve(cmd.quantity).map_err(InventoryError::BusinessRule)?;
        self.stock_repo.update(&stock).await?;

        let mut reservation = StockReservation::new(
            cmd.tenant_id,
            cmd.product_id,
            cmd.warehouse_id,
            cmd.quantity,
            cmd.expires_at,
        );
        if let (Some(ref_type), Some(ref_id)) = (cmd.reference_type, cmd.reference_id) {
            reservation = reservation.with_reference(ref_type, ref_id);
        }
        reservation.confirm().map_err(InventoryError::BusinessRule)?;
        self.reservation_repo.create(&reservation).await?;
        Ok(reservation)
    }

    // ── Adjustment Operations ──

    pub async fn create_adjustment(
        &self,
        cmd: CreateStockAdjustmentCommand,
    ) -> InventoryResult<StockAdjustment> {
        let stock = self
            .stock_repo
            .find_by_product_location(cmd.tenant_id, cmd.product_id, cmd.location_id)
            .await?
            .ok_or(InventoryError::StockNotFound)?;

        let adjustment = StockAdjustment::new(
            cmd.tenant_id,
            cmd.product_id,
            cmd.warehouse_id,
            cmd.location_id,
            stock.quantity_on_hand,
            cmd.quantity_after,
            cmd.reason,
        );
        self.adjustment_repo.create(&adjustment).await?;
        Ok(adjustment)
    }

    pub async fn approve_adjustment(
        &self,
        cmd: ApproveStockAdjustmentCommand,
    ) -> InventoryResult<StockAdjustment> {
        let mut adjustment = self
            .adjustment_repo
            .find_by_id(cmd.adjustment_id, cmd.tenant_id)
            .await?
            .ok_or(InventoryError::AdjustmentNotFound(cmd.adjustment_id))?;

        adjustment.approve().map_err(InventoryError::BusinessRule)?;

        let mut stock = self
            .stock_repo
            .find_by_product_location(
                adjustment.tenant_id,
                adjustment.product_id,
                adjustment.location_id,
            )
            .await?
            .ok_or(InventoryError::StockNotFound)?;

        if adjustment.is_increase() {
            stock.add_quantity(adjustment.difference());
        } else {
            stock
                .subtract_quantity(adjustment.difference().abs())
                .map_err(InventoryError::BusinessRule)?;
        }

        self.stock_repo.update(&stock).await?;
        self.adjustment_repo.update(&adjustment).await?;
        Ok(adjustment)
    }
}
