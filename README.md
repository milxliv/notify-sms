# notify-sms

Trait-based SMS crate for CBAL notification layer. Telnyx as the first backend, designed for easy swapping.

## Architecture

```
┌─────────────────────────────┐
│       SmsBackend trait      │
│  send(&SmsMessage)          │
│  -> Result<SmsResponse>     │
└──────────┬──────────────────┘
           │
    ┌──────┴──────┐
    │ TelnyxBack  │  (future: TwilioBackend, etc.)
    │  end        │
    └──────┬──────┘
           │
    POST https://api.telnyx.com/v2/messages
```

## Usage

```rust
use notify_sms::{SmsBackend, SmsMessage, TelnyxBackend};

let backend = TelnyxBackend::new("your-api-key");

let msg = SmsMessage {
    from: "+12395551234".into(),
    to: "+12395559876".into(),
    text: "Your visitor has arrived at the front desk.".into(),
};

let resp = backend.send(&msg).await?;
println!("{} -> {:?}", resp.message_id, resp.status);
```

## Webhook parsing

Parse Telnyx delivery status and inbound message webhooks:

```rust
use notify_sms::webhook::parse_telnyx_webhook;

let event = parse_telnyx_webhook(&request_body)?;
// event.status: Delivered, DeliveryFailed, etc.
// event.text: inbound message content (if received)
```

## Telnyx setup

1. Create account at [telnyx.com](https://telnyx.com/sign-up)
2. Get API key at [portal.telnyx.com](https://portal.telnyx.com/#/app/api-keys)
3. Purchase or port a number
4. Create a Messaging Profile and assign the number
5. Set webhook URL on the Messaging Profile for delivery events

## Consumers

- **GateKeeper** — visitor arrival SMS to host
- **community-kiosk** — parking pass notifications
- **CTP products** — general notification layer

## Build

```sh
cargo build
cargo test
```

## License

MIT — CBAL LLC
