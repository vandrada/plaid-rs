#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .cra_check_report_partner_insights_get()
        .options(CraCheckReportPartnerInsightsGetOptions {
            prism_versions: Some(PrismVersionsDeprecated {
                cashscore: Some(PrismCashScoreVersion(serde_json::json!({}))),
                detect: Some(PrismDetectVersion(serde_json::json!({}))),
                extend: Some(PrismExtendVersion(serde_json::json!({}))),
                firstdetect: Some(PrismFirstDetectVersion(serde_json::json!({}))),
                insights: Some(PrismInsightsVersion(serde_json::json!({}))),
            }),
        })
        .partner_insights(CraCheckReportPartnerInsightsGetPartnerInsights {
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
        .third_party_user_token("your third party user token")
        .user_id("your user id")
        .user_tier(CraUserTier(serde_json::json!({})))
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
