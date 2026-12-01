#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let user_auth = ItemImportRequestUserAuth {
        auth_token: Some("your auth token".to_owned()),
        user_id: "your user id".to_owned(),
    };
    let response = client
        .item_import(user_auth)
        .institution_id("your institution id")
        .options(ItemImportRequestOptions {
            webhook: Some("your webhook".to_owned()),
        })
        .products(vec![Products::Assets])
        .await
        .unwrap();
    println!("{:#?}", response);
}
