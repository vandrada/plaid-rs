#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let event_id = "your event id";
    let response = client.protect_event_get(event_id).await.unwrap();
    println!("{:#?}", response);
}
