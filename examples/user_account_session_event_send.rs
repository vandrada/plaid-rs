#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let event = UserAccountSessionEvent {
        name: "your name".to_owned(),
        outcome: Some("your outcome".to_owned()),
        timestamp: chrono::Utc::now(),
    };
    let link_session_id = "your link session id";
    let response = client
        .user_account_session_event_send(event, link_session_id)
        .cohort_id("your cohort id")
        .await
        .unwrap();
    println!("{:#?}", response);
}
