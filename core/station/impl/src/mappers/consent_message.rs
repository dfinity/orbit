use crate::errors::ConsentMessageError;
use station_api::{Icrc21Error, Icrc21ErrorInfo};

impl From<ConsentMessageError> for Icrc21Error {
    fn from(err: ConsentMessageError) -> Self {
        match err {
            ConsentMessageError::UnsupportedCanisterCall { reason } => {
                Icrc21Error::UnsupportedCanisterCall(Icrc21ErrorInfo {
                    description: reason,
                })
            }
            ConsentMessageError::ConsentMessageUnavailable { reason } => {
                Icrc21Error::ConsentMessageUnavailable(Icrc21ErrorInfo {
                    description: reason,
                })
            }
        }
    }
}
