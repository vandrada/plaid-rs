use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{
    CraCheckReportCreateBaseReportOptions, CraCheckReportCreateCashflowInsightsOptions,
    ConsumerReportPermissiblePurpose, CraCheckReportCreateIncomeInsightsOptions,
    CraCheckReportCreateLendScoreOptions, CraCheckReportCreateNetworkInsightsOptions,
    CraCheckReportCreatePartnerInsightsOptions, Products,
};
/**You should use this struct via [`PlaidClient::cra_check_report_create`].

On request success, this will return a [`CraCheckReportCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportCreateRequest {
    pub base_report: Option<CraCheckReportCreateBaseReportOptions>,
    pub cashflow_insights: Option<CraCheckReportCreateCashflowInsightsOptions>,
    pub client_report_id: Option<String>,
    pub consumer_report_permissible_purpose: ConsumerReportPermissiblePurpose,
    pub days_requested: i64,
    pub days_required: Option<i64>,
    pub include_investments: Option<bool>,
    pub income_insights: Option<CraCheckReportCreateIncomeInsightsOptions>,
    pub lend_score: Option<CraCheckReportCreateLendScoreOptions>,
    pub network_insights: Option<CraCheckReportCreateNetworkInsightsOptions>,
    pub partner_insights: Option<CraCheckReportCreatePartnerInsightsOptions>,
    pub products: Option<Vec<Products>>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
    pub webhook: String,
}
impl FluentRequest<'_, CraCheckReportCreateRequest> {
    ///Set the value of the base_report field.
    pub fn base_report(
        mut self,
        base_report: CraCheckReportCreateBaseReportOptions,
    ) -> Self {
        self.params.base_report = Some(base_report);
        self
    }
    ///Set the value of the cashflow_insights field.
    pub fn cashflow_insights(
        mut self,
        cashflow_insights: CraCheckReportCreateCashflowInsightsOptions,
    ) -> Self {
        self.params.cashflow_insights = Some(cashflow_insights);
        self
    }
    ///Set the value of the client_report_id field.
    pub fn client_report_id(mut self, client_report_id: &str) -> Self {
        self.params.client_report_id = Some(client_report_id.to_owned());
        self
    }
    ///Set the value of the days_required field.
    pub fn days_required(mut self, days_required: i64) -> Self {
        self.params.days_required = Some(days_required);
        self
    }
    ///Set the value of the include_investments field.
    pub fn include_investments(mut self, include_investments: bool) -> Self {
        self.params.include_investments = Some(include_investments);
        self
    }
    ///Set the value of the income_insights field.
    pub fn income_insights(
        mut self,
        income_insights: CraCheckReportCreateIncomeInsightsOptions,
    ) -> Self {
        self.params.income_insights = Some(income_insights);
        self
    }
    ///Set the value of the lend_score field.
    pub fn lend_score(
        mut self,
        lend_score: CraCheckReportCreateLendScoreOptions,
    ) -> Self {
        self.params.lend_score = Some(lend_score);
        self
    }
    ///Set the value of the network_insights field.
    pub fn network_insights(
        mut self,
        network_insights: CraCheckReportCreateNetworkInsightsOptions,
    ) -> Self {
        self.params.network_insights = Some(network_insights);
        self
    }
    ///Set the value of the partner_insights field.
    pub fn partner_insights(
        mut self,
        partner_insights: CraCheckReportCreatePartnerInsightsOptions,
    ) -> Self {
        self.params.partner_insights = Some(partner_insights);
        self
    }
    ///Set the value of the products field.
    pub fn products(mut self, products: Vec<Products>) -> Self {
        self.params.products = Some(products);
        self
    }
    ///Set the value of the user_id field.
    pub fn user_id(mut self, user_id: &str) -> Self {
        self.params.user_id = Some(user_id.to_owned());
        self
    }
    ///Set the value of the user_token field.
    pub fn user_token(mut self, user_token: &str) -> Self {
        self.params.user_token = Some(user_token.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, CraCheckReportCreateRequest> {
    type Output = httpclient::InMemoryResult<crate::model::CraCheckReportCreateResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/check_report/create";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.base_report {
                r = r.json(serde_json::json!({ "base_report" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.cashflow_insights {
                r = r.json(serde_json::json!({ "cashflow_insights" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.client_report_id {
                r = r.json(serde_json::json!({ "client_report_id" : unwrapped }));
            }
            r = r
                .json(
                    serde_json::json!(
                        { "consumer_report_permissible_purpose" : self.params
                        .consumer_report_permissible_purpose }
                    ),
                );
            r = r
                .json(
                    serde_json::json!({ "days_requested" : self.params.days_requested }),
                );
            if let Some(ref unwrapped) = self.params.days_required {
                r = r.json(serde_json::json!({ "days_required" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.include_investments {
                r = r.json(serde_json::json!({ "include_investments" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.income_insights {
                r = r.json(serde_json::json!({ "income_insights" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.lend_score {
                r = r.json(serde_json::json!({ "lend_score" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.network_insights {
                r = r.json(serde_json::json!({ "network_insights" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.partner_insights {
                r = r.json(serde_json::json!({ "partner_insights" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.products {
                r = r.json(serde_json::json!({ "products" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_token {
                r = r.json(serde_json::json!({ "user_token" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "webhook" : self.params.webhook }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Refresh or create a Consumer Report

Use `/cra/check_report/create` to refresh data in an existing report. A Consumer Report will last for 24 hours before expiring; you should call any `/get` endpoints on the report before it expires. If a report expires, you can call `/cra/check_report/create` again to re-generate it and refresh the data in the report. The report is generated from all Items associated with the user, excluding [duplicate Items](https://plaid.com/docs/check/add-to-app/#duplicate-items) and Items that cannot supply data.

Each call to `/cra/check_report/create` creates a new, independent report. `/get` endpoints will retrieve the most recently created report for the requested user.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#cracheck_reportcreate>.*/
    pub fn cra_check_report_create(
        &self,
        consumer_report_permissible_purpose: ConsumerReportPermissiblePurpose,
        days_requested: i64,
        webhook: &str,
    ) -> FluentRequest<'_, CraCheckReportCreateRequest> {
        FluentRequest {
            client: self,
            params: CraCheckReportCreateRequest {
                base_report: None,
                cashflow_insights: None,
                client_report_id: None,
                consumer_report_permissible_purpose,
                days_requested,
                days_required: None,
                include_investments: None,
                income_insights: None,
                lend_score: None,
                network_insights: None,
                partner_insights: None,
                products: None,
                user_id: None,
                user_token: None,
                webhook: webhook.to_owned(),
            },
        }
    }
}
