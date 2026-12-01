#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let user_id = "your user id";
    let response = client
        .user_identity_remove(user_id)
        .plaid_new_user_api_enabled(true)
        .await
        .unwrap();
    println!("{:#?}", response);
}
