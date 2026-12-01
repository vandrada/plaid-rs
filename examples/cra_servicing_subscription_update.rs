#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let subscription_id = "your subscription id";
    let response = client
        .cra_servicing_subscription_update(subscription_id)
        .products(vec![CraSubscriptionProductConfig(serde_json::json!({}))])
        .reset_fields(
            CraServicingSubscriptionUpdateRequestResettableFieldList(
                vec![CraServicingSubscriptionUpdateRequestResettableField::Webhook],
            ),
        )
        .webhook("your webhook")
        .await
        .unwrap();
    println!("{:#?}", response);
}
