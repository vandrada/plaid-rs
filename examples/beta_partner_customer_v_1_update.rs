#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let end_customer_client_id = "your end customer client id";
    let response = client
        .beta_partner_customer_v1_update(end_customer_client_id)
        .bank_addendum_acceptance(PartnerEndCustomerBankAddendumAcceptance {
            customer_accepted: Some(true),
            customer_agreement_timestamp: Some(chrono::Utc::now()),
            customer_ip_address: Some("your customer ip address".to_owned()),
        })
        .legal_entity_name("your legal entity name")
        .questionnaires(PartnerEndCustomerQuestionnaires {
            cra: Some(PartnerEndCustomerCraQuestionnaire {
                is_technical_service_provider_involved: Some(true),
                is_third_party_involved: Some(true),
                purposes: Some(PartnerEndCustomerCraPurposes {
                    business_need_account_review: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    business_need_transaction: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    employment: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    extension_of_credit_or_account_review: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    insurance_underwriting: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    license_eligibility: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    risk_assessment: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    written_instruction: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                }),
            }),
        })
        .redirect_uris(&["your redirect uris"])
        .await
        .unwrap();
    println!("{:#?}", response);
}
