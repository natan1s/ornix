use async_trait::async_trait;
use super::{JobResult, Job};

/// Email sending job (placeholder).
///
/// In production, this would integrate with an email service
/// (e.g., AWS SES, SendGrid, or an SMTP server).
pub struct EmailJob;

#[async_trait]
impl Job for EmailJob {
    fn name(&self) -> &str {
        "email.send"
    }

    async fn execute(&self, payload: &[u8]) -> JobResult {
        tracing::info!(
            payload_size = payload.len(),
            "email job executed (stub)"
        );

        // TODO: Implement email sending:
        // 1. Deserialize the email payload (to, subject, body, etc.).
        // 2. Render the email template.
        // 3. Send via the configured email service.
        // 4. Return Ok or Retry on failure.

        JobResult::Ok
    }
}
