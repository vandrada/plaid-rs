#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
use plaid::request::cra_report_get::CraReportGetRequired;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let consumer_report_permissible_purpose = serde_json::json!({});
    let decision_stage = CraReportDecisionStage::Prequalification;
    let products = vec![CraReportGetRequestProduct(serde_json::json!({}))];
    let user_id = "your user id";
    let response = client
        .cra_report_get(CraReportGetRequired {
            consumer_report_permissible_purpose,
            decision_stage,
            products,
            user_id,
        })
        .report_id(serde_json::json!({}))
        .scope(CraReportScope::PlaidNetwork)
        .await
        .unwrap();
    println!("{:#?}", response);
}
