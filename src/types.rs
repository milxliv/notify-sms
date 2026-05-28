use serde::{Deserialize, Serialize};

/// An outbound SMS message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmsMessage {
    /// E.164 sender number (e.g. "+12395551234")
    pub from: String,
    /// E.164 destination number
    pub to: String,
    /// Message body (max 1600 chars, auto-concatenated)
    pub text: String,
}

/// Response from the SMS backend after a send attempt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmsResponse {
    /// Provider-assigned message ID for tracking
    pub message_id: String,
    /// Initial status (typically "queued" or "sent")
    pub status: SmsStatus,
    /// Cost in USD (if reported by provider)
    pub cost: Option<f64>,
    /// Provider name (e.g. "telnyx")
    pub provider: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SmsStatus {
    Queued,
    Sent,
    Delivered,
    DeliveryFailed,
    DeliveryUnconfirmed,
    Unknown,
}

/// Inbound webhook event from the provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmsWebhookEvent {
    pub message_id: String,
    pub event_type: String,
    pub status: SmsStatus,
    pub from: String,
    pub to: String,
    /// Message text (present on inbound messages)
    pub text: Option<String>,
    pub occurred_at: Option<String>,
}
