#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .beta_webhook_events_list()
        .count(1)
        .cursor("your cursor")
        .delivery_statuses(vec![WebhookEventDeliveryStatus::Pending])
        .item_ids(&["your item ids"])
        .start_time(chrono::Utc::now())
        .webhook_codes(&["your webhook codes"])
        .webhook_types(&["your webhook types"])
        .await
        .unwrap();
    println!("{:#?}", response);
}
