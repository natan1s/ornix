use crate::application::commands::*;
use crate::domain::*;
use crate::infrastructure::repositories::*;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum SalesError {
    #[error("Customer not found: {0}")]
    CustomerNotFound(Uuid),
    #[error("Quotation not found: {0}")]
    QuotationNotFound(Uuid),
    #[error("Order not found: {0}")]
    OrderNotFound(Uuid),
    #[error("Invoice not found: {0}")]
    InvoiceNotFound(Uuid),
    #[error("Payment not found: {0}")]
    PaymentNotFound(Uuid),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Business rule violation: {0}")]
    BusinessRule(String),
    #[error("Database error: {0}")]
    Database(String),
}

pub type SalesResult<T> = Result<T, SalesError>;

#[derive(Clone)]
pub struct SalesService {
    customer_repo: CustomerRepository,
    quotation_repo: QuotationRepository,
    order_repo: SalesOrderRepository,
    invoice_repo: InvoiceRepository,
    payment_repo: PaymentRepository,
}

impl SalesService {
    pub fn new(
        customer_repo: CustomerRepository,
        quotation_repo: QuotationRepository,
        order_repo: SalesOrderRepository,
        invoice_repo: InvoiceRepository,
        payment_repo: PaymentRepository,
    ) -> Self {
        Self { customer_repo, quotation_repo, order_repo, invoice_repo, payment_repo }
    }

    pub async fn create_customer(&self, cmd: CreateCustomerCommand) -> SalesResult<Customer> {
        let mut customer = Customer::new(cmd.tenant_id, cmd.name, cmd.code);
        if let Some(email) = cmd.email {
            customer = customer.with_email(email);
        }
        if let Some(phone) = cmd.phone {
            customer = customer.with_phone(phone);
        }
        if let Some(address) = cmd.address {
            customer = customer.with_address(address);
        }
        if let Some(limit) = cmd.credit_limit {
            customer = customer.with_credit_limit(limit);
        }
        if let Some(terms) = cmd.payment_terms {
            customer = customer.with_payment_terms(terms);
        }
        self.customer_repo.create(&customer).await?;
        Ok(customer)
    }

    pub async fn create_quotation(&self, cmd: CreateQuotationCommand) -> SalesResult<Quotation> {
        let mut quotation = Quotation::new(
            cmd.tenant_id,
            cmd.customer_id,
            cmd.quotation_date,
            cmd.valid_until,
            cmd.currency,
        );
        for line_cmd in cmd.lines {
            let line = QuotationLine::new(
                quotation.id,
                line_cmd.product_id,
                line_cmd.description,
                line_cmd.quantity,
                line_cmd.unit_price,
                line_cmd.discount,
            );
            quotation.add_line(line);
        }
        self.quotation_repo.create(&quotation).await?;
        Ok(quotation)
    }

    pub async fn send_quotation(&self, cmd: SendQuotationCommand) -> SalesResult<Quotation> {
        let mut quotation = self
            .quotation_repo
            .find_by_id(cmd.quotation_id, cmd.tenant_id)
            .await?
            .ok_or(SalesError::QuotationNotFound(cmd.quotation_id))?;
        quotation.send().map_err(SalesError::BusinessRule)?;
        self.quotation_repo.update(&quotation).await?;
        Ok(quotation)
    }

    pub async fn create_sales_order(
        &self,
        cmd: CreateSalesOrderCommand,
    ) -> SalesResult<SalesOrder> {
        let mut order =
            SalesOrder::new(cmd.tenant_id, cmd.customer_id, cmd.order_date, cmd.currency);
        order.delivery_date = cmd.delivery_date;
        for line_cmd in cmd.lines {
            let line = SalesOrderLine::new(
                order.id,
                line_cmd.product_id,
                line_cmd.description,
                line_cmd.quantity,
                line_cmd.unit_price,
                line_cmd.discount,
            );
            order.add_line(line);
        }
        self.order_repo.create(&order).await?;
        Ok(order)
    }

    pub async fn confirm_order(&self, cmd: ConfirmSalesOrderCommand) -> SalesResult<SalesOrder> {
        let mut order = self
            .order_repo
            .find_by_id(cmd.order_id, cmd.tenant_id)
            .await?
            .ok_or(SalesError::OrderNotFound(cmd.order_id))?;
        order.confirm().map_err(SalesError::BusinessRule)?;
        self.order_repo.update(&order).await?;
        Ok(order)
    }

    pub async fn create_invoice(&self, cmd: CreateInvoiceCommand) -> SalesResult<Invoice> {
        let mut invoice = Invoice::new(
            cmd.tenant_id,
            cmd.customer_id,
            cmd.order_id,
            cmd.invoice_date,
            cmd.due_date,
            cmd.currency,
        );
        for line_cmd in cmd.lines {
            let line = InvoiceLine::new(
                invoice.id,
                line_cmd.product_id,
                line_cmd.description,
                line_cmd.quantity,
                line_cmd.unit_price,
                line_cmd.discount,
                line_cmd.tax_rate,
            );
            invoice.add_line(line);
        }
        self.invoice_repo.create(&invoice).await?;
        Ok(invoice)
    }

    pub async fn create_payment(&self, cmd: CreatePaymentCommand) -> SalesResult<Payment> {
        let mut payment = Payment::new(
            cmd.tenant_id,
            cmd.invoice_id,
            cmd.amount,
            cmd.payment_date,
            cmd.payment_method,
        );
        if let Some(reference) = cmd.reference {
            payment = payment.with_reference(reference);
        }
        payment.complete().map_err(SalesError::BusinessRule)?;
        self.payment_repo.create(&payment).await?;
        Ok(payment)
    }
}
