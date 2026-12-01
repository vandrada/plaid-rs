use serde::{Serialize, Deserialize};
/**Specifies the reason for cancelling transfer. This is required for RfP transfers, and will be ignored for other networks.

`"AC03"` - Invalid Creditor Account Number

`"AM09"` - Incorrect Amount

`"CUST"` - Requested By Customer - Cancellation requested

`"DUPL"` - Duplicate Payment

`"FRAD"` - Fraudulent Payment - Unauthorized or fraudulently induced

`"TECH"` - Technical Problem - Cancellation due to system issues

`"UPAY"` - Undue Payment - Payment was made through another channel

`"AC14"` - Invalid or Missing Creditor Account Type

`"AM06"` - Amount Too Low

`"BE05"` - Unrecognized Initiating Party

`"FOCR"` - Following Refund Request

`"MS02"` - No Specified Reason - Customer

`"MS03"` - No Specified Reason - Agent

`"RR04"` - Regulatory Reason

`"RUTA"` - Return Upon Unable To Apply*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ReasonCode {
    #[serde(rename = "AC03")]
    Ac03,
    #[serde(rename = "AM09")]
    Am09,
    #[serde(rename = "CUST")]
    Cust,
    #[serde(rename = "DUPL")]
    Dupl,
    #[serde(rename = "FRAD")]
    Frad,
    #[serde(rename = "TECH")]
    Tech,
    #[serde(rename = "UPAY")]
    Upay,
    #[serde(rename = "AC14")]
    Ac14,
    #[serde(rename = "AM06")]
    Am06,
    #[serde(rename = "BE05")]
    Be05,
    #[serde(rename = "FOCR")]
    Focr,
    #[serde(rename = "MS02")]
    Ms02,
    #[serde(rename = "MS03")]
    Ms03,
    #[serde(rename = "RR04")]
    Rr04,
    #[serde(rename = "RUTA")]
    Ruta,
}
