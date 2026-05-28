use serde::Deserialize;

use crate::types::{SmsStatus, SmsWebhookEvent};

/// Parse a raw Telnyx webhook JSON body into an SmsWebhookEvent.
///
/// Handles both delivery status updates (message.sent, message.finalized)
/// and inbound messages (message.received).
pub fn parse_telnyx_webhook(body: &str) -> Result<SmsWebhookEvent, serde_json::Error> {
    let raw: TelnyxWebhookEnvelope = serde_json::from_str(body)?;
    let payload = &raw.data.payload;

    let status = match raw.data.event_type.as_str() {
        "message.received" => SmsStatus::Delivered,
        "message.sent" => SmsStatus::Sent,
        "message.finalized" => {
            let recipient_status = payload
                .to
                .first()
                .map(|r| r.status.as_str())
                .unwrap_or("unknown");
            match recipient_status {
                "delivered" => SmsStatus::Delivered,
                "delivery_failed" => SmsStatus::DeliveryFailed,
                "delivery_unconfirmed" => SmsStatus::DeliveryUnconfirmed,
                "sent" => SmsStatus::Sent,
                _ => SmsStatus::Unknown,
            }
        }
        _ => SmsStatus::Unknown,
    };

    let from = payload
        .from
        .phone_number
        .clone()
        .unwrap_or_default();

    let to = payload
        .to
        .first()
        .and_then(|r| r.phone_number.clone())
        .unwrap_or_default();

    Ok(SmsWebhookEvent {
        message_id: payload.id.clone(),
        event_type: raw.data.event_type,
        status,
        from,
        to,
        text: payload.text.clone(),
        occurred_at: raw.data.occurred_at.clone(),
    })
}

// — Internal Telnyx webhook shapes —

#[derive(Deserialize)]
struct TelnyxWebhookEnvelope {
    data: TelnyxWebhookData,
}

#[derive(Deserialize)]
struct TelnyxWebhookData {
    event_type: String,
    occurred_at: Option<String>,
    payload: TelnyxWebhookPayload,
}

#[derive(Deserialize)]
struct TelnyxWebhookPayload {
    id: String,
    from: TelnyxPhoneField,
    to: Vec<TelnyxRecipientField>,
    text: Option<String>,
}

#[derive(Deserialize)]
struct TelnyxPhoneField {
    phone_number: Option<String>,
}

#[derive(Deserialize)]
struct TelnyxRecipientField {
    phone_number: Option<String>,
    status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_delivery_webhook() {
        let body = r#"{
            "data": {
                "event_type": "message.finalized",
                "id": "evt-123",
                "occurred_at": "2026-05-28T12:00:00.000Z",
                "payload": {
                    "id": "msg-456",
                    "record_type": "message",
                    "direction": "outbound",
                    "type": "SMS",
                    "from": { "phone_number": "+12395551234" },
                    "to": [{ "phone_number": "+12395559876", "status": "delivered" }],
                    "text": "Your visitor has arrived."
                },
                "record_type": "event"
            }
        }"#;

        let event = parse_telnyx_webhook(body).expect("should parse webhook");
        assert_eq!(event.message_id, "msg-456");
        assert_eq!(event.status, SmsStatus::Delivered);
        assert_eq!(event.from, "+12395551234");
        assert_eq!(event.to, "+12395559876");
    }

    #[test]
    fn parse_inbound_message() {
        let body = r#"{
            "data": {
                "event_type": "message.received",
                "id": "evt-789",
                "occurred_at": "2026-05-28T12:05:00.000Z",
                "payload": {
                    "id": "msg-012",
                    "record_type": "message",
                    "direction": "inbound",
                    "type": "SMS",
                    "from": { "phone_number": "+12395559876" },
                    "to": [{ "phone_number": "+12395551234", "status": "delivered" }],
                    "text": "I'm here for the 2pm meeting"
                },
                "record_type": "event"
            }
        }"#;

        let event = parse_telnyx_webhook(body).expect("should parse inbound");
        assert_eq!(event.event_type, "message.received");
        assert_eq!(event.text.as_deref(), Some("I'm here for the 2pm meeting"));
    }
}
