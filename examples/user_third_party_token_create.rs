#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let third_party_client_id = "your third party client id";
    let response = client
        .user_third_party_token_create(third_party_client_id)
        .expiration_time(chrono::Utc::now())
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
