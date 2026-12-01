#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let access_token = "your access token";
    let application_id = "your application id";
    let response = client
        .sandbox_item_application_seed(access_token, application_id)
        .await
        .unwrap();
    println!("{:#?}", response);
}
