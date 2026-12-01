#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let products = vec![CraSubscriptionProductConfig(serde_json::json!({}))];
    let scope = CraReportScope::PlaidNetwork;
    let user_id = "your user id";
    let response = client
        .cra_servicing_subscription_create(products, scope, user_id)
        .cadence(CraSubscriptionCadence(serde_json::json!({})))
        .webhook("your webhook")
        .await
        .unwrap();
    println!("{:#?}", response);
}
