use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::backend::SmsBackend;
use crate::error::SmsError;
use crate::types::{SmsMessage, SmsResponse, SmsStatus};

const TELNYX_API_URL: &str = "https://api.telnyx.com/v2/messages";

/// Telnyx SMS backend.
///
/// Requires a Telnyx API key and optionally a messaging profile ID.
/// Get your API key at https://portal.telnyx.com/#/app/api-keys
pub struct TelnyxBackend {
    api_key: String,
    messaging_profile_id: Option<String>,
    client: Client,
}

impl TelnyxBackend {
    /// Create a new Telnyx backend with just an API key.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            messaging_profile_id: None,
            client: Client::new(),
        }
    }

    /// Create with an explicit messaging profile ID.
    /// Required if using alphanumeric sender IDs or number pools.
    pub fn with_profile(api_key: impl Into<String>, profile_id: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            messaging_profile_id: Some(profile_id.into()),
            client: Client::new(),
        }
    }
}

// — Telnyx API request/response shapes —

#[derive(Serialize)]
struct TelnyxSendRequest<'a> {
    from: &'a str,
    to: &'a str,
    text: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    messaging_profile_id: Option<&'a str>,
}

#[derive(Deserialize)]
struct TelnyxSendResponse {
    data: TelnyxMessageData,
}

#[derive(Deserialize)]
struct TelnyxMessageData {
    id: String,
    to: Vec<TelnyxRecipient>,
    #[serde(default)]
    cost: Option<TelnyxCost>,
}

#[derive(Deserialize)]
struct TelnyxRecipient {
    status: String,
}

#[derive(Deserialize)]
struct TelnyxCost {
    amount: Option<f64>,
}

#[derive(Deserialize)]
struct TelnyxErrorResponse {
    errors: Vec<TelnyxError>,
}

#[derive(Deserialize)]
struct TelnyxError {
    detail: Option<String>,
    title: Option<String>,
}

#[async_trait::async_trait]
impl SmsBackend for TelnyxBackend {
    async fn send(&self, message: &SmsMessage) -> Result<SmsResponse, SmsError> {
        // Validate E.164 format
        if !message.from.starts_with('+') || message.from.len() < 11 {
            return Err(SmsError::InvalidNumber(format!(
                "from: '{}' — must be E.164 format (+1XXXXXXXXXX)",
                message.from
            )));
        }
        if !message.to.starts_with('+') || message.to.len() < 11 {
            return Err(SmsError::InvalidNumber(format!(
                "to: '{}' — must be E.164 format (+1XXXXXXXXXX)",
                message.to
            )));
        }

        let body = TelnyxSendRequest {
            from: &message.from,
            to: &message.to,
            text: &message.text,
            messaging_profile_id: self.messaging_profile_id.as_deref(),
        };

        tracing::debug!(
            to = %message.to,
            from = %message.from,
            text_len = message.text.len(),
            "Sending SMS via Telnyx"
        );

        let resp = self
            .client
            .post(TELNYX_API_URL)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await?;

        let status_code = resp.status().as_u16();

        match status_code {
            200..=299 => {
                let telnyx_resp: TelnyxSendResponse = resp.json().await?;
                let recipient_status = telnyx_resp
                    .data
                    .to
                    .first()
                    .map(|r| r.status.as_str())
                    .unwrap_or("unknown");

                let sms_status = match recipient_status {
                    "queued" => SmsStatus::Queued,
                    "sent" => SmsStatus::Sent,
                    "delivered" => SmsStatus::Delivered,
                    _ => SmsStatus::Unknown,
                };

                let cost = telnyx_resp
                    .data
                    .cost
                    .and_then(|c| c.amount);

                tracing::info!(
                    message_id = %telnyx_resp.data.id,
                    status = ?sms_status,
                    "SMS sent via Telnyx"
                );

                Ok(SmsResponse {
                    message_id: telnyx_resp.data.id,
                    status: sms_status,
                    cost,
                    provider: "telnyx".to_string(),
                })
            }
            401 => Err(SmsError::AuthFailed),
            429 => {
                let retry = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(1);
                Err(SmsError::RateLimited {
                    retry_after_secs: retry,
                })
            }
            _ => {
                let detail = match resp.json::<TelnyxErrorResponse>().await {
                    Ok(err_resp) => err_resp
                        .errors
                        .first()
                        .and_then(|e| {
                            e.detail
                                .clone()
                                .or_else(|| e.title.clone())
                        })
                        .unwrap_or_else(|| format!("HTTP {status_code}")),
                    Err(_) => format!("HTTP {status_code}"),
                };
                Err(SmsError::Api {
                    status: status_code,
                    detail,
                })
            }
        }
    }

    fn provider_name(&self) -> &str {
        "telnyx"
    }
}
