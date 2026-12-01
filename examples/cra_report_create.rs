#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
use plaid::request::cra_report_create::CraReportCreateRequired;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let consumer_report_permissible_purpose = serde_json::json!({});
    let decision_stage = CraReportDecisionStage::Prequalification;
    let products = vec![CraReportProduct(serde_json::json!({}))];
    let scope = serde_json::json!({});
    let user_id = "your user id";
    let response = client
        .cra_report_create(CraReportCreateRequired {
            consumer_report_permissible_purpose,
            decision_stage,
            products,
            scope,
            user_id,
        })
        .client_report_id("your client report id")
        .days_requested(1)
        .days_required(1)
        .include_identity_match(true)
        .include_investments(true)
        .webhook("your webhook")
        .await
        .unwrap();
    println!("{:#?}", response);
}
