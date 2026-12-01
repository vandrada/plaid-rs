#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let item_ids = &["your item ids"];
    let response = client
        .user_items_remove(item_ids)
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
