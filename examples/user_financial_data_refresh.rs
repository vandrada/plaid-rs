#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let user_id = "your user id";
    let response = client.user_financial_data_refresh(user_id).await.unwrap();
    println!("{:#?}", response);
}
