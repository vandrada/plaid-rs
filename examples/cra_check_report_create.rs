#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let consumer_report_permissible_purpose = ConsumerReportPermissiblePurpose::AccountReviewCredit;
    let days_requested = 1;
    let webhook = "your webhook";
    let response = client
        .cra_check_report_create(
            consumer_report_permissible_purpose,
            days_requested,
            webhook,
        )
        .base_report(CraCheckReportCreateBaseReportOptions {
            base_report_version: Some(BaseReportVersion(serde_json::json!({}))),
            client_report_id: Some("your client report id".to_owned()),
            exclude_transactions: Some(true),
            gse_options: Some(CraCheckReportGseOptions {
                report_types: vec![GseReportType::Voa],
            }),
            home_lending_report_options: Some(CraCheckReportHomeLendingReportOptions {
                employment_refresh_options: Some(CraCheckReportCreateEmploymentRefreshOptions {
                    days_requested: 1,
                }),
                reports_requested: vec![CraCheckReportVerificationGetReportType::Voa],
            }),
            require_identity: Some(true),
        })
        .cashflow_insights(CraCheckReportCreateCashflowInsightsOptions {
            attributes_version: Some(CashflowAttributesVersion::V10),
        })
        .client_report_id("your client report id")
        .days_required(1)
        .include_investments(true)
        .income_insights(CraCheckReportCreateIncomeInsightsOptions {
            income_insights_filter: Some(IncomeInsightsFilter {
                excluded_categories: Some(vec!["your excluded categories".to_owned()]),
                included_categories: vec!["your included categories".to_owned()],
            }),
            income_insights_version: Some(IncomeInsightsVersion::Ii2),
        })
        .lend_score(CraCheckReportCreateLendScoreOptions {
            lend_score_version: Some(PlaidLendScoreVersion::V20),
        })
        .network_insights(CraCheckReportCreateNetworkInsightsOptions {
            network_insights_version: Some(NetworkInsightsVersion::Ni1),
        })
        .partner_insights(CraCheckReportCreatePartnerInsightsOptions {
            fico: Some(CraPartnerInsightsFicoInput {
                fico_lender_id: "your fico lender id".to_owned(),
                lender_application_id: "your lender application id".to_owned(),
                ultrafico_score_requests: vec![
                    CraPartnerInsightsUltraFicoScoreRequest { base_fico_score :
                    CraPartnerInsightsBaseFicoScore { base_fico_score_version :
                    CraPartnerInsightsBaseFicoScoreVersion::CraPartnerInsightsBaseFicoScoreVersion8,
                    bureau : CraPartnerInsightsBureau::Equifax,
                    did_inquiries_adversely_affect_score : Some(true), reason_code1 :
                    Some("your reason code 1".to_owned()), reason_code2 :
                    Some("your reason code 2".to_owned()), reason_code3 :
                    Some("your reason code 3".to_owned()), reason_code4 :
                    Some("your reason code 4".to_owned()), reason_codes :
                    Some(vec!["your reason codes".to_owned()]), score : 1 },
                    fico_scoring_request_id : Some("your fico scoring request id"
                    .to_owned()), request_correlation_id :
                    Some("your request correlation id".to_owned()),
                    ultrafico_score_version :
                    CraPartnerInsightsUltraFicoScoreVersion::CraPartnerInsightsUltraFicoScoreVersion10
                    }
                ],
            }),
            prism_versions: Some(PrismVersions {
                cashscore: Some(PrismCashScoreVersion(serde_json::json!({}))),
                detect: Some(PrismDetectVersion(serde_json::json!({}))),
                extend: Some(PrismExtendVersion(serde_json::json!({}))),
                firstdetect: Some(PrismFirstDetectVersion(serde_json::json!({}))),
                insights: Some(PrismInsightsVersion(serde_json::json!({}))),
            }),
        })
        .products(vec![Products::Assets])
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
