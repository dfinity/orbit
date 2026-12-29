use crate::{
    core::middlewares::call_context,
    services::{
        ConsentMessageService, CONSENT_MESSAGE_ARG_DECODING_QUOTA,
        CONSENT_MESSAGE_ARG_SKIPPING_QUOTA, CONSENT_MESSAGE_SERVICE, SYSTEM_SERVICE,
    },
};
use ic_cdk_macros::{query, update};
use lazy_static::lazy_static;
use station_api::{
    Icrc10SupportedStandard, Icrc21ConsentMessageRequest, Icrc21ConsentMessageResponse,
    Icrc21Error, Icrc21ErrorInfo,
};
use std::sync::Arc;

// Canister entrypoints for the controller.
//
// The consent message is declared as an update call, as required by ICRC-21, so that signers can
// obtain a certified response. It does not change the station state.
#[update(
    name = "icrc21_canister_call_consent_message",
    decoding_quota = 8388608,
    skipping_quota = 10000
)]
async fn icrc21_canister_call_consent_message(
    request: Icrc21ConsentMessageRequest,
) -> Icrc21ConsentMessageResponse {
    CONTROLLER.icrc21_canister_call_consent_message(request)
}

#[query(name = "icrc10_supported_standards")]
async fn icrc10_supported_standards() -> Vec<Icrc10SupportedStandard> {
    CONTROLLER.icrc10_supported_standards()
}

// Controller initialization and implementation.
lazy_static! {
    static ref CONTROLLER: Icrc21Controller =
        Icrc21Controller::new(Arc::clone(&CONSENT_MESSAGE_SERVICE));
}

#[derive(Debug)]
pub struct Icrc21Controller {
    consent_message_service: Arc<ConsentMessageService>,
}

impl Icrc21Controller {
    fn new(consent_message_service: Arc<ConsentMessageService>) -> Self {
        Self {
            consent_message_service,
        }
    }

    /// Consent messages are available to any caller, including the anonymous principal, as
    /// required by ICRC-21. Details read from the station state are limited to what the caller
    /// is allowed to read.
    fn icrc21_canister_call_consent_message(
        &self,
        request: Icrc21ConsentMessageRequest,
    ) -> Icrc21ConsentMessageResponse {
        if !SYSTEM_SERVICE.is_healthy() {
            return Err(Icrc21Error::ConsentMessageUnavailable(Icrc21ErrorInfo {
                description: "The station is not initialized.".to_string(),
            }));
        }

        self.consent_message_service
            .consent_message(&request, &call_context())
            .map_err(Icrc21Error::from)
    }

    fn icrc10_supported_standards(&self) -> Vec<Icrc10SupportedStandard> {
        self.consent_message_service.supported_standards()
    }
}

// The quotas of the entrypoint must allow decoding any argument that the service accepts.
const _: () = assert!(CONSENT_MESSAGE_ARG_DECODING_QUOTA <= 8388608);
const _: () = assert!(CONSENT_MESSAGE_ARG_SKIPPING_QUOTA <= 10000);
