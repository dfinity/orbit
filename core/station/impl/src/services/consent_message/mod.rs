//! ICRC-21 consent messages for the calls that users sign to interact with the station.
//!
//! Signers that cannot decode the Candid arguments of the station (e.g. hardware wallets) ask the
//! station to describe a call before signing it. Building a consent message only reads the
//! station state and never changes it, and its cost is bounded by the size of the argument.
//!
//! Details read from the station state (e.g. the title and operation of an existing request) are
//! included when the caller is allowed to read them. There is one exception, for hardware wallets:
//! the Ledger ICP app (4.2.18 and later) only accepts consent messages fetched anonymously or by
//! the signing device itself, and the device cannot fetch them itself. So the approval and
//! cancellation messages of a request that is still open (`Created`) are also returned to the
//! anonymous principal. Request ids are random v4 UUIDs drawn from a CSPRNG seeded with
//! `raw_rand`, so knowing the id of an open request is required; this exception is only applied
//! once the station's random number generator has been seeded with `raw_rand`.
mod display;
mod operation;

pub use display::{format_token_amount, ConsentMessage, FieldValue};
pub use operation::{OperationLookup, TokenInfo};

use crate::{
    core::{authorization::Authorization, CallContext},
    errors::ConsentMessageError,
    mappers::HelperMapper,
    models::{
        resource::{AccountResourceAction, RequestResourceAction, Resource, ResourceId},
        Account, Request, RequestKey, RequestStatus, User,
    },
    repositories::{
        AccountRepository, AssetRepository, RequestRepository, UserRepository, ACCOUNT_REPOSITORY,
        ASSET_REPOSITORY, REQUEST_REPOSITORY, USER_REPOSITORY,
    },
};
use candid::{CandidType, DecoderConfig, Principal};
use lazy_static::lazy_static;
use orbit_essentials::{repository::Repository, utils::timestamp_to_rfc3339};
use serde::de::DeserializeOwned;
use station_api::{
    CancelRequestInput, CreateRequestInput, Icrc10SupportedStandard, Icrc21ConsentInfo,
    Icrc21ConsentMessageMetadata, Icrc21ConsentMessageRequest, RequestApprovalStatusDTO,
    RequestExecutionScheduleDTO, RequestOperationDTO, SubmitRequestApprovalInput,
};
use std::sync::Arc;
use uuid::Uuid;

lazy_static! {
    pub static ref CONSENT_MESSAGE_SERVICE: Arc<ConsentMessageService> =
        Arc::new(ConsentMessageService::new(
            Arc::clone(&REQUEST_REPOSITORY),
            Arc::clone(&ASSET_REPOSITORY),
            Arc::clone(&ACCOUNT_REPOSITORY),
            Arc::clone(&USER_REPOSITORY),
        ));
}

/// The language of the consent messages, which are only available in English.
pub const CONSENT_MESSAGE_LANGUAGE: &str = "en";

/// The maximum size of the argument of the described call, which is the ingress message limit.
pub const MAX_CONSENT_MESSAGE_ARG_SIZE: usize = 2 * 1024 * 1024;

/// The maximum amount of work for decoding the argument of the described call.
pub const CONSENT_MESSAGE_ARG_DECODING_QUOTA: usize = 4 * MAX_CONSENT_MESSAGE_ARG_SIZE;

/// The maximum amount of work for skipping unknown fields of the argument of the described call.
pub const CONSENT_MESSAGE_ARG_SKIPPING_QUOTA: usize = 10_000;

const CREATE_REQUEST_METHOD: &str = "create_request";
const APPROVE_REQUEST_METHOD: &str = "approve_request";
const SUBMIT_REQUEST_APPROVAL_METHOD: &str = "submit_request_approval";
const CANCEL_REQUEST_METHOD: &str = "cancel_request";

/// The methods that the station can describe in a consent message.
pub const CONSENT_MESSAGE_METHODS: [&str; 4] = [
    CREATE_REQUEST_METHOD,
    APPROVE_REQUEST_METHOD,
    SUBMIT_REQUEST_APPROVAL_METHOD,
    CANCEL_REQUEST_METHOD,
];

/// The longest method name that the Ledger ICP app accepts.
pub const HARDWARE_WALLET_MAX_METHOD_NAME_LEN: usize = 20;

/// The methods that users sign with a hardware wallet to create, approve and cancel requests.
///
/// `approve_request` is the hardware wallet name of `submit_request_approval`, whose name is too
/// long for the Ledger ICP app.
pub const HARDWARE_WALLET_METHODS: [&str; 3] = [
    CREATE_REQUEST_METHOD,
    APPROVE_REQUEST_METHOD,
    CANCEL_REQUEST_METHOD,
];

const _: () = {
    let mut i = 0;
    while i < HARDWARE_WALLET_METHODS.len() {
        assert!(HARDWARE_WALLET_METHODS[i].len() <= HARDWARE_WALLET_MAX_METHOD_NAME_LEN);
        i += 1;
    }
};

#[derive(Default, Debug)]
pub struct ConsentMessageService {
    request_repository: Arc<RequestRepository>,
    asset_repository: Arc<AssetRepository>,
    account_repository: Arc<AccountRepository>,
    user_repository: Arc<UserRepository>,
}

impl ConsentMessageService {
    pub fn new(
        request_repository: Arc<RequestRepository>,
        asset_repository: Arc<AssetRepository>,
        account_repository: Arc<AccountRepository>,
        user_repository: Arc<UserRepository>,
    ) -> Self {
        Self {
            request_repository,
            asset_repository,
            account_repository,
            user_repository,
        }
    }

    /// Returns the standards implemented by the station, as listed by ICRC-10.
    pub fn supported_standards(&self) -> Vec<Icrc10SupportedStandard> {
        vec![
            Icrc10SupportedStandard {
                name: "ICRC-10".to_string(),
                url: "https://github.com/dfinity/ICRC/blob/main/ICRCs/ICRC-10/ICRC-10.md"
                    .to_string(),
            },
            Icrc10SupportedStandard {
                name: "ICRC-21".to_string(),
                url: "https://github.com/dfinity/ICRC/blob/main/ICRCs/ICRC-21/ICRC-21.md"
                    .to_string(),
            },
        ]
    }

    /// Returns the consent message describing the given call to the station.
    pub fn consent_message(
        &self,
        request: &Icrc21ConsentMessageRequest,
        ctx: &CallContext,
    ) -> Result<Icrc21ConsentInfo, ConsentMessageError> {
        if request.arg.len() > MAX_CONSENT_MESSAGE_ARG_SIZE {
            return Err(ConsentMessageError::UnsupportedCanisterCall {
                reason: format!(
                    "The argument is larger than the maximum of {MAX_CONSENT_MESSAGE_ARG_SIZE} bytes."
                ),
            });
        }

        let message = match request.method.as_str() {
            CREATE_REQUEST_METHOD => self.create_request_message(&request.arg, ctx)?,
            APPROVE_REQUEST_METHOD | SUBMIT_REQUEST_APPROVAL_METHOD => {
                self.submit_request_approval_message(&request.arg, ctx)?
            }
            CANCEL_REQUEST_METHOD => self.cancel_request_message(&request.arg, ctx)?,
            method => {
                return Err(ConsentMessageError::UnsupportedCanisterCall {
                    reason: format!(
                        "The method `{}` has no consent message. Supported methods: {}.",
                        method.escape_debug(),
                        CONSENT_MESSAGE_METHODS.join(", ")
                    ),
                })
            }
        };

        Ok(Icrc21ConsentInfo {
            consent_message: message.render(request.user_preferences.device_spec.as_ref())?,
            metadata: Icrc21ConsentMessageMetadata {
                // The messages are only available in English, which is the fallback language.
                language: CONSENT_MESSAGE_LANGUAGE.to_string(),
                // The messages do not contain timestamps that depend on the user's timezone.
                utc_offset_minutes: None,
            },
        })
    }

    fn create_request_message(
        &self,
        arg: &[u8],
        ctx: &CallContext,
    ) -> Result<ConsentMessage, ConsentMessageError> {
        let input: CreateRequestInput = decode_arg(arg)?;
        let label = operation::operation_input_label(&input.operation);

        let mut message = ConsentMessage::new(format!("Create request: {label}"));
        message.add_text("Operation", label);
        operation::add_operation_input_fields(
            &mut message,
            &input.operation,
            &StateLookup { service: self, ctx },
        )?;

        if let Some(title) = &input.title {
            message.add_text("Title", title.clone());
        }
        add_request_schedule(
            &mut message,
            input.summary.as_deref(),
            input.execution_plan.as_ref(),
            input.expiration_dt.as_deref(),
        );

        Ok(message)
    }

    fn submit_request_approval_message(
        &self,
        arg: &[u8],
        ctx: &CallContext,
    ) -> Result<ConsentMessage, ConsentMessageError> {
        let input: SubmitRequestApprovalInput = decode_arg(arg)?;
        let request = self.get_readable_request(&input.request_id, ctx)?;

        let mut message = ConsentMessage::new(match input.decision {
            RequestApprovalStatusDTO::Approved => "Approve request",
            RequestApprovalStatusDTO::Rejected => "Reject request",
        });
        add_request_header(&mut message, &request);
        message.add_text(
            "Decision",
            match input.decision {
                RequestApprovalStatusDTO::Approved => "approve",
                RequestApprovalStatusDTO::Rejected => "reject",
            },
        );
        if let Some(reason) = &input.reason {
            message.add_text("Reason", reason.clone());
        }
        self.add_request_operation(&mut message, &request, ctx)?;

        Ok(message)
    }

    fn cancel_request_message(
        &self,
        arg: &[u8],
        ctx: &CallContext,
    ) -> Result<ConsentMessage, ConsentMessageError> {
        let input: CancelRequestInput = decode_arg(arg)?;
        let request = self.get_readable_request(&input.request_id, ctx)?;

        let mut message = ConsentMessage::new("Cancel request");
        add_request_header(&mut message, &request);
        if let Some(reason) = &input.reason {
            message.add_text("Reason", reason.clone());
        }
        self.add_request_operation(&mut message, &request, ctx)?;

        Ok(message)
    }

    /// Adds the fields describing the operation and the requester of an existing request.
    fn add_request_operation(
        &self,
        message: &mut ConsentMessage,
        request: &Request,
        ctx: &CallContext,
    ) -> Result<(), ConsentMessageError> {
        let operation = RequestOperationDTO::from(request.operation.clone());
        let label = operation::operation_label(&operation);
        message.add_text("Operation", label);
        operation::add_operation_fields(message, &operation, &StateLookup { service: self, ctx })?;
        add_request_schedule(
            message,
            request.summary.as_deref(),
            Some(&request.execution_plan.clone().into()),
            Some(&timestamp_to_rfc3339(&request.expiration_dt)),
        );

        // The requester is part of the request. Only the display name is shown, never an identity.
        if let Some(requester) = self.user_repository.get(&User::key(request.requested_by)) {
            message.add_text("Requested by", requester.name);
        }

        Ok(())
    }

    /// Returns the request if it exists and the caller is allowed to read it.
    fn get_readable_request(
        &self,
        request_id: &str,
        ctx: &CallContext,
    ) -> Result<Request, ConsentMessageError> {
        let request_id = HelperMapper::to_uuid(request_id.to_string()).map_err(|_| {
            ConsentMessageError::UnsupportedCanisterCall {
                reason: format!(
                    "The request id `{}` is not a valid UUID.",
                    request_id.escape_debug()
                ),
            }
        })?;

        let request = self
            .request_repository
            .get(&RequestKey {
                id: *request_id.as_bytes(),
            })
            .ok_or_else(|| ConsentMessageError::UnsupportedCanisterCall {
                reason: format!(
                    "The request with id {} does not exist.",
                    request_id.hyphenated()
                ),
            })?;

        if !Authorization::is_allowed(
            ctx,
            &Resource::Request(RequestResourceAction::Read(ResourceId::Id(request.id))),
        ) && !open_request_described_to_anonymous(&request, ctx)
        {
            return Err(ConsentMessageError::ConsentMessageUnavailable {
                reason: format!(
                    "The details of request {} are only available to principals with read access to it, or to the anonymous principal while the request is open. Fetch this consent message anonymously while the request awaits approval, or with a principal that can read the request.",
                    request_id.hyphenated()
                ),
            });
        }

        Ok(request)
    }
}

/// Whether an open request is described to an anonymous caller (see the module documentation).
///
/// The message is the same as for readers, except that account names follow the account read
/// permissions (the anonymous principal sees account ids) and the requester is only named by the
/// display name of the user, never by an identity.
fn open_request_described_to_anonymous(request: &Request, ctx: &CallContext) -> bool {
    ctx.caller() == Principal::anonymous()
        && matches!(request.status, RequestStatus::Created)
        && request_ids_are_unpredictable()
}

/// Whether request ids are drawn from a random number generator seeded with `raw_rand`.
///
/// Until the station has seeded its generator after an install or upgrade, ids are generated from
/// a seed that is not secret, so open requests are not described to anonymous callers.
#[cfg(not(test))]
fn request_ids_are_unpredictable() -> bool {
    orbit_essentials::utils::raw_rand_successful()
}

#[cfg(test)]
thread_local! {
    static TEST_RNG_SEEDED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

#[cfg(test)]
fn request_ids_are_unpredictable() -> bool {
    TEST_RNG_SEEDED.with(|seeded| seeded.get())
}

#[cfg(test)]
fn set_test_rng_seeded(seeded: bool) {
    TEST_RNG_SEEDED.with(|cell| cell.set(seeded));
}

/// Adds the fields identifying an existing request.
fn add_request_header(message: &mut ConsentMessage, request: &Request) {
    message.add_text(
        "Request ID",
        Uuid::from_bytes(request.id).hyphenated().to_string(),
    );
    message.add_text("Title", request.title.clone());
}

/// Adds the summary, the execution schedule and the expiration of a request.
fn add_request_schedule(
    message: &mut ConsentMessage,
    summary: Option<&str>,
    execution_plan: Option<&RequestExecutionScheduleDTO>,
    expiration_dt: Option<&str>,
) {
    if let Some(summary) = summary {
        message.add_text("Summary", summary);
    }

    message.add_text(
        "Execution",
        match execution_plan {
            None | Some(RequestExecutionScheduleDTO::Immediate) => {
                "immediately once approved".to_string()
            }
            Some(RequestExecutionScheduleDTO::Scheduled { execution_time }) => {
                format!("once approved, not before {execution_time}")
            }
        },
    );

    if let Some(expiration_dt) = expiration_dt {
        message.add_text("Expires", expiration_dt);
    }
}

/// Decodes the argument of the described call, with bounded decoding work.
fn decode_arg<T>(arg: &[u8]) -> Result<T, ConsentMessageError>
where
    T: CandidType + DeserializeOwned,
{
    let mut config = DecoderConfig::new();
    config.set_decoding_quota(CONSENT_MESSAGE_ARG_DECODING_QUOTA);
    config.set_skipping_quota(CONSENT_MESSAGE_ARG_SKIPPING_QUOTA);
    config.set_full_error_message(false);

    candid::utils::decode_one_with_config(arg, &config).map_err(|err| {
        ConsentMessageError::UnsupportedCanisterCall {
            reason: format!("Failed to decode the argument: {err}"),
        }
    })
}

/// Reads the station state needed to describe operations, within the access of the caller.
struct StateLookup<'a> {
    service: &'a ConsentMessageService,
    ctx: &'a CallContext,
}

impl OperationLookup for StateLookup<'_> {
    fn token(&self, asset_id: &str) -> Option<TokenInfo> {
        // Assets describe public tokens (symbol and decimals), so they are shown to any caller.
        let asset_id = HelperMapper::to_uuid(asset_id.to_string()).ok()?;
        let asset = self.service.asset_repository.get(asset_id.as_bytes())?;

        Some(TokenInfo {
            symbol: asset.symbol,
            decimals: asset.decimals,
        })
    }

    fn account_name(&self, account_id: &str) -> Option<String> {
        let account_id = *HelperMapper::to_uuid(account_id.to_string())
            .ok()?
            .as_bytes();

        if !Authorization::is_allowed(
            self.ctx,
            &Resource::Account(AccountResourceAction::Read(ResourceId::Id(account_id))),
        ) {
            return None;
        }

        self.service
            .account_repository
            .get(&Account::key(account_id))
            .map(|account| account.name)
    }
}

#[cfg(test)]
mod tests;
