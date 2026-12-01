use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{
    PartnerEndCustomerBankAddendumAcceptance, PartnerEndCustomerQuestionnaires,
};
/**You should use this struct via [`PlaidClient::beta_partner_customer_v1_update`].

On request success, this will return a [`BetaPartnerCustomerV1UpdateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaPartnerCustomerV1UpdateRequest {
    pub bank_addendum_acceptance: Option<PartnerEndCustomerBankAddendumAcceptance>,
    pub end_customer_client_id: String,
    pub legal_entity_name: Option<String>,
    pub questionnaires: Option<PartnerEndCustomerQuestionnaires>,
    pub redirect_uris: Option<Vec<String>>,
}
impl FluentRequest<'_, BetaPartnerCustomerV1UpdateRequest> {
    ///Set the value of the bank_addendum_acceptance field.
    pub fn bank_addendum_acceptance(
        mut self,
        bank_addendum_acceptance: PartnerEndCustomerBankAddendumAcceptance,
    ) -> Self {
        self.params.bank_addendum_acceptance = Some(bank_addendum_acceptance);
        self
    }
    ///Set the value of the legal_entity_name field.
    pub fn legal_entity_name(mut self, legal_entity_name: &str) -> Self {
        self.params.legal_entity_name = Some(legal_entity_name.to_owned());
        self
    }
    ///Set the value of the questionnaires field.
    pub fn questionnaires(
        mut self,
        questionnaires: PartnerEndCustomerQuestionnaires,
    ) -> Self {
        self.params.questionnaires = Some(questionnaires);
        self
    }
    ///Set the value of the redirect_uris field.
    pub fn redirect_uris(
        mut self,
        redirect_uris: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Self {
        self.params.redirect_uris = Some(
            redirect_uris.into_iter().map(|s| s.as_ref().to_owned()).collect(),
        );
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, BetaPartnerCustomerV1UpdateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::BetaPartnerCustomerV1UpdateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/partner/customer/v1/update";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.bank_addendum_acceptance {
                r = r
                    .json(serde_json::json!({ "bank_addendum_acceptance" : unwrapped }));
            }
            r = r
                .json(
                    serde_json::json!(
                        { "end_customer_client_id" : self.params.end_customer_client_id }
                    ),
                );
            if let Some(ref unwrapped) = self.params.legal_entity_name {
                r = r.json(serde_json::json!({ "legal_entity_name" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.questionnaires {
                r = r.json(serde_json::json!({ "questionnaires" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.redirect_uris {
                r = r.json(serde_json::json!({ "redirect_uris" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Updates an existing end customer.

The `/beta/partner/customer/v1/update` endpoint updates an existing end customer record.

See endpoint docs at <https://plaid.com/docs/api/partner/#partnercustomercreate>.*/
    pub fn beta_partner_customer_v1_update(
        &self,
        end_customer_client_id: &str,
    ) -> FluentRequest<'_, BetaPartnerCustomerV1UpdateRequest> {
        FluentRequest {
            client: self,
            params: BetaPartnerCustomerV1UpdateRequest {
                bank_addendum_acceptance: None,
                end_customer_client_id: end_customer_client_id.to_owned(),
                legal_entity_name: None,
                questionnaires: None,
                redirect_uris: None,
            },
        }
    }
}
