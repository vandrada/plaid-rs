#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .cra_check_report_income_insights_get()
        .consumer_report_permissible_purpose(
            CraCheckReportPermissiblePurpose::AccountReviewCredit,
        )
        .options(CraCheckReportIncomeInsightsGetOptions {
            income_insights_filter: Some(IncomeInsightsFilter {
                excluded_categories: Some(vec!["your excluded categories".to_owned()]),
                included_categories: vec!["your included categories".to_owned()],
            }),
            income_insights_version: Some(IncomeInsightsVersion::Ii2),
        })
        .report_id("your report id")
        .third_party_user_token("your third party user token")
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
