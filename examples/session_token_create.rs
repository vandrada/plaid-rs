#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let template_id = "your template id";
    let response = client
        .session_token_create(template_id)
        .android_package_name("your android package name")
        .redirect_uri("your redirect uri")
        .user(SessionTokenCreateRequestUser {
            client_user_id: "your client user id".to_owned(),
            user_id: Some(serde_json::json!({})),
        })
        .user_id("your user id")
        .webhook("your webhook")
        .await
        .unwrap();
    println!("{:#?}", response);
}
