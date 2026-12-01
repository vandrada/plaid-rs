#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let end_time = chrono::Utc::now();
    let start_time = chrono::Utc::now();
    let response = client
        .identity_match_list(end_time, start_time)
        .count(1)
        .cursor("your cursor")
        .await
        .unwrap();
    println!("{:#?}", response);
}
