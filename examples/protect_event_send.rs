#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .protect_event_send()
        .device_session_id("your device session id")
        .event(ProtectEvent {
            app_visit: Some(std::collections::HashMap::new()),
            device_session_id: Some("your device session id".to_owned()),
            timestamp: chrono::Utc::now(),
            user_sign_in: Some(std::collections::HashMap::new()),
            user_sign_up: Some(std::collections::HashMap::new()),
        })
        .request_trust_index(true)
        .timestamp(chrono::Utc::now())
        .await
        .unwrap();
    println!("{:#?}", response);
}
