use thiserror::Error;

/// Container for errors returned when building an ICRC-21 consent message.
#[derive(Error, Debug, Eq, PartialEq, Clone)]
pub enum ConsentMessageError {
    /// The call is not supported by the station, e.g. the method is unknown, the argument
    /// cannot be decoded or the call would be rejected.
    #[error("The canister call is not supported: {reason}")]
    UnsupportedCanisterCall { reason: String },
    /// The station cannot produce a consent message for the call.
    #[error("The consent message is unavailable: {reason}")]
    ConsentMessageUnavailable { reason: String },
}
