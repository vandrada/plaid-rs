#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .credit_employment_get()
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
