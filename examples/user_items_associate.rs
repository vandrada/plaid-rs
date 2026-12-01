#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let item_ids = &["your item ids"];
    let user_id = "your user id";
    let response = client.user_items_associate(item_ids, user_id).await.unwrap();
    println!("{:#?}", response);
}
