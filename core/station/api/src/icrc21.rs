//! Types of the ICRC-21 canister call consent message standard and of the ICRC-10 supported
//! standards endpoint.
//!
//! See https://github.com/dfinity/ICRC/blob/main/ICRCs/ICRC-21/ICRC-21.md and
//! https://github.com/dfinity/ICRC/blob/main/ICRCs/ICRC-10/ICRC-10.md
use candid::{CandidType, Deserialize, Nat};

/// The metadata of a consent message.
#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc21ConsentMessageMetadata {
    /// BCP-47 language tag.
    pub language: String,
    /// The local timezone offset of the user in minutes from UTC.
    pub utc_offset_minutes: Option<i16>,
}

/// The type of display that presents the consent message to the user.
#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Icrc21DeviceSpec {
    /// A display able to render Markdown, with line wrapping and pagination.
    GenericDisplay,
    /// A display able to show a list of fields, each with a title and plain text content.
    FieldsDisplay,
}

/// The preferences of the user for the consent message.
#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc21ConsentMessageSpec {
    pub metadata: Icrc21ConsentMessageMetadata,
    pub device_spec: Option<Icrc21DeviceSpec>,
}

/// The canister call to describe in a consent message.
#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc21ConsentMessageRequest {
    /// The method name of the canister call.
    pub method: String,
    /// The Candid encoded argument of the canister call.
    #[serde(with = "serde_bytes")]
    pub arg: Vec<u8>,
    /// The preferences of the user for the consent message.
    pub user_preferences: Icrc21ConsentMessageSpec,
}

#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc21TokenAmount {
    pub decimals: u8,
    pub amount: u64,
    pub symbol: String,
}

#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc21TimestampSeconds {
    pub amount: u64,
}

#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc21DurationSeconds {
    pub amount: u64,
}

#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc21TextValue {
    pub content: String,
}

/// The value of a field of a consent message for a fields display.
#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Icrc21Value {
    TokenAmount(Icrc21TokenAmount),
    TimestampSeconds(Icrc21TimestampSeconds),
    DurationSeconds(Icrc21DurationSeconds),
    Text(Icrc21TextValue),
}

/// A consent message for a fields display.
#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc21FieldsDisplay {
    /// The context and type of the canister call, e.g. `Approve request`.
    pub intent: String,
    /// The fields of the canister call to review, e.g. `Request ID`.
    pub fields: Vec<(String, Icrc21Value)>,
}

#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Icrc21ConsentMessage {
    /// A Markdown formatted message for a generic display.
    GenericDisplayMessage(String),
    /// A plain text message for a fields display.
    FieldsDisplayMessage(Icrc21FieldsDisplay),
}

#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc21ConsentInfo {
    /// The human readable description of what the canister call does.
    pub consent_message: Icrc21ConsentMessage,
    /// The metadata of the consent message.
    pub metadata: Icrc21ConsentMessageMetadata,
}

#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc21ErrorInfo {
    /// Technical description of the error, intended for developers.
    pub description: String,
}

#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Icrc21Error {
    /// The canister does not support the call, e.g. the method is unknown, the argument cannot
    /// be decoded or the call would be rejected.
    UnsupportedCanisterCall(Icrc21ErrorInfo),
    /// The canister cannot produce a consent message for the call.
    ConsentMessageUnavailable(Icrc21ErrorInfo),
    /// The payment for the consent message was missing or insufficient.
    InsufficientPayment(Icrc21ErrorInfo),
    /// Any error not covered by the other variants.
    GenericError {
        error_code: Nat,
        description: String,
    },
}

pub type Icrc21ConsentMessageResponse = Result<Icrc21ConsentInfo, Icrc21Error>;

/// A standard supported by the canister, as listed by ICRC-10.
#[derive(CandidType, serde::Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Icrc10SupportedStandard {
    pub name: String,
    pub url: String,
}
