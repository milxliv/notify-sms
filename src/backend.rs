use crate::error::SmsError;
use crate::types::{SmsMessage, SmsResponse};

/// Trait for SMS backends. Implement this for each provider.
///
/// ```rust,ignore
/// let backend = TelnyxBackend::new("your-api-key");
/// let msg = SmsMessage {
///     from: "+12395551234".into(),
///     to: "+12395559876".into(),
///     text: "Your visitor John Doe has arrived at the front desk.".into(),
/// };
/// let response = backend.send(&msg).await?;
/// println!("Message {} status: {:?}", response.message_id, response.status);
/// ```
#[async_trait::async_trait]
pub trait SmsBackend: Send + Sync {
    /// Send an SMS message. Returns the provider response with message ID and status.
    async fn send(&self, message: &SmsMessage) -> Result<SmsResponse, SmsError>;

    /// Provider name (e.g. "telnyx", "twilio")
    fn provider_name(&self) -> &str;
}
