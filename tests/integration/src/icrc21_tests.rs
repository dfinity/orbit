use crate::interfaces::{default_account, ICP};
use crate::setup::{setup_new_env, WALLET_ADMIN_USER};
use crate::utils::{
    add_user, create_account, get_icp_asset, get_request, get_user, submit_request_approval,
    user_test_id,
};
use crate::TestEnv;
use candid::{Encode, Principal};
use orbit_essentials::api::ApiResult;
use pocket_ic::{query_candid_as, update_candid_as, PocketIc};
use station_api::{
    AccountDTO, AddAccountOperationInput, AllowDTO, AuthScopeDTO, CancelRequestInput,
    CancelRequestResponse, CreateRequestInput, CreateRequestResponse, Icrc10SupportedStandard,
    Icrc21ConsentMessage, Icrc21ConsentMessageMetadata, Icrc21ConsentMessageRequest,
    Icrc21ConsentMessageResponse, Icrc21ConsentMessageSpec, Icrc21DeviceSpec, Icrc21Error,
    Icrc21FieldsDisplay, Icrc21TextValue, Icrc21TokenAmount, Icrc21Value, QuorumDTO,
    RequestApprovalStatusDTO, RequestDTO, RequestExecutionScheduleDTO, RequestOperationInput,
    RequestPolicyRuleDTO, RequestStatusDTO, SubmitRequestApprovalInput,
    SubmitRequestApprovalResponse, TransferOperationInput, UserDTO, UserSpecifierDTO,
};

fn consent_request(
    method: &str,
    arg: Vec<u8>,
    device_spec: Option<Icrc21DeviceSpec>,
) -> Icrc21ConsentMessageRequest {
    Icrc21ConsentMessageRequest {
        method: method.to_string(),
        arg,
        user_preferences: Icrc21ConsentMessageSpec {
            metadata: Icrc21ConsentMessageMetadata {
                language: "en".to_string(),
                utc_offset_minutes: None,
            },
            device_spec,
        },
    }
}

fn consent_message_update(
    env: &PocketIc,
    station: Principal,
    caller: Principal,
    request: &Icrc21ConsentMessageRequest,
) -> Icrc21ConsentMessageResponse {
    let res: (Icrc21ConsentMessageResponse,) = update_candid_as(
        env,
        station,
        caller,
        "icrc21_canister_call_consent_message",
        (request,),
    )
    .unwrap();
    res.0
}

fn fields_display(response: Icrc21ConsentMessageResponse) -> Icrc21FieldsDisplay {
    match response.unwrap().consent_message {
        Icrc21ConsentMessage::FieldsDisplayMessage(display) => display,
        message => panic!("expected a fields display message, got {message:?}"),
    }
}

fn text(content: &str) -> Icrc21Value {
    Icrc21Value::Text(Icrc21TextValue {
        content: content.to_string(),
    })
}

fn field<'a>(display: &'a Icrc21FieldsDisplay, label: &str) -> &'a Icrc21Value {
    display
        .fields
        .iter()
        .find(|(field_label, _)| field_label == label)
        .map(|(_, value)| value)
        .unwrap_or_else(|| panic!("missing field {label} in {display:?}"))
}

struct TransferSetup {
    admin: UserDTO,
    approver_identity: Principal,
    account: AccountDTO,
    beneficiary: String,
    create_request_input: CreateRequestInput,
}

/// Creates a second user and an account whose transfers need the approval of both users, so that
/// transfer requests stay pending, and returns the input of a 1.5 ICP transfer request.
fn setup_transfer(env: &PocketIc, station: Principal) -> TransferSetup {
    let admin = get_user(env, WALLET_ADMIN_USER, station);
    let approver_identity = user_test_id(1);
    let approver = add_user(env, approver_identity, vec![], station);
    let icp = get_icp_asset(env, station, WALLET_ADMIN_USER);

    // Transfers from the account need the approval of both users, so that they stay pending.
    let allow_both = AllowDTO {
        auth_scope: AuthScopeDTO::Restricted,
        users: vec![admin.id.clone(), approver.id.clone()],
        user_groups: vec![],
    };
    let account = create_account(
        env,
        station,
        WALLET_ADMIN_USER,
        AddAccountOperationInput {
            name: "Treasury".to_string(),
            assets: vec![icp.id.clone()],
            metadata: vec![],
            read_permission: allow_both.clone(),
            configs_permission: allow_both.clone(),
            transfer_permission: allow_both,
            configs_request_policy: None,
            transfer_request_policy: Some(RequestPolicyRuleDTO::Quorum(QuorumDTO {
                approvers: UserSpecifierDTO::Id(vec![admin.id.clone(), approver.id.clone()]),
                min_approved: 2,
            })),
        },
    );

    let beneficiary = default_account(user_test_id(2));
    let create_request_input = CreateRequestInput {
        operation: RequestOperationInput::Transfer(TransferOperationInput {
            from_account_id: account.id.clone(),
            from_asset_id: icp.id.clone(),
            with_standard: "icp_native".to_string(),
            to: beneficiary.clone(),
            amount: (3 * ICP / 2).into(),
            fee: None,
            metadata: vec![],
            network: None,
        }),
        title: Some("Pay the auditors".to_string()),
        summary: None,
        execution_plan: Some(RequestExecutionScheduleDTO::Immediate),
        expiration_dt: None,
        deduplication_key: None,
        tags: None,
    };

    TransferSetup {
        admin,
        approver_identity,
        account,
        beneficiary,
        create_request_input,
    }
}

#[test]
fn lists_icrc21_in_supported_standards() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env();

    let res: (Vec<Icrc10SupportedStandard>,) = query_candid_as(
        &env,
        canister_ids.station,
        Principal::anonymous(),
        "icrc10_supported_standards",
        (),
    )
    .unwrap();
    let names: Vec<String> = res.0.into_iter().map(|standard| standard.name).collect();

    assert_eq!(names, vec!["ICRC-10".to_string(), "ICRC-21".to_string()]);
}

#[test]
fn describes_request_creation_and_approval() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env();
    let station = canister_ids.station;

    let TransferSetup {
        admin,
        approver_identity,
        account,
        beneficiary,
        create_request_input,
    } = setup_transfer(&env, station);

    // The requester reviews the request before creating it.
    let create_consent = consent_request(
        "create_request",
        Encode!(&create_request_input).unwrap(),
        Some(Icrc21DeviceSpec::FieldsDisplay),
    );
    let display = fields_display(consent_message_update(
        &env,
        station,
        WALLET_ADMIN_USER,
        &create_consent,
    ));
    assert_eq!(display.intent, "Create request: Transfer");
    assert_eq!(
        field(&display, "From account"),
        &text(&format!("Treasury ({})", account.id))
    );
    assert_eq!(
        field(&display, "Amount"),
        &Icrc21Value::TokenAmount(Icrc21TokenAmount {
            decimals: 8,
            amount: 3 * ICP / 2,
            symbol: "ICP".to_string(),
        })
    );
    assert_eq!(field(&display, "To"), &text(&beneficiary));
    assert_eq!(field(&display, "Title"), &text("Pay the auditors"));

    // Without access to the account, the account name is not disclosed.
    let anonymous_display = fields_display(consent_message_update(
        &env,
        station,
        Principal::anonymous(),
        &create_consent,
    ));
    assert_eq!(
        field(&anonymous_display, "From account"),
        &text(&account.id)
    );

    let res: (ApiResult<CreateRequestResponse>,) = update_candid_as(
        &env,
        station,
        WALLET_ADMIN_USER,
        "create_request",
        (create_request_input,),
    )
    .unwrap();
    let request: RequestDTO = res.0.unwrap().request;
    assert!(matches!(request.status, RequestStatusDTO::Created));

    // The approver reviews the stored request before approving it.
    let approval_consent = consent_request(
        "submit_request_approval",
        Encode!(&SubmitRequestApprovalInput {
            decision: RequestApprovalStatusDTO::Approved,
            request_id: request.id.clone(),
            reason: None,
        })
        .unwrap(),
        Some(Icrc21DeviceSpec::FieldsDisplay),
    );
    let response = consent_message_update(&env, station, approver_identity, &approval_consent);
    // Building the consent message does not change it.
    assert_eq!(
        consent_message_update(&env, station, approver_identity, &approval_consent),
        response
    );
    let display = fields_display(response);
    assert_eq!(display.intent, "Approve request");
    assert_eq!(
        display.fields[..4],
        [
            ("Request ID".to_string(), text(&request.id)),
            ("Title".to_string(), text("Pay the auditors")),
            ("Decision".to_string(), text("approve")),
            ("Operation".to_string(), text("Transfer")),
        ]
    );
    assert_eq!(
        field(&display, "Amount"),
        &Icrc21Value::TokenAmount(Icrc21TokenAmount {
            decimals: 8,
            amount: 3 * ICP / 2,
            symbol: "ICP".to_string(),
        })
    );
    assert_eq!(field(&display, "To"), &text(&beneficiary));
    assert_eq!(field(&display, "Requested by"), &text(&admin.name));

    // Generic displays get the same message as Markdown.
    let generic_consent = consent_request(
        "submit_request_approval",
        approval_consent.arg.clone(),
        None,
    );
    match consent_message_update(&env, station, approver_identity, &generic_consent)
        .unwrap()
        .consent_message
    {
        Icrc21ConsentMessage::GenericDisplayMessage(message) => {
            assert!(message.starts_with("# Approve request\n\n"), "{message}");
            assert!(message.contains(&format!("**Request ID:** `{}`", request.id)));
            assert!(message.contains("**Amount:** `1.5 ICP`"));
        }
        message => panic!("expected a generic display message, got {message:?}"),
    }

    // The requester reviews the cancellation of the request.
    let cancel_consent = consent_request(
        "cancel_request",
        Encode!(&CancelRequestInput {
            request_id: request.id.clone(),
            reason: None,
        })
        .unwrap(),
        Some(Icrc21DeviceSpec::FieldsDisplay),
    );
    let display = fields_display(consent_message_update(
        &env,
        station,
        WALLET_ADMIN_USER,
        &cancel_consent,
    ));
    assert_eq!(display.intent, "Cancel request");
    assert_eq!(field(&display, "Title"), &text("Pay the auditors"));

    // Principals that cannot read the request do not get its details.
    match consent_message_update(&env, station, user_test_id(3), &approval_consent) {
        Err(Icrc21Error::ConsentMessageUnavailable(_)) => {}
        response => panic!("expected the message to be unavailable, got {response:?}"),
    }

    // While the request is open, the anonymous principal gets the approver's message, except the
    // account name, which follows the account read permission.
    let anonymous_display = fields_display(consent_message_update(
        &env,
        station,
        Principal::anonymous(),
        &approval_consent,
    ));
    let approver_display = fields_display(consent_message_update(
        &env,
        station,
        approver_identity,
        &approval_consent,
    ));
    assert_eq!(
        field(&anonymous_display, "From account"),
        &text(&account.id)
    );
    let without_account = |display: &Icrc21FieldsDisplay| -> Vec<(String, Icrc21Value)> {
        display
            .fields
            .iter()
            .filter(|(label, _)| label != "From account")
            .cloned()
            .collect()
    };
    assert_eq!(
        without_account(&anonymous_display),
        without_account(&approver_display)
    );

    // Building consent messages does not change the request.
    let unchanged = get_request(&env, WALLET_ADMIN_USER, station, request.clone());
    assert!(matches!(unchanged.status, RequestStatusDTO::Created));
    assert_eq!(unchanged.approvals.len(), request.approvals.len());

    // The approval that was described can then be submitted.
    submit_request_approval(
        &env,
        approver_identity,
        station,
        request.clone(),
        RequestApprovalStatusDTO::Approved,
    );
    let approved = get_request(&env, WALLET_ADMIN_USER, station, request);
    assert_eq!(approved.approvals.len(), unchanged.approvals.len() + 1);
}

#[test]
fn rejects_unsupported_calls() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env();
    let station = canister_ids.station;

    // Unknown method.
    let response = consent_message_update(
        &env,
        station,
        WALLET_ADMIN_USER,
        &consent_request("list_requests", Encode!(&()).unwrap(), None),
    );
    assert!(matches!(
        response,
        Err(Icrc21Error::UnsupportedCanisterCall(_))
    ));

    // Argument that cannot be decoded.
    let response = consent_message_update(
        &env,
        station,
        WALLET_ADMIN_USER,
        &consent_request("create_request", vec![0xde, 0xad], None),
    );
    assert!(matches!(
        response,
        Err(Icrc21Error::UnsupportedCanisterCall(_))
    ));

    // Request that does not exist.
    let response = consent_message_update(
        &env,
        station,
        WALLET_ADMIN_USER,
        &consent_request(
            "submit_request_approval",
            Encode!(&SubmitRequestApprovalInput {
                decision: RequestApprovalStatusDTO::Rejected,
                request_id: "d0cf5b3f-7017-4cb8-9dcf-52619c42a7b0".to_string(),
                reason: None,
            })
            .unwrap(),
            None,
        ),
    );
    assert!(matches!(
        response,
        Err(Icrc21Error::UnsupportedCanisterCall(_))
    ));
}

fn assert_unavailable_to_anonymous(
    env: &PocketIc,
    station: Principal,
    consent: &Icrc21ConsentMessageRequest,
    case: &str,
) {
    match consent_message_update(env, station, Principal::anonymous(), consent) {
        Err(Icrc21Error::ConsentMessageUnavailable(info)) => {
            assert!(!info.description.contains("Pay the auditors"));
        }
        response => panic!("{case}: expected the message to be unavailable, got {response:?}"),
    }
}

fn create_transfer_request(
    env: &PocketIc,
    station: Principal,
    input: &CreateRequestInput,
) -> RequestDTO {
    let res: (ApiResult<CreateRequestResponse>,) = update_candid_as(
        env,
        station,
        WALLET_ADMIN_USER,
        "create_request",
        (input.clone(),),
    )
    .unwrap();
    let request = res.0.unwrap().request;
    assert!(matches!(request.status, RequestStatusDTO::Created));
    request
}

fn approval_consent(
    request_id: &str,
    decision: RequestApprovalStatusDTO,
) -> Icrc21ConsentMessageRequest {
    consent_request(
        "approve_request",
        Encode!(&SubmitRequestApprovalInput {
            decision,
            request_id: request_id.to_string(),
            reason: None,
        })
        .unwrap(),
        Some(Icrc21DeviceSpec::FieldsDisplay),
    )
}

fn cancel_consent(request_id: &str) -> Icrc21ConsentMessageRequest {
    consent_request(
        "cancel_request",
        Encode!(&CancelRequestInput {
            request_id: request_id.to_string(),
            reason: None,
        })
        .unwrap(),
        Some(Icrc21DeviceSpec::FieldsDisplay),
    )
}

#[test]
fn hardware_wallet_flow_with_anonymous_consent_and_approve_request() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env();
    let station = canister_ids.station;

    let TransferSetup {
        admin,
        approver_identity,
        beneficiary,
        create_request_input,
        ..
    } = setup_transfer(&env, station);

    // A principal without read access to requests (not a user of the station).
    let outsider_identity = user_test_id(5);

    let request = create_transfer_request(&env, station, &create_request_input);
    let approval = SubmitRequestApprovalInput {
        decision: RequestApprovalStatusDTO::Approved,
        request_id: request.id.clone(),
        reason: None,
    };
    let consent = approval_consent(&request.id, RequestApprovalStatusDTO::Approved);

    // The signing tool fetches the consent message anonymously, as the Ledger ICP app requires,
    // and gets the full message for the call that the approver signs.
    let display = fields_display(consent_message_update(
        &env,
        station,
        Principal::anonymous(),
        &consent,
    ));
    assert_eq!(display.intent, "Approve request");
    assert_eq!(
        display.fields[..4],
        [
            ("Request ID".to_string(), text(&request.id)),
            ("Title".to_string(), text("Pay the auditors")),
            ("Decision".to_string(), text("approve")),
            ("Operation".to_string(), text("Transfer")),
        ]
    );
    assert_eq!(
        field(&display, "Amount"),
        &Icrc21Value::TokenAmount(Icrc21TokenAmount {
            decimals: 8,
            amount: 3 * ICP / 2,
            symbol: "ICP".to_string(),
        })
    );
    assert_eq!(field(&display, "To"), &text(&beneficiary));
    // The requester is named by display name, never by identity.
    assert_eq!(field(&display, "Requested by"), &text(&admin.name));
    let requester_identities: Vec<String> =
        admin.identities.iter().map(|id| id.to_text()).collect();
    for (_, value) in &display.fields {
        if let Icrc21Value::Text(Icrc21TextValue { content }) = value {
            for identity in &requester_identities {
                assert!(!content.contains(identity.as_str()), "{content}");
            }
        }
    }
    // The cancellation message is available too while the request is open.
    let cancel_display = fields_display(consent_message_update(
        &env,
        station,
        Principal::anonymous(),
        &cancel_consent(&request.id),
    ));
    assert_eq!(cancel_display.intent, "Cancel request");

    // An authenticated principal without read access still gets a clear error.
    match consent_message_update(&env, station, outsider_identity, &consent) {
        Err(Icrc21Error::ConsentMessageUnavailable(info)) => {
            assert!(
                info.description.contains(
                    "Fetch this consent message anonymously while the request awaits approval"
                ),
                "{}",
                info.description
            );
            assert!(!info.description.contains("Pay the auditors"));
        }
        response => panic!("expected the message to be unavailable, got {response:?}"),
    }

    // The approver signs `approve_request`, which records the approval like
    // `submit_request_approval`. The requester approved on creation, so this is the second of the
    // two required approvals.
    let approver = get_user(&env, approver_identity, station);
    let res: (ApiResult<SubmitRequestApprovalResponse>,) = update_candid_as(
        &env,
        station,
        approver_identity,
        "approve_request",
        (approval,),
    )
    .unwrap();
    let approved = res.0.unwrap().request;
    assert_eq!(approved.approvals.len(), request.approvals.len() + 1);
    assert!(approved
        .approvals
        .iter()
        .any(|approval| approval.approver_id == approver.id
            && matches!(approval.status, RequestApprovalStatusDTO::Approved)));
    assert!(!matches!(approved.status, RequestStatusDTO::Created));

    // Once the request is no longer open, anonymous callers no longer get its details.
    assert_unavailable_to_anonymous(&env, station, &consent, "approved, approval");
    assert_unavailable_to_anonymous(
        &env,
        station,
        &cancel_consent(&request.id),
        "approved, cancellation",
    );

    // Let the approved transfer move on to execution (scheduled, processing, completed or failed,
    // the account holds no funds); the request stays unavailable to anonymous callers.
    for _ in 0..10 {
        env.tick();
    }
    let executing = get_request(&env, WALLET_ADMIN_USER, station, approved);
    assert!(
        !matches!(
            executing.status,
            RequestStatusDTO::Created | RequestStatusDTO::Approved
        ),
        "{:?}",
        executing.status
    );
    assert_unavailable_to_anonymous(&env, station, &consent, "executing");

    // A rejected request.
    let rejected = create_transfer_request(&env, station, &create_request_input);
    submit_request_approval(
        &env,
        approver_identity,
        station,
        rejected.clone(),
        RequestApprovalStatusDTO::Rejected,
    );
    let rejected = get_request(&env, WALLET_ADMIN_USER, station, rejected);
    assert!(
        matches!(rejected.status, RequestStatusDTO::Rejected),
        "{:?}",
        rejected.status
    );
    assert_unavailable_to_anonymous(
        &env,
        station,
        &approval_consent(&rejected.id, RequestApprovalStatusDTO::Approved),
        "rejected",
    );

    // A cancelled request.
    let cancelled = create_transfer_request(&env, station, &create_request_input);
    let res: (ApiResult<CancelRequestResponse>,) = update_candid_as(
        &env,
        station,
        WALLET_ADMIN_USER,
        "cancel_request",
        (CancelRequestInput {
            request_id: cancelled.id.clone(),
            reason: None,
        },),
    )
    .unwrap();
    assert!(matches!(
        res.0.unwrap().request.status,
        RequestStatusDTO::Cancelled { .. }
    ));
    assert_unavailable_to_anonymous(
        &env,
        station,
        &approval_consent(&cancelled.id, RequestApprovalStatusDTO::Approved),
        "cancelled",
    );
}
