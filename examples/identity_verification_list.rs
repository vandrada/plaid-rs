#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let template_id = "your template id";
    let response = client
        .identity_verification_list(template_id)
        .client_user_id("your client user id")
        .cursor("your cursor")
        .user_id("your user id")
        .await
        .unwrap();
    println!("{:#?}", response);
}
