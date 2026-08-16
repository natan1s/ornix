use crate::application::commands::*;
use crate::domain::*;
use crate::infrastructure::repositories::*;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum PurchasingError {
    #[error("Supplier not found: {0}")]
    SupplierNotFound(Uuid),
    #[error("Purchase order not found: {0}")]
    PurchaseOrderNotFound(Uuid),
    #[error("Goods receipt not found: {0}")]
    GoodsReceiptNotFound(Uuid),
    #[error("Purchase invoice not found: {0}")]
    PurchaseInvoiceNotFound(Uuid),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Business rule violation: {0}")]
    BusinessRule(String),
    #[error("Database error: {0}")]
    Database(String),
}

pub type PurchasingResult<T> = Result<T, PurchasingError>;

#[derive(Clone)]
pub struct PurchasingService {
    supplier_repo: SupplierRepository,
    purchase_order_repo: PurchaseOrderRepository,
    goods_receipt_repo: GoodsReceiptRepository,
    purchase_invoice_repo: PurchaseInvoiceRepository,
}

impl PurchasingService {
    pub fn new(
        supplier_repo: SupplierRepository,
        purchase_order_repo: PurchaseOrderRepository,
        goods_receipt_repo: GoodsReceiptRepository,
        purchase_invoice_repo: PurchaseInvoiceRepository,
    ) -> Self {
        Self { supplier_repo, purchase_order_repo, goods_receipt_repo, purchase_invoice_repo }
    }

    pub async fn create_supplier(&self, cmd: CreateSupplierCommand) -> PurchasingResult<Supplier> {
        let mut supplier = Supplier::new(cmd.tenant_id, cmd.name, cmd.code);
        if let Some(email) = cmd.email {
            supplier = supplier.with_email(email);
        }
        if let Some(phone) = cmd.phone {
            supplier = supplier.with_phone(phone);
        }
        if let Some(address) = cmd.address {
            supplier = supplier.with_address(address);
        }
        if let Some(terms) = cmd.payment_terms {
            supplier = supplier.with_payment_terms(terms);
        }
        if let Some(lead_time) = cmd.lead_time_days {
            supplier = supplier.with_lead_time(lead_time);
        }
        self.supplier_repo.create(&supplier).await?;
        Ok(supplier)
    }

    pub async fn create_purchase_order(
        &self,
        cmd: CreatePurchaseOrderCommand,
    ) -> PurchasingResult<PurchaseOrder> {
        let mut order =
            PurchaseOrder::new(cmd.tenant_id, cmd.supplier_id, cmd.order_date, cmd.currency);
        order.expected_delivery_date = cmd.expected_delivery_date;
        for line_cmd in cmd.lines {
            let line = PurchaseOrderLine::new(
                order.id,
                line_cmd.product_id,
                line_cmd.description,
                line_cmd.quantity,
                line_cmd.unit_price,
                line_cmd.discount,
            );
            order.add_line(line);
        }
        self.purchase_order_repo.create(&order).await?;
        Ok(order)
    }

    pub async fn submit_purchase_order(
        &self,
        cmd: SubmitPurchaseOrderCommand,
    ) -> PurchasingResult<PurchaseOrder> {
        let mut order = self
            .purchase_order_repo
            .find_by_id(cmd.order_id, cmd.tenant_id)
            .await?
            .ok_or(PurchasingError::PurchaseOrderNotFound(cmd.order_id))?;
        order.submit().map_err(PurchasingError::BusinessRule)?;
        self.purchase_order_repo.update(&order).await?;
        Ok(order)
    }

    pub async fn approve_purchase_order(
        &self,
        cmd: ApprovePurchaseOrderCommand,
    ) -> PurchasingResult<PurchaseOrder> {
        let mut order = self
            .purchase_order_repo
            .find_by_id(cmd.order_id, cmd.tenant_id)
            .await?
            .ok_or(PurchasingError::PurchaseOrderNotFound(cmd.order_id))?;
        order.approve().map_err(PurchasingError::BusinessRule)?;
        self.purchase_order_repo.update(&order).await?;
        Ok(order)
    }

    pub async fn create_goods_receipt(
        &self,
        cmd: CreateGoodsReceiptCommand,
    ) -> PurchasingResult<GoodsReceipt> {
        let mut receipt =
            GoodsReceipt::new(cmd.tenant_id, cmd.purchase_order_id, cmd.received_date);
        for line_cmd in cmd.lines {
            let line = GoodsReceiptLine::new(
                receipt.id,
                line_cmd.purchase_order_line_id,
                line_cmd.product_id,
                line_cmd.description,
                line_cmd.quantity_ordered,
                line_cmd.quantity_received,
            );
            receipt.add_line(line);
        }
        self.goods_receipt_repo.create(&receipt).await?;
        Ok(receipt)
    }

    pub async fn create_purchase_invoice(
        &self,
        cmd: CreatePurchaseInvoiceCommand,
    ) -> PurchasingResult<PurchaseInvoice> {
        let mut invoice = PurchaseInvoice::new(
            cmd.tenant_id,
            cmd.supplier_id,
            cmd.purchase_order_id,
            cmd.invoice_date,
            cmd.due_date,
        );
        invoice.set_totals(cmd.subtotal, cmd.tax_amount);
        self.purchase_invoice_repo.create(&invoice).await?;
        Ok(invoice)
    }

    pub async fn approve_purchase_invoice(
        &self,
        cmd: ApprovePurchaseInvoiceCommand,
    ) -> PurchasingResult<PurchaseInvoice> {
        let mut invoice = self
            .purchase_invoice_repo
            .find_by_id(cmd.invoice_id, cmd.tenant_id)
            .await?
            .ok_or(PurchasingError::PurchaseInvoiceNotFound(cmd.invoice_id))?;
        invoice.approve().map_err(PurchasingError::BusinessRule)?;
        self.purchase_invoice_repo.update(&invoice).await?;
        Ok(invoice)
    }
}
