//! # notify-sms
//!
//! Trait-based SMS backend for CBAL notification layer. Telnyx-first, backend-swappable.
//!
//! ## Usage
//!
//! ```rust,ignore
//! use notify_sms::{SmsBackend, SmsMessage, TelnyxBackend};
//!
//! let backend = TelnyxBackend::new("your-telnyx-api-key");
//!
//! let msg = SmsMessage {
//!     from: "+12395551234".into(),
//!     to: "+12395559876".into(),
//!     text: "Your visitor John Doe has arrived at the front desk.".into(),
//! };
//!
//! let response = backend.send(&msg).await?;
//! println!("Sent: {} ({})", response.message_id, response.provider);
//! ```
//!
//! ## Webhook parsing
//!
//! ```rust,ignore
//! use notify_sms::webhook::parse_telnyx_webhook;
//!
//! let event = parse_telnyx_webhook(&body)?;
//! match event.status {
//!     SmsStatus::Delivered => println!("Message delivered!"),
//!     SmsStatus::DeliveryFailed => eprintln!("Delivery failed"),
//!     _ => {}
//! }
//! ```

pub mod backend;
pub mod error;
pub mod telnyx;
pub mod types;
pub mod webhook;

// Re-export primary API at crate root
pub use backend::SmsBackend;
pub use error::SmsError;
pub use telnyx::TelnyxBackend;
pub use types::{SmsMessage, SmsResponse, SmsStatus, SmsWebhookEvent};
