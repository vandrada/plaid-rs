use serde::{Serialize, Deserialize};
use super::{
    CashflowReportMonthlySummaryAverageDailyEndingBalance,
    CashflowReportMonthlySummaryAverageDailyInflowAmount,
    CashflowReportMonthlySummaryAverageDailyNetCashflowAmount,
    CashflowReportMonthlySummaryAverageDailyOutflowAmount,
    CashflowReportMonthlySummaryEndingBalance,
    CashflowReportMonthlySummaryStartingBalance,
    CashflowReportMonthlySummaryTotalLoanPayment,
    CashflowReportMonthlySummaryTotalPayroll, CashflowReportMonthlySummaryTotalRevenue,
    CashflowReportMonthlySummaryTotalVariableExpense,
};
///Monthly summary statistics derived from transaction-level data.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashflowReportMonthlySummary {
    ///Calendar-day average of the ending balance.
    pub average_daily_ending_balance: CashflowReportMonthlySummaryAverageDailyEndingBalance,
    ///The average daily sum of inflow transactions, calculated over the month. Always represented as a positive monetary amount.
    pub average_daily_inflow_amount: CashflowReportMonthlySummaryAverageDailyInflowAmount,
    ///The average count of the number of daily inflow transactions. Rounded to 2 decimal places.
    pub average_daily_inflow_transaction_count: f64,
    ///The average daily net cash flow amount, calculated as total daily inflows less total daily outflows.
    pub average_daily_net_cashflow_amount: CashflowReportMonthlySummaryAverageDailyNetCashflowAmount,
    ///The average daily sum of outflow transactions, calculated over the month. Always represented as a positive monetary amount.
    pub average_daily_outflow_amount: CashflowReportMonthlySummaryAverageDailyOutflowAmount,
    ///The average count of the number of daily outflow transactions. Rounded to 2 decimal places.
    pub average_daily_outflow_transaction_count: f64,
    /**The end date of the period included in this monthly summary.

This date will be the last day of the month, unless the month being covered is a partial month because it is the last month included in the summary and the date range being requested does not end with the last day of the month.

The date will be returned in an ISO 8601 format (YYYY-MM-DD).*/
    pub end_date: chrono::NaiveDate,
    ///The ending balance of the month. This will be the same as the starting balance of the next month. This field will not be available for the last monthly summary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ending_balance: Option<CashflowReportMonthlySummaryEndingBalance>,
    ///The number of days with a negative daily average ending balance. The daily average is calculated across all valid accounts. Values will be in the range [0, 31].
    pub negative_ending_balance_day_count: i64,
    ///The total number of all NSF transactions during this month.
    pub nsf_transaction_count: i64,
    ///The total number of all overdraft transactions during this month.
    pub overdraft_transaction_count: i64,
    /**The start date of the period covered in this monthly summary.

This date will be the first day of the month, unless the month being covered is a partial month because it is the first month included in the summary and the date range being requested does not begin with the first day of the month.

The date will be returned in an ISO 8601 format (YYYY-MM-DD).*/
    pub start_date: chrono::NaiveDate,
    ///The starting balance of the month. This will be the same as the ending balance of the previous month. This field will not be available for the first monthly summary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starting_balance: Option<CashflowReportMonthlySummaryStartingBalance>,
    ///The total amount of all loan payment transactions during this month.
    pub total_loan_payment: CashflowReportMonthlySummaryTotalLoanPayment,
    ///The total amount of all payroll transactions during this month.
    pub total_payroll: CashflowReportMonthlySummaryTotalPayroll,
    ///The total amount of all revenue transactions during this month.
    pub total_revenue: CashflowReportMonthlySummaryTotalRevenue,
    ///The total amount of all variable expense transactions during this month.
    pub total_variable_expense: CashflowReportMonthlySummaryTotalVariableExpense,
}
impl std::fmt::Display for CashflowReportMonthlySummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
