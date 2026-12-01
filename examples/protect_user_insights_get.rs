#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .protect_user_insights_get()
        .client_user_id("your client user id")
        .user_id("your user id")
        .await
        .unwrap();
    println!("{:#?}", response);
}
