use super::*;
use crate::{
    core::test_utils,
    models::{
        account_test_utils::mock_account, asset_test_utils::mock_asset,
        request_test_utils::mock_request, user_test_utils::mock_user,
        CallExternalCanisterOperation, CallExternalCanisterOperationInput as CallInputModel,
        CanisterMethod, RequestExecutionPlan, RequestOperation, RequestStatus,
        SystemUpgradeOperation, SystemUpgradeOperationInput, SystemUpgradeTarget,
    },
};
use candid::{Encode, Nat, Principal};
use num_bigint::BigUint;
use orbit_essentials::types::WasmModuleExtraChunks;
use sha2::{Digest, Sha256};
use station_api::{
    AddAccountOperationInput, AddAddressBookEntryOperationInput, AddAssetOperationInput,
    AddNamedRuleOperationInput, AddRequestPolicyOperationInput, AddUserGroupOperationInput,
    AddUserOperationInput, AllowDTO, AuthScopeDTO, CallExternalCanisterOperationInput,
    CanisterInstallMode, CanisterMethodDTO, CanisterUpgradeOptionsInput, ChangeAssets,
    ChangeExternalCanisterOperationInput, ChangeMetadataDTO,
    ConfigureExternalCanisterOperationInput, ConfigureExternalCanisterOperationKindDTO,
    ConfigureExternalCanisterSettingsInput, CreateExternalCanisterOperationInput,
    CreateExternalCanisterOperationKindAddExistingDTO,
    CreateExternalCanisterOperationKindCreateNewDTO, CreateExternalCanisterOperationKindDTO,
    CycleObtainStrategyInput, DefiniteCanisterSettingsInput, DisasterRecoveryCommitteeDTO,
    EditAccountOperationInput, EditAddressBookEntryOperationInput, EditAssetOperationInput,
    EditNamedRuleOperationInput, EditPermissionOperationInput, EditRequestPolicyOperationInput,
    EditUserGroupOperationInput, EditUserOperationInput, ExternalCanisterCallPermissionDTO,
    ExternalCanisterCallRequestPolicyRuleInput, ExternalCanisterChangeCallPermissionsInput,
    ExternalCanisterChangeCallRequestPoliciesInput, ExternalCanisterChangeRequestPolicyRuleInput,
    ExternalCanisterPermissionsDTO, ExternalCanisterPermissionsUpdateInput,
    ExternalCanisterRequestPoliciesCreateInput, ExternalCanisterRequestPoliciesUpdateInput,
    FundExternalCanisterOperationInput, FundExternalCanisterOperationKindDTO,
    FundExternalCanisterSendCyclesInput, Icrc21ConsentMessage, Icrc21DeviceSpec,
    Icrc21FieldsDisplay, Icrc21Value, ManageSystemInfoOperationInput, MetadataDTO,
    MonitorExternalCanisterOperationInput, MonitorExternalCanisterOperationKindDTO,
    MonitorExternalCanisterStartInput, MonitorExternalCanisterStrategyDTO,
    MonitoringExternalCanisterCyclesThresholdInput, NetworkDTO,
    PruneExternalCanisterOperationInput, PruneExternalCanisterResourceDTO, QuorumDTO,
    QuorumPercentageDTO, RemoveAddressBookEntryOperationInput, RemoveAssetOperationInput,
    RemoveNamedRuleOperationInput, RemoveRequestPolicyOperationInput,
    RemoveUserGroupOperationInput, RequestOperationInput, RequestPolicyRuleDTO,
    RequestPolicyRuleInput, RequestSpecifierDTO, ResourceIdsDTO,
    RestoreExternalCanisterOperationInput, SetDisasterRecoveryOperationInput,
    SnapshotExternalCanisterOperationInput, SystemRestoreOperationInput, SystemRestoreTargetDTO,
    SystemUpgradeOperationInput as SystemUpgradeOperationInputDTO, SystemUpgradeTargetDTO,
    TransferOperationInput, UserSpecifierDTO, UserStatusDTO, ValidationMethodResourceTargetDTO,
};

const ICP_ASSET_ID: &str = "00000000-0000-0000-0000-000000000000";
const STATION_CANISTER: &str = "ryjl3-tyaaa-aaaaa-aaaba-cai";

struct TestContext {
    service: ConsentMessageService,
    user: User,
    user_ctx: CallContext,
    anonymous_ctx: CallContext,
}

fn setup() -> TestContext {
    test_utils::init_canister_system();

    let mut asset = mock_asset();
    asset.id = *Uuid::parse_str(ICP_ASSET_ID).unwrap().as_bytes();
    ASSET_REPOSITORY.insert(asset.id, asset);

    let user_principal = Principal::from_slice(&[7; 29]);
    let mut user = mock_user();
    user.name = "Alice".to_string();
    user.identities = vec![user_principal];
    USER_REPOSITORY.insert(user.to_key(), user.clone());

    TestContext {
        service: ConsentMessageService::default(),
        user,
        user_ctx: CallContext::new(user_principal),
        anonymous_ctx: CallContext::new(Principal::anonymous()),
    }
}

fn consent_request(
    method: &str,
    arg: Vec<u8>,
    device_spec: Option<Icrc21DeviceSpec>,
) -> Icrc21ConsentMessageRequest {
    Icrc21ConsentMessageRequest {
        method: method.to_string(),
        arg,
        user_preferences: station_api::Icrc21ConsentMessageSpec {
            metadata: Icrc21ConsentMessageMetadata {
                language: "de-CH".to_string(),
                utc_offset_minutes: Some(60),
            },
            device_spec,
        },
    }
}

/// Returns the fields display message of the call.
fn fields_display(
    ctx: &TestContext,
    call_ctx: &CallContext,
    method: &str,
    arg: Vec<u8>,
) -> Result<Icrc21FieldsDisplay, ConsentMessageError> {
    let info = ctx.service.consent_message(
        &consent_request(method, arg, Some(Icrc21DeviceSpec::FieldsDisplay)),
        call_ctx,
    )?;

    match info.consent_message {
        Icrc21ConsentMessage::FieldsDisplayMessage(display) => Ok(display),
        message => panic!("expected a fields display message, got {message:?}"),
    }
}

/// Returns the fields of a fields display message as text.
fn field_texts(display: &Icrc21FieldsDisplay) -> Vec<(String, String)> {
    display
        .fields
        .iter()
        .map(|(label, value)| {
            let value = match value {
                Icrc21Value::Text(text) => text.content.clone(),
                Icrc21Value::TokenAmount(amount) => format!(
                    "{} {}",
                    format_token_amount(&Nat::from(amount.amount), amount.decimals.into()),
                    amount.symbol
                ),
                Icrc21Value::TimestampSeconds(timestamp) => timestamp.amount.to_string(),
                Icrc21Value::DurationSeconds(duration) => duration.amount.to_string(),
            };
            (label.clone(), value)
        })
        .collect()
}

fn field<'a>(fields: &'a [(String, String)], label: &str) -> &'a str {
    fields
        .iter()
        .find(|(field_label, _)| field_label == label)
        .map(|(_, value)| value.as_str())
        .unwrap_or_else(|| panic!("missing field {label} in {fields:?}"))
}

fn create_request_input(operation: RequestOperationInput) -> CreateRequestInput {
    CreateRequestInput {
        operation,
        title: None,
        summary: None,
        execution_plan: None,
        expiration_dt: None,
        deduplication_key: None,
        tags: None,
    }
}

/// Returns the intent and fields describing a `create_request` call with the operation.
fn describe_operation(operation: RequestOperationInput) -> (String, Vec<(String, String)>) {
    let ctx = setup();
    let display = fields_display(
        &ctx,
        &ctx.user_ctx,
        "create_request",
        Encode!(&create_request_input(operation)).unwrap(),
    )
    .unwrap();

    (display.intent.clone(), field_texts(&display))
}

fn transfer_input() -> TransferOperationInput {
    TransferOperationInput {
        from_account_id: "a1b2c3d4-0000-4000-8000-000000000001".to_string(),
        from_asset_id: ICP_ASSET_ID.to_string(),
        with_standard: "icp_native".to_string(),
        to: "0e2dd59a4d0e4d4b0d0c6d3c6e0f3c9a6b4f1d2e3c4b5a69788796a5b4c3d2e1".to_string(),
        amount: Nat(BigUint::from(150_000_000u64)),
        fee: None,
        metadata: vec![],
        network: Some(NetworkDTO {
            id: "icp:mainnet".to_string(),
            name: "Mainnet".to_string(),
        }),
    }
}

fn allow_users(users: Vec<&str>) -> AllowDTO {
    AllowDTO {
        auth_scope: AuthScopeDTO::Restricted,
        users: users.into_iter().map(String::from).collect(),
        user_groups: vec![],
    }
}

fn quorum_rule(min_approved: u16) -> RequestPolicyRuleDTO {
    RequestPolicyRuleDTO::Quorum(QuorumDTO {
        approvers: UserSpecifierDTO::Group(vec!["admin-group".to_string()]),
        min_approved,
    })
}

fn principal() -> Principal {
    Principal::from_text(STATION_CANISTER).unwrap()
}

/// Stores a request created by the test user and returns it.
fn store_request(ctx: &TestContext, operation: RequestOperation) -> Request {
    let mut request = mock_request();
    request.title = "Pay the auditors".to_string();
    request.requested_by = ctx.user.id;
    request.status = RequestStatus::Created;
    request.operation = operation;
    REQUEST_REPOSITORY.insert(request.to_key(), request.clone());
    request
}

#[test]
fn lists_supported_standards() {
    let ctx = setup();

    let standards = ctx.service.supported_standards();
    let names: Vec<&str> = standards.iter().map(|s| s.name.as_str()).collect();

    assert_eq!(names, vec!["ICRC-10", "ICRC-21"]);
    assert!(standards
        .iter()
        .all(|standard| standard.url.starts_with("https://github.com/dfinity/ICRC/")));
}

#[test]
fn rejects_unsupported_methods() {
    let ctx = setup();

    for method in ["get_request", "try_execute_request", "transfer", ""] {
        let result = ctx.service.consent_message(
            &consent_request(method, Encode!(&()).unwrap(), None),
            &ctx.user_ctx,
        );

        match result {
            Err(ConsentMessageError::UnsupportedCanisterCall { reason }) => {
                assert!(reason.contains("create_request"), "{reason}");
            }
            result => panic!("expected an unsupported call for {method}, got {result:?}"),
        }
    }
}

#[test]
fn rejects_arguments_that_cannot_be_decoded() {
    let ctx = setup();

    for (method, arg) in [
        ("create_request", vec![1, 2, 3]),
        ("create_request", Encode!(&"not a request").unwrap()),
        ("submit_request_approval", Encode!(&42u64).unwrap()),
        ("cancel_request", vec![]),
    ] {
        let result = ctx
            .service
            .consent_message(&consent_request(method, arg, None), &ctx.user_ctx);

        match result {
            Err(ConsentMessageError::UnsupportedCanisterCall { reason }) => {
                assert!(
                    reason.starts_with("Failed to decode the argument"),
                    "{reason}"
                );
            }
            result => panic!("expected a decoding error for {method}, got {result:?}"),
        }
    }
}

#[test]
fn rejects_arguments_above_the_size_limit() {
    let ctx = setup();

    let result = ctx.service.consent_message(
        &consent_request(
            "create_request",
            vec![0; MAX_CONSENT_MESSAGE_ARG_SIZE + 1],
            None,
        ),
        &ctx.user_ctx,
    );

    assert!(matches!(
        result,
        Err(ConsentMessageError::UnsupportedCanisterCall { .. })
    ));
}

#[test]
fn answers_in_english_without_timezone() {
    let ctx = setup();

    let info = ctx
        .service
        .consent_message(
            &consent_request(
                "create_request",
                Encode!(&create_request_input(RequestOperationInput::Transfer(
                    transfer_input()
                )))
                .unwrap(),
                None,
            ),
            &ctx.user_ctx,
        )
        .unwrap();

    assert_eq!(
        info.metadata,
        Icrc21ConsentMessageMetadata {
            language: "en".to_string(),
            utc_offset_minutes: None,
        }
    );
}

#[test]
fn describes_transfer_as_generic_display() {
    let ctx = setup();
    let mut input = create_request_input(RequestOperationInput::Transfer(transfer_input()));
    input.title = Some("Q1 payroll".to_string());
    input.summary = Some("Salaries for **March**".to_string());

    let info = ctx
        .service
        .consent_message(
            &consent_request("create_request", Encode!(&input).unwrap(), None),
            &ctx.anonymous_ctx,
        )
        .unwrap();

    assert_eq!(
        info.consent_message,
        Icrc21ConsentMessage::GenericDisplayMessage(
            [
                "# Create request: Transfer",
                "**Operation:** `Transfer`",
                "**From account:** `a1b2c3d4-0000-4000-8000-000000000001`",
                "**Amount:** `1.5 ICP`",
                "**To:** `0e2dd59a4d0e4d4b0d0c6d3c6e0f3c9a6b4f1d2e3c4b5a69788796a5b4c3d2e1`",
                "**Standard:** `icp_native`",
                "**Network:** `icp:mainnet`",
                "**Title:** `Q1 payroll`",
                "**Summary:** `Salaries for **March**`",
                "**Execution:** `immediately once approved`",
            ]
            .join("\n\n")
        )
    );
}

#[test]
fn describes_transfer_as_fields_display() {
    let ctx = setup();
    let mut transfer = transfer_input();
    transfer.fee = Some(Nat::from(10_000u64));
    transfer.metadata = vec![MetadataDTO {
        key: "memo".to_string(),
        value: "invoice 7, \"final\"".to_string(),
    }];
    let mut input = create_request_input(RequestOperationInput::Transfer(transfer));
    input.execution_plan = Some(RequestExecutionScheduleDTO::Scheduled {
        execution_time: "2030-01-01T00:00:00Z".to_string(),
    });
    input.expiration_dt = Some("2030-01-02T00:00:00Z".to_string());

    let display = fields_display(
        &ctx,
        &ctx.anonymous_ctx,
        "create_request",
        Encode!(&input).unwrap(),
    )
    .unwrap();

    assert_eq!(display.intent, "Create request: Transfer");
    assert_eq!(
        display.fields[2],
        (
            "Amount".to_string(),
            Icrc21Value::TokenAmount(station_api::Icrc21TokenAmount {
                decimals: 8,
                amount: 150_000_000,
                symbol: "ICP".to_string(),
            })
        )
    );

    let fields = field_texts(&display);
    assert_eq!(field(&fields, "Fee"), "0.0001 ICP");
    assert_eq!(field(&fields, "Standard"), "icp_native");
    // The station does not store transfer metadata, so it is not shown as attached.
    assert_eq!(
        field(&fields, "Metadata"),
        "ignored, not stored by the station"
    );
    assert_eq!(
        field(&fields, "Execution"),
        "once approved, not before 2030-01-01T00:00:00Z"
    );
    assert_eq!(field(&fields, "Expires"), "2030-01-02T00:00:00Z");
}

#[test]
fn shows_account_names_only_to_callers_that_can_read_the_account() {
    let ctx = setup();
    let mut account = mock_account();
    account.id = *Uuid::parse_str("a1b2c3d4-0000-4000-8000-000000000001")
        .unwrap()
        .as_bytes();
    account.name = "Treasury".to_string();
    ACCOUNT_REPOSITORY.insert(account.to_key(), account);
    let arg = Encode!(&create_request_input(RequestOperationInput::Transfer(
        transfer_input()
    )))
    .unwrap();

    let controller_ctx = CallContext::new(crate::core::ic_cdk::TEST_CONTROLLER_ID);
    let fields =
        field_texts(&fields_display(&ctx, &controller_ctx, "create_request", arg.clone()).unwrap());
    assert_eq!(
        field(&fields, "From account"),
        "Treasury (a1b2c3d4-0000-4000-8000-000000000001)"
    );

    let fields =
        field_texts(&fields_display(&ctx, &ctx.anonymous_ctx, "create_request", arg).unwrap());
    assert_eq!(
        field(&fields, "From account"),
        "a1b2c3d4-0000-4000-8000-000000000001"
    );
}

#[test]
fn describes_transfer_of_unknown_asset_in_smallest_unit() {
    let mut transfer = transfer_input();
    transfer.from_asset_id = "ffffffff-0000-4000-8000-000000000000".to_string();

    let (_, fields) = describe_operation(RequestOperationInput::Transfer(transfer));

    assert_eq!(
        field(&fields, "Asset"),
        "ffffffff-0000-4000-8000-000000000000"
    );
    assert_eq!(field(&fields, "Amount"), "150000000 (smallest unit)");
}

#[test]
fn describes_account_operations() {
    let (intent, fields) = describe_operation(RequestOperationInput::AddAccount(
        AddAccountOperationInput {
            name: "Operations".to_string(),
            assets: vec![ICP_ASSET_ID.to_string()],
            metadata: vec![],
            read_permission: allow_users(vec!["user-1"]),
            configs_permission: allow_users(vec![]),
            transfer_permission: AllowDTO {
                auth_scope: AuthScopeDTO::Authenticated,
                users: vec![],
                user_groups: vec!["group-1".to_string()],
            },
            configs_request_policy: None,
            transfer_request_policy: Some(RequestPolicyRuleDTO::QuorumPercentage(
                QuorumPercentageDTO {
                    approvers: UserSpecifierDTO::Any,
                    min_approved: 51,
                },
            )),
        },
    ));
    assert_eq!(intent, "Create request: Add account");
    assert_eq!(field(&fields, "Name"), "Operations");
    assert_eq!(field(&fields, "Assets"), format!("ICP ({ICP_ASSET_ID})"));
    assert_eq!(
        field(&fields, "Read access"),
        "restricted; users: user-1; groups: none"
    );
    assert_eq!(
        field(&fields, "Transfer access"),
        "any station user; users: none; groups: group-1"
    );
    assert_eq!(field(&fields, "Transfer policy"), "51% of any user");
    assert_eq!(field(&fields, "Config policy"), "none");

    let (_, fields) = describe_operation(RequestOperationInput::EditAccount(
        EditAccountOperationInput {
            account_id: "account-1".to_string(),
            name: Some("Ops".to_string()),
            change_assets: Some(ChangeAssets::Change {
                add_assets: vec![ICP_ASSET_ID.to_string()],
                remove_assets: vec![],
            }),
            read_permission: None,
            configs_permission: None,
            transfer_permission: Some(allow_users(vec!["user-2"])),
            configs_request_policy: Some(RequestPolicyRuleInput::Remove),
            transfer_request_policy: Some(RequestPolicyRuleInput::Set(quorum_rule(2))),
        },
    ));
    assert_eq!(field(&fields, "Account"), "account-1");
    assert_eq!(field(&fields, "New name"), "Ops");
    assert_eq!(
        field(&fields, "Add assets"),
        format!("ICP ({ICP_ASSET_ID})")
    );
    assert_eq!(field(&fields, "Remove assets"), "none");
    assert_eq!(
        field(&fields, "Transfer access"),
        "restricted; users: user-2; groups: none"
    );
    assert_eq!(
        field(&fields, "Transfer policy"),
        "2 of users in groups admin-group"
    );
    assert_eq!(field(&fields, "Config policy"), "remove");
    assert!(!fields.iter().any(|(label, _)| label == "Read access"));
}

#[test]
fn describes_address_book_operations() {
    let (_, fields) = describe_operation(RequestOperationInput::AddAddressBookEntry(
        AddAddressBookEntryOperationInput {
            address_owner: "Auditor".to_string(),
            address: "abcd".to_string(),
            address_format: "icp_account_identifier".to_string(),
            blockchain: "icp".to_string(),
            metadata: vec![],
            labels: vec!["vendor".to_string()],
        },
    ));
    assert_eq!(field(&fields, "Owner"), "Auditor");
    assert_eq!(field(&fields, "Address"), "abcd");
    assert_eq!(field(&fields, "Labels"), "\"vendor\"");

    let (_, fields) = describe_operation(RequestOperationInput::EditAddressBookEntry(
        EditAddressBookEntryOperationInput {
            address_book_entry_id: "entry-1".to_string(),
            address_owner: None,
            labels: None,
            change_metadata: Some(ChangeMetadataDTO::RemoveKeys(vec!["kyc".to_string()])),
        },
    ));
    assert_eq!(field(&fields, "Entry"), "entry-1");
    assert_eq!(field(&fields, "Metadata"), "remove keys \"kyc\"");

    let (intent, fields) = describe_operation(RequestOperationInput::RemoveAddressBookEntry(
        RemoveAddressBookEntryOperationInput {
            address_book_entry_id: "entry-1".to_string(),
        },
    ));
    assert_eq!(intent, "Create request: Remove address book entry");
    assert_eq!(field(&fields, "Entry"), "entry-1");
}

#[test]
fn describes_user_and_group_operations() {
    let identity = Principal::from_slice(&[3; 29]);

    let (_, fields) = describe_operation(RequestOperationInput::AddUser(AddUserOperationInput {
        name: "Bob".to_string(),
        identities: vec![identity],
        groups: vec!["admin-group".to_string()],
        status: UserStatusDTO::Active,
    }));
    assert_eq!(field(&fields, "Name"), "Bob");
    assert_eq!(field(&fields, "Identities"), identity.to_text());
    assert_eq!(field(&fields, "Groups"), "admin-group");
    assert_eq!(field(&fields, "Status"), "active");

    let (_, fields) = describe_operation(RequestOperationInput::EditUser(EditUserOperationInput {
        id: "user-1".to_string(),
        name: None,
        identities: Some(vec![]),
        groups: None,
        status: Some(UserStatusDTO::Inactive),
        cancel_pending_requests: Some(true),
    }));
    assert_eq!(field(&fields, "User"), "user-1");
    assert_eq!(field(&fields, "Identities"), "none");
    assert_eq!(field(&fields, "Status"), "inactive");
    assert_eq!(field(&fields, "Cancel pending requests"), "yes");

    let (_, fields) = describe_operation(RequestOperationInput::AddUserGroup(
        AddUserGroupOperationInput {
            name: "Finance".to_string(),
        },
    ));
    assert_eq!(field(&fields, "Name"), "Finance");

    let (_, fields) = describe_operation(RequestOperationInput::EditUserGroup(
        EditUserGroupOperationInput {
            user_group_id: "group-1".to_string(),
            name: "Treasury".to_string(),
        },
    ));
    assert_eq!(field(&fields, "Group"), "group-1");
    assert_eq!(field(&fields, "New name"), "Treasury");

    let (_, fields) = describe_operation(RequestOperationInput::RemoveUserGroup(
        RemoveUserGroupOperationInput {
            user_group_id: "group-1".to_string(),
        },
    ));
    assert_eq!(field(&fields, "Group"), "group-1");
}

#[test]
fn describes_system_operations() {
    let module = vec![0, 97, 115, 109, 1, 0, 0, 0];
    let (intent, fields) = describe_operation(RequestOperationInput::SystemUpgrade(
        SystemUpgradeOperationInputDTO {
            target: SystemUpgradeTargetDTO::UpgradeStation,
            module: module.clone(),
            module_extra_chunks: None,
            arg: Some(vec![1, 2, 3]),
            take_backup_snapshot: Some(true),
        },
    ));
    assert_eq!(intent, "Create request: System upgrade");
    assert_eq!(field(&fields, "Target"), "Station");
    assert_eq!(
        field(&fields, "Module hash"),
        hex::encode(Sha256::digest(&module))
    );
    assert_eq!(
        field(&fields, "Argument hash"),
        hex::encode(Sha256::digest([1, 2, 3]))
    );
    assert_eq!(field(&fields, "Backup snapshot"), "yes");

    // With extra chunks, the module hash is the hash of the whole module.
    let (_, fields) = describe_operation(RequestOperationInput::SystemUpgrade(
        SystemUpgradeOperationInputDTO {
            target: SystemUpgradeTargetDTO::UpgradeUpgrader,
            module: vec![],
            module_extra_chunks: Some(WasmModuleExtraChunks {
                store_canister: principal(),
                extra_chunks_key: "upgrader-1".to_string(),
                wasm_module_hash: vec![0xab; 32],
            }),
            arg: None,
            take_backup_snapshot: None,
        },
    ));
    assert_eq!(field(&fields, "Target"), "Upgrader");
    assert_eq!(field(&fields, "Module hash"), "ab".repeat(32));
    assert_eq!(field(&fields, "Argument hash"), "none");
    assert_eq!(field(&fields, "Backup snapshot"), "no");
    assert_eq!(
        field(&fields, "Module chunks"),
        format!("stored in {STATION_CANISTER} under key upgrader-1")
    );

    let (_, fields) = describe_operation(RequestOperationInput::SystemRestore(
        SystemRestoreOperationInput {
            target: SystemRestoreTargetDTO::RestoreStation,
            snapshot_id: "0a0b".to_string(),
        },
    ));
    assert_eq!(field(&fields, "Target"), "Station");
    assert_eq!(field(&fields, "Snapshot"), "0a0b");

    let (_, fields) = describe_operation(RequestOperationInput::SetDisasterRecovery(
        SetDisasterRecoveryOperationInput {
            committee: Some(DisasterRecoveryCommitteeDTO {
                user_group_id: "group-1".to_string(),
                quorum: 3,
            }),
        },
    ));
    assert_eq!(field(&fields, "Committee"), "user group group-1, quorum 3");

    let (_, fields) = describe_operation(RequestOperationInput::ManageSystemInfo(
        ManageSystemInfoOperationInput {
            name: Some("Main station".to_string()),
            cycle_obtain_strategy: Some(CycleObtainStrategyInput::MintFromNativeToken {
                account_id: "account-1".to_string(),
            }),
            max_station_backup_snapshots: Some(2),
            max_upgrader_backup_snapshots: None,
        },
    ));
    assert_eq!(field(&fields, "New name"), "Main station");
    assert_eq!(
        field(&fields, "Cycles source"),
        "mint from ICP of account account-1"
    );
    assert_eq!(field(&fields, "Max station snapshots"), "2");
}

#[test]
fn describes_external_canister_calls_with_the_argument_hash() {
    let arg = Encode!(&"hello").unwrap();
    let (intent, fields) = describe_operation(RequestOperationInput::CallExternalCanister(
        CallExternalCanisterOperationInput {
            validation_method: Some(CanisterMethodDTO {
                canister_id: principal(),
                method_name: "validate_transfer".to_string(),
            }),
            execution_method: CanisterMethodDTO {
                canister_id: principal(),
                method_name: "transfer".to_string(),
            },
            arg: Some(arg.clone()),
            execution_method_cycles: Some(2_000_000_000_000),
        },
    ));

    assert_eq!(intent, "Create request: Call external canister");
    assert_eq!(field(&fields, "Canister"), STATION_CANISTER);
    assert_eq!(field(&fields, "Method"), "transfer");
    assert_eq!(
        field(&fields, "Argument hash"),
        hex::encode(Sha256::digest(&arg))
    );
    assert_eq!(
        field(&fields, "Attached cycles"),
        "2 TC (2000000000000 cycles)"
    );
    assert_eq!(
        field(&fields, "Validation method"),
        format!("\"validate_transfer\" on {STATION_CANISTER}")
    );
}

#[test]
fn describes_external_canister_management_operations() {
    let module = vec![0, 97, 115, 109];
    let (_, fields) = describe_operation(RequestOperationInput::ChangeExternalCanister(
        ChangeExternalCanisterOperationInput {
            canister_id: principal(),
            mode: CanisterInstallMode::Upgrade(Some(CanisterUpgradeOptionsInput {
                wasm_memory_persistence: Some(station_api::WasmMemoryPersistence::Keep),
                skip_pre_upgrade: Some(false),
            })),
            module: module.clone(),
            module_extra_chunks: None,
            arg: None,
        },
    ));
    assert_eq!(field(&fields, "Canister"), STATION_CANISTER);
    assert_eq!(
        field(&fields, "Mode"),
        "upgrade (wasm memory: keep, skip pre-upgrade: no)"
    );
    assert_eq!(
        field(&fields, "Module hash"),
        hex::encode(Sha256::digest(&module))
    );
    assert_eq!(field(&fields, "Argument hash"), "none");

    let (_, fields) = describe_operation(RequestOperationInput::FundExternalCanister(
        FundExternalCanisterOperationInput {
            canister_id: principal(),
            kind: FundExternalCanisterOperationKindDTO::Send(FundExternalCanisterSendCyclesInput {
                cycles: 500_000_000_000,
            }),
        },
    ));
    assert_eq!(field(&fields, "Cycles"), "0.5 TC (500000000000 cycles)");

    let (_, fields) = describe_operation(RequestOperationInput::MonitorExternalCanister(
        MonitorExternalCanisterOperationInput {
            canister_id: principal(),
            kind: MonitorExternalCanisterOperationKindDTO::Start(
                MonitorExternalCanisterStartInput {
                    funding_strategy: MonitorExternalCanisterStrategyDTO::BelowThreshold(
                        MonitoringExternalCanisterCyclesThresholdInput {
                            fund_cycles: 1_000_000_000_000,
                            min_cycles: 100_000_000_000,
                        },
                    ),
                    cycle_obtain_strategy: None,
                },
            ),
        },
    ));
    assert_eq!(field(&fields, "Action"), "start monitoring");
    assert_eq!(
        field(&fields, "Funding"),
        "fund 1 TC (1000000000000 cycles) when below 0.1 TC (100000000000 cycles)"
    );
    assert_eq!(field(&fields, "Cycles source"), "station default");

    let (_, fields) = describe_operation(RequestOperationInput::SnapshotExternalCanister(
        SnapshotExternalCanisterOperationInput {
            canister_id: principal(),
            replace_snapshot: Some("0102".to_string()),
            force: false,
        },
    ));
    assert_eq!(field(&fields, "Replace snapshot"), "0102");
    assert_eq!(field(&fields, "Force"), "no");

    let (_, fields) = describe_operation(RequestOperationInput::RestoreExternalCanister(
        RestoreExternalCanisterOperationInput {
            canister_id: principal(),
            snapshot_id: "0102".to_string(),
        },
    ));
    assert_eq!(field(&fields, "Snapshot"), "0102");

    let (_, fields) = describe_operation(RequestOperationInput::PruneExternalCanister(
        PruneExternalCanisterOperationInput {
            canister_id: principal(),
            prune: PruneExternalCanisterResourceDTO::ChunkStore,
        },
    ));
    assert_eq!(field(&fields, "Prune"), "chunk store");
}

#[test]
fn describes_external_canister_creation_and_configuration() {
    let (_, fields) = describe_operation(RequestOperationInput::CreateExternalCanister(
        CreateExternalCanisterOperationInput {
            kind: CreateExternalCanisterOperationKindDTO::CreateNew(
                CreateExternalCanisterOperationKindCreateNewDTO {
                    initial_cycles: Some(3_000_000_000_000),
                    subnet_selection: None,
                },
            ),
            name: "Frontend".to_string(),
            description: None,
            labels: None,
            metadata: None,
            permissions: ExternalCanisterPermissionsDTO {
                read: allow_users(vec![]),
                change: allow_users(vec!["user-1"]),
                calls: vec![ExternalCanisterCallPermissionDTO {
                    allow: allow_users(vec!["user-2"]),
                    validation_method: ValidationMethodResourceTargetDTO::No,
                    execution_method: "upload".to_string(),
                }],
            },
            request_policies: ExternalCanisterRequestPoliciesCreateInput {
                change: vec![ExternalCanisterChangeRequestPolicyRuleInput {
                    policy_id: None,
                    rule: quorum_rule(1),
                }],
                calls: vec![ExternalCanisterCallRequestPolicyRuleInput {
                    policy_id: None,
                    rule: RequestPolicyRuleDTO::AutoApproved,
                    validation_method: ValidationMethodResourceTargetDTO::No,
                    execution_method: "upload".to_string(),
                }],
            },
        },
    ));
    assert_eq!(field(&fields, "Kind"), "create a new canister");
    assert_eq!(
        field(&fields, "Initial cycles"),
        "3 TC (3000000000000 cycles)"
    );
    assert_eq!(
        field(&fields, "Call access"),
        "method \"upload\" (validation: none): restricted; users: user-2; groups: none"
    );
    assert_eq!(
        field(&fields, "Change policies"),
        "1 of users in groups admin-group"
    );
    assert_eq!(
        field(&fields, "Call policies"),
        "method \"upload\" (validation: none): auto-approved"
    );

    let (_, fields) = describe_operation(RequestOperationInput::CreateExternalCanister(
        CreateExternalCanisterOperationInput {
            kind: CreateExternalCanisterOperationKindDTO::AddExisting(
                CreateExternalCanisterOperationKindAddExistingDTO {
                    canister_id: principal(),
                },
            ),
            name: "Ledger".to_string(),
            description: None,
            labels: None,
            metadata: None,
            permissions: ExternalCanisterPermissionsDTO {
                read: allow_users(vec![]),
                change: allow_users(vec![]),
                calls: vec![],
            },
            request_policies: ExternalCanisterRequestPoliciesCreateInput {
                change: vec![],
                calls: vec![],
            },
        },
    ));
    assert_eq!(field(&fields, "Kind"), "add an existing canister");
    assert_eq!(field(&fields, "Canister"), STATION_CANISTER);
    assert_eq!(field(&fields, "Call access"), "none");

    let (_, fields) = describe_operation(RequestOperationInput::ConfigureExternalCanister(
        ConfigureExternalCanisterOperationInput {
            canister_id: principal(),
            kind: ConfigureExternalCanisterOperationKindDTO::Settings(
                ConfigureExternalCanisterSettingsInput {
                    name: None,
                    description: None,
                    labels: None,
                    change_metadata: None,
                    state: None,
                    permissions: Some(ExternalCanisterPermissionsUpdateInput {
                        read: None,
                        change: None,
                        calls: Some(ExternalCanisterChangeCallPermissionsInput::ReplaceAllBy(
                            vec![],
                        )),
                    }),
                    request_policies: Some(ExternalCanisterRequestPoliciesUpdateInput {
                        change: None,
                        calls: Some(
                            ExternalCanisterChangeCallRequestPoliciesInput::RemoveByPolicyIds(
                                vec!["policy-1".to_string()],
                            ),
                        ),
                    }),
                },
            ),
        },
    ));
    assert_eq!(field(&fields, "Action"), "update station settings");
    assert_eq!(field(&fields, "Call access"), "replace all with: none");
    assert_eq!(field(&fields, "Call policies"), "remove policies policy-1");

    let controller = Principal::from_slice(&[4; 29]);
    let (_, fields) = describe_operation(RequestOperationInput::ConfigureExternalCanister(
        ConfigureExternalCanisterOperationInput {
            canister_id: principal(),
            kind: ConfigureExternalCanisterOperationKindDTO::NativeSettings(
                DefiniteCanisterSettingsInput {
                    controllers: Some(vec![controller]),
                    compute_allocation: None,
                    memory_allocation: None,
                    freezing_threshold: Some(Nat::from(2_592_000u64)),
                    reserved_cycles_limit: None,
                    log_visibility: None,
                    wasm_memory_limit: None,
                },
            ),
        },
    ));
    assert_eq!(field(&fields, "Action"), "update canister settings");
    assert_eq!(field(&fields, "Controllers"), controller.to_text());
    assert_eq!(field(&fields, "Freezing threshold"), "2592000");

    let (_, fields) = describe_operation(RequestOperationInput::ConfigureExternalCanister(
        ConfigureExternalCanisterOperationInput {
            canister_id: principal(),
            kind: ConfigureExternalCanisterOperationKindDTO::Delete,
        },
    ));
    assert_eq!(field(&fields, "Action"), "delete the canister");
}

#[test]
fn describes_permission_and_policy_operations() {
    let (intent, fields) = describe_operation(RequestOperationInput::EditPermission(
        EditPermissionOperationInput {
            resource: station_api::ResourceDTO::Account(
                station_api::AccountResourceActionDTO::Transfer(station_api::ResourceIdDTO::Id(
                    "account-1".to_string(),
                )),
            ),
            auth_scope: Some(AuthScopeDTO::Public),
            users: Some(vec!["user-1".to_string(), "user-2".to_string()]),
            user_groups: None,
        },
    ));
    assert_eq!(intent, "Create request: Edit permission");
    assert_eq!(
        field(&fields, "Resource"),
        "Account(Transfer(Id(account-1)))"
    );
    assert_eq!(field(&fields, "Access"), "anyone");
    assert_eq!(field(&fields, "Users"), "user-1, user-2");
    assert!(!fields.iter().any(|(label, _)| label == "Groups"));

    let (_, fields) = describe_operation(RequestOperationInput::AddRequestPolicy(
        AddRequestPolicyOperationInput {
            specifier: RequestSpecifierDTO::Transfer(ResourceIdsDTO::Any),
            rule: RequestPolicyRuleDTO::AnyOf(vec![
                RequestPolicyRuleDTO::AllowListed,
                RequestPolicyRuleDTO::Not(Box::new(quorum_rule(2))),
                RequestPolicyRuleDTO::NamedRule("rule-1".to_string()),
            ]),
        },
    ));
    assert_eq!(field(&fields, "Applies to"), "Transfer (accounts: any)");
    assert_eq!(
        field(&fields, "Rule"),
        "any of (destination in the address book; not (2 of users in groups admin-group); named rule rule-1)"
    );

    let (_, fields) = describe_operation(RequestOperationInput::EditRequestPolicy(
        EditRequestPolicyOperationInput {
            policy_id: "policy-1".to_string(),
            specifier: Some(RequestSpecifierDTO::SystemUpgrade),
            rule: None,
        },
    ));
    assert_eq!(field(&fields, "Policy"), "policy-1");
    assert_eq!(field(&fields, "Applies to"), "System upgrade");
    assert!(!fields.iter().any(|(label, _)| label == "Rule"));

    let (_, fields) = describe_operation(RequestOperationInput::RemoveRequestPolicy(
        RemoveRequestPolicyOperationInput {
            policy_id: "policy-1".to_string(),
        },
    ));
    assert_eq!(field(&fields, "Policy"), "policy-1");
}

#[test]
fn describes_asset_and_named_rule_operations() {
    let (_, fields) = describe_operation(RequestOperationInput::AddAsset(AddAssetOperationInput {
        name: "Bitcoin".to_string(),
        blockchain: "icp".to_string(),
        standards: vec!["icrc1".to_string()],
        symbol: "ckBTC".to_string(),
        decimals: 8,
        metadata: vec![],
    }));
    assert_eq!(field(&fields, "Symbol"), "ckBTC");
    assert_eq!(field(&fields, "Decimals"), "8");
    assert_eq!(field(&fields, "Standards"), "\"icrc1\"");

    let (_, fields) =
        describe_operation(RequestOperationInput::EditAsset(EditAssetOperationInput {
            asset_id: ICP_ASSET_ID.to_string(),
            name: None,
            blockchain: None,
            standards: None,
            symbol: Some("XICP".to_string()),
            change_metadata: None,
        }));
    assert_eq!(field(&fields, "Asset"), format!("ICP ({ICP_ASSET_ID})"));
    assert_eq!(field(&fields, "New symbol"), "XICP");

    let (_, fields) = describe_operation(RequestOperationInput::RemoveAsset(
        RemoveAssetOperationInput {
            asset_id: ICP_ASSET_ID.to_string(),
        },
    ));
    assert_eq!(field(&fields, "Asset"), format!("ICP ({ICP_ASSET_ID})"));

    let (_, fields) = describe_operation(RequestOperationInput::AddNamedRule(
        AddNamedRuleOperationInput {
            name: "Two admins".to_string(),
            description: None,
            rule: quorum_rule(2),
        },
    ));
    assert_eq!(field(&fields, "Name"), "Two admins");
    assert_eq!(field(&fields, "Rule"), "2 of users in groups admin-group");

    let (_, fields) = describe_operation(RequestOperationInput::EditNamedRule(
        EditNamedRuleOperationInput {
            named_rule_id: "rule-1".to_string(),
            name: None,
            description: Some(None),
            rule: Some(RequestPolicyRuleDTO::AutoApproved),
        },
    ));
    assert_eq!(field(&fields, "Named rule"), "rule-1");
    assert_eq!(field(&fields, "Description"), "remove");
    assert_eq!(field(&fields, "Rule"), "auto-approved");

    let (_, fields) = describe_operation(RequestOperationInput::RemoveNamedRule(
        RemoveNamedRuleOperationInput {
            named_rule_id: "rule-1".to_string(),
        },
    ));
    assert_eq!(field(&fields, "Named rule"), "rule-1");
}

#[test]
fn rejects_rules_nested_too_deeply() {
    let ctx = setup();
    let mut rule = RequestPolicyRuleDTO::AutoApproved;
    for _ in 0..operation::MAX_RULE_DEPTH {
        rule = RequestPolicyRuleDTO::Not(Box::new(rule));
    }
    let arg = Encode!(&create_request_input(
        RequestOperationInput::AddRequestPolicy(AddRequestPolicyOperationInput {
            specifier: RequestSpecifierDTO::AddUser,
            rule,
        })
    ))
    .unwrap();

    let result = ctx
        .service
        .consent_message(&consent_request("create_request", arg, None), &ctx.user_ctx);

    assert!(matches!(
        result,
        Err(ConsentMessageError::UnsupportedCanisterCall { .. })
    ));
}

#[test]
fn describes_large_system_upgrade_modules() {
    let module = vec![7u8; MAX_CONSENT_MESSAGE_ARG_SIZE - 4096];
    let (_, fields) = describe_operation(RequestOperationInput::SystemUpgrade(
        SystemUpgradeOperationInputDTO {
            target: SystemUpgradeTargetDTO::UpgradeStation,
            module: module.clone(),
            module_extra_chunks: None,
            arg: None,
            take_backup_snapshot: None,
        },
    ));

    assert_eq!(
        field(&fields, "Module hash"),
        hex::encode(Sha256::digest(&module))
    );
}

#[test]
fn neutralizes_caller_text_in_titles() {
    let mut input = create_request_input(RequestOperationInput::Transfer(transfer_input()));
    input.title = Some("Refund\u{202E}9999\nTo: attacker".to_string());
    let ctx = setup();

    let display = fields_display(
        &ctx,
        &ctx.user_ctx,
        "create_request",
        Encode!(&input).unwrap(),
    )
    .unwrap();
    let fields = field_texts(&display);

    assert_eq!(
        field(&fields, "Title"),
        "Refund\\u{202E}9999\\u{000A}To: attacker"
    );
}

#[test]
fn hardware_wallet_methods_fit_the_method_name_limit() {
    assert_eq!(
        HARDWARE_WALLET_METHODS,
        ["create_request", "approve_request", "cancel_request"]
    );
    for method in HARDWARE_WALLET_METHODS {
        assert!(
            method.len() <= HARDWARE_WALLET_MAX_METHOD_NAME_LEN,
            "{method}"
        );
        assert!(CONSENT_MESSAGE_METHODS.contains(&method), "{method}");
    }
    // The original name does not fit, which is why `approve_request` exists.
    assert!("submit_request_approval".len() > HARDWARE_WALLET_MAX_METHOD_NAME_LEN);
}

#[test]
fn describes_approve_request_like_submit_request_approval() {
    let ctx = setup();
    let request = store_request(&ctx, mock_request().operation);

    for decision in [
        RequestApprovalStatusDTO::Approved,
        RequestApprovalStatusDTO::Rejected,
    ] {
        let arg = Encode!(&SubmitRequestApprovalInput {
            decision,
            request_id: Uuid::from_bytes(request.id).hyphenated().to_string(),
            reason: Some("Checked".to_string()),
        })
        .unwrap();

        for device_spec in [None, Some(Icrc21DeviceSpec::FieldsDisplay)] {
            let approve = ctx
                .service
                .consent_message(
                    &consent_request("approve_request", arg.clone(), device_spec.clone()),
                    &ctx.user_ctx,
                )
                .unwrap();
            let submit = ctx
                .service
                .consent_message(
                    &consent_request("submit_request_approval", arg.clone(), device_spec),
                    &ctx.user_ctx,
                )
                .unwrap();
            assert_eq!(approve, submit);
        }
    }

    let arg = Encode!(&SubmitRequestApprovalInput {
        decision: RequestApprovalStatusDTO::Approved,
        request_id: Uuid::from_bytes(request.id).hyphenated().to_string(),
        reason: None,
    })
    .unwrap();
    let display = fields_display(&ctx, &ctx.user_ctx, "approve_request", arg).unwrap();
    assert_eq!(display.intent, "Approve request");
    assert_eq!(field(&field_texts(&display), "Title"), "Pay the auditors");
}

#[test]
fn describes_request_approval_with_the_stored_request() {
    let ctx = setup();
    let request = store_request(&ctx, mock_request().operation);
    let request_id = Uuid::from_bytes(request.id).hyphenated().to_string();

    let arg = Encode!(&SubmitRequestApprovalInput {
        decision: RequestApprovalStatusDTO::Approved,
        request_id: request_id.clone(),
        reason: Some("Checked the invoice".to_string()),
    })
    .unwrap();
    let display = fields_display(&ctx, &ctx.user_ctx, "submit_request_approval", arg).unwrap();
    let fields = field_texts(&display);

    assert_eq!(display.intent, "Approve request");
    assert_eq!(
        fields[..5],
        [
            ("Request ID".to_string(), request_id.clone()),
            ("Title".to_string(), "Pay the auditors".to_string()),
            ("Decision".to_string(), "approve".to_string()),
            ("Reason".to_string(), "Checked the invoice".to_string()),
            ("Operation".to_string(), "Transfer".to_string()),
        ]
    );
    // The amount uses the asset recorded in the request.
    assert_eq!(field(&fields, "Amount"), "0.000001 ICP");
    assert_eq!(field(&fields, "To"), "0x1234");
    assert_eq!(field(&fields, "Requested by"), "Alice");

    let arg = Encode!(&SubmitRequestApprovalInput {
        decision: RequestApprovalStatusDTO::Rejected,
        request_id,
        reason: None,
    })
    .unwrap();
    let display = fields_display(&ctx, &ctx.user_ctx, "submit_request_approval", arg).unwrap();
    let fields = field_texts(&display);

    assert_eq!(display.intent, "Reject request");
    assert_eq!(field(&fields, "Decision"), "reject");
    assert!(!fields.iter().any(|(label, _)| label == "Reason"));
}

#[test]
fn describes_the_schedule_of_the_stored_request() {
    let ctx = setup();
    let mut request = store_request(&ctx, mock_request().operation);
    request.summary = Some("Quarterly audit".to_string());
    request.execution_plan = RequestExecutionPlan::Scheduled {
        // 2030-01-01T00:00:00Z
        execution_time: 1_893_456_000_000_000_000,
    };
    // 2030-01-02T00:00:00Z
    request.expiration_dt = 1_893_542_400_000_000_000;
    REQUEST_REPOSITORY.insert(request.to_key(), request.clone());
    let request_id = Uuid::from_bytes(request.id).hyphenated().to_string();

    let approval = Encode!(&SubmitRequestApprovalInput {
        decision: RequestApprovalStatusDTO::Approved,
        request_id: request_id.clone(),
        reason: None,
    })
    .unwrap();
    let cancellation = Encode!(&CancelRequestInput {
        request_id,
        reason: None,
    })
    .unwrap();

    for (method, arg) in [
        ("submit_request_approval", approval),
        ("cancel_request", cancellation),
    ] {
        let fields = field_texts(&fields_display(&ctx, &ctx.user_ctx, method, arg).unwrap());
        assert_eq!(field(&fields, "Summary"), "Quarterly audit");
        assert!(
            field(&fields, "Execution")
                .starts_with("once approved, not before 2030-01-01T00:00:00"),
            "{fields:?}"
        );
        assert!(
            field(&fields, "Expires").starts_with("2030-01-02T00:00:00"),
            "{fields:?}"
        );
    }
}

#[test]
fn describes_the_validated_argument_of_stored_external_calls() {
    let ctx = setup();
    let canister_id = principal();
    let request = store_request(
        &ctx,
        RequestOperation::CallExternalCanister(CallExternalCanisterOperation {
            input: CallInputModel {
                validation_method: Some(CanisterMethod {
                    canister_id,
                    method_name: "validate_transfer".to_string(),
                }),
                execution_method: CanisterMethod {
                    canister_id,
                    method_name: "transfer".to_string(),
                },
                arg: Some(vec![1, 2, 3]),
                execution_method_cycles: None,
            },
            arg_checksum: Some(vec![0xab; 32]),
            arg_rendering: Some("Send 5 tokens to alice".to_string()),
            execution_method_reply: None,
        }),
    );

    let arg = Encode!(&SubmitRequestApprovalInput {
        decision: RequestApprovalStatusDTO::Approved,
        request_id: Uuid::from_bytes(request.id).hyphenated().to_string(),
        reason: None,
    })
    .unwrap();
    let fields =
        field_texts(&fields_display(&ctx, &ctx.user_ctx, "submit_request_approval", arg).unwrap());

    assert_eq!(field(&fields, "Method"), "transfer");
    assert_eq!(field(&fields, "Argument hash"), "ab".repeat(32));
    assert_eq!(
        field(&fields, "Argument (validated)"),
        "Send 5 tokens to alice"
    );
    assert_eq!(
        field(&fields, "Validation method"),
        format!("\"validate_transfer\" on {STATION_CANISTER}")
    );
}

#[test]
fn quotes_method_names_so_they_cannot_add_list_entries() {
    let spoofed =
        "v on aaaaa-aa): restricted; users: none; groups: none; method \"safe\" (validation: none";
    let (_, fields) = describe_operation(RequestOperationInput::EditPermission(
        EditPermissionOperationInput {
            resource: station_api::ResourceDTO::ExternalCanister(
                station_api::ExternalCanisterResourceActionDTO::Call(
                    station_api::CallExternalCanisterResourceTargetDTO {
                        validation_method: ValidationMethodResourceTargetDTO::ValidationMethod(
                            CanisterMethodDTO {
                                canister_id: principal(),
                                method_name: spoofed.to_string(),
                            },
                        ),
                        execution_method:
                            station_api::ExecutionMethodResourceTargetDTO::ExecutionMethod(
                                CanisterMethodDTO {
                                    canister_id: principal(),
                                    method_name: "transfer".to_string(),
                                },
                            ),
                    },
                ),
            ),
            auth_scope: None,
            users: None,
            user_groups: None,
        },
    ));

    // The whole method name stays inside one quoted value (backslashes are doubled by the
    // fields display).
    assert_eq!(
        field(&fields, "Resource"),
        format!(
            "ExternalCanister(Call(execution: \"transfer\" on {STATION_CANISTER}, validation: \"v on aaaaa-aa): restricted; users: none; groups: none; method \\\\\"safe\\\\\" (validation: none\" on {STATION_CANISTER}))"
        )
    );
}

#[test]
fn describes_request_approval_of_system_upgrade_with_the_stored_hash() {
    let ctx = setup();
    let request = store_request(
        &ctx,
        RequestOperation::SystemUpgrade(SystemUpgradeOperation {
            module_checksum: vec![0xcd; 32],
            arg_checksum: None,
            take_backup_snapshot: Some(true),
            input: SystemUpgradeOperationInput {
                target: SystemUpgradeTarget::UpgradeStation,
                module: vec![],
                module_extra_chunks: None,
                arg: None,
                take_backup_snapshot: Some(true),
            },
        }),
    );

    let arg = Encode!(&SubmitRequestApprovalInput {
        decision: RequestApprovalStatusDTO::Approved,
        request_id: Uuid::from_bytes(request.id).hyphenated().to_string(),
        reason: None,
    })
    .unwrap();
    let fields =
        field_texts(&fields_display(&ctx, &ctx.user_ctx, "submit_request_approval", arg).unwrap());

    assert_eq!(field(&fields, "Operation"), "System upgrade");
    assert_eq!(field(&fields, "Module hash"), "cd".repeat(32));
    assert_eq!(field(&fields, "Argument hash"), "none");
    assert_eq!(field(&fields, "Backup snapshot"), "yes");
}

#[test]
fn fails_for_requests_that_do_not_exist() {
    let ctx = setup();

    for request_id in [
        Uuid::new_v4().hyphenated().to_string(),
        "not-a-uuid".to_string(),
    ] {
        let arg = Encode!(&SubmitRequestApprovalInput {
            decision: RequestApprovalStatusDTO::Approved,
            request_id,
            reason: None,
        })
        .unwrap();

        let result = ctx.service.consent_message(
            &consent_request("submit_request_approval", arg, None),
            &ctx.user_ctx,
        );

        assert!(
            matches!(
                result,
                Err(ConsentMessageError::UnsupportedCanisterCall { .. })
            ),
            "{result:?}"
        );
    }
}

/// The approval and cancellation calls of a request, as (method, argument) pairs.
fn request_calls(request_id: &str) -> Vec<(&'static str, Vec<u8>)> {
    vec![
        (
            "submit_request_approval",
            Encode!(&SubmitRequestApprovalInput {
                decision: RequestApprovalStatusDTO::Approved,
                request_id: request_id.to_string(),
                reason: None,
            })
            .unwrap(),
        ),
        (
            "approve_request",
            Encode!(&SubmitRequestApprovalInput {
                decision: RequestApprovalStatusDTO::Rejected,
                request_id: request_id.to_string(),
                reason: None,
            })
            .unwrap(),
        ),
        (
            "cancel_request",
            Encode!(&CancelRequestInput {
                request_id: request_id.to_string(),
                reason: None,
            })
            .unwrap(),
        ),
    ]
}

fn assert_unavailable(result: Result<Icrc21ConsentInfo, ConsentMessageError>) {
    match result {
        Err(ConsentMessageError::ConsentMessageUnavailable { reason }) => {
            assert!(!reason.contains("Pay the auditors"));
            // The error tells the signer how to get the message.
            assert!(
                reason.contains("Fetch this consent message anonymously while the request awaits approval, or with a principal that can read the request"),
                "{reason}"
            );
        }
        result => panic!("expected the message to be unavailable, got {result:?}"),
    }
}

#[test]
fn does_not_disclose_requests_to_callers_that_cannot_read_them() {
    let ctx = setup();
    let mut request = store_request(&ctx, mock_request().operation);
    let request_id = Uuid::from_bytes(request.id).hyphenated().to_string();

    let other_principal = Principal::from_slice(&[8; 29]);
    let mut other_user = mock_user();
    other_user.identities = vec![other_principal];
    USER_REPOSITORY.insert(other_user.to_key(), other_user);

    // Authenticated principals need read access, even while the request is open.
    for (method, arg) in request_calls(&request_id) {
        assert_unavailable(ctx.service.consent_message(
            &consent_request(method, arg, None),
            &CallContext::new(other_principal),
        ));
    }

    // Anonymous callers only get the message of open requests.
    for status in [
        RequestStatus::Approved,
        RequestStatus::Rejected,
        RequestStatus::Scheduled { scheduled_at: 1 },
        RequestStatus::Processing { started_at: 1 },
        RequestStatus::Completed { completed_at: 1 },
        RequestStatus::Failed { reason: None },
        RequestStatus::Cancelled { reason: None },
    ] {
        request.status = status;
        REQUEST_REPOSITORY.insert(request.to_key(), request.clone());
        for (method, arg) in request_calls(&request_id) {
            assert_unavailable(
                ctx.service
                    .consent_message(&consent_request(method, arg, None), &ctx.anonymous_ctx),
            );
        }
    }
}

#[test]
fn does_not_describe_open_requests_to_anonymous_callers_before_the_rng_is_seeded() {
    let ctx = setup();
    let request = store_request(&ctx, mock_request().operation);
    let request_id = Uuid::from_bytes(request.id).hyphenated().to_string();

    super::set_test_rng_seeded(false);
    for (method, arg) in request_calls(&request_id) {
        assert_unavailable(
            ctx.service
                .consent_message(&consent_request(method, arg, None), &ctx.anonymous_ctx),
        );
    }
    super::set_test_rng_seeded(true);
}

#[test]
fn describes_open_requests_to_anonymous_callers() {
    let ctx = setup();
    let request = store_request(&ctx, mock_request().operation);
    let request_id = Uuid::from_bytes(request.id).hyphenated().to_string();
    let requester_identities: Vec<String> =
        ctx.user.identities.iter().map(|id| id.to_text()).collect();

    for (method, arg) in request_calls(&request_id) {
        let anonymous =
            field_texts(&fields_display(&ctx, &ctx.anonymous_ctx, method, arg.clone()).unwrap());
        let reader = field_texts(&fields_display(&ctx, &ctx.user_ctx, method, arg).unwrap());

        assert_eq!(field(&anonymous, "Request ID"), request_id);
        assert_eq!(field(&anonymous, "Title"), "Pay the auditors");
        assert_eq!(field(&anonymous, "Amount"), "0.000001 ICP");
        // The requester is named by display name only.
        assert_eq!(field(&anonymous, "Requested by"), "Alice");
        for (_, value) in &anonymous {
            for identity in &requester_identities {
                assert!(!value.contains(identity.as_str()), "{value}");
            }
        }

        // Apart from account names, which follow the account read permission, the anonymous
        // message is the one readers get.
        let without_accounts = |fields: &[(String, String)]| -> Vec<(String, String)> {
            fields
                .iter()
                .filter(|(label, _)| !label.to_lowercase().contains("account"))
                .cloned()
                .collect()
        };
        assert_eq!(without_accounts(&anonymous), without_accounts(&reader));
    }
}

#[test]
fn shows_account_names_of_stored_requests_only_to_callers_that_can_read_the_account() {
    let ctx = setup();
    let mut account = mock_account();
    account.id = [1; 16];
    account.name = "Treasury".to_string();
    ACCOUNT_REPOSITORY.insert(account.to_key(), account);
    let request = store_request(&ctx, mock_request().operation);
    let request_id = Uuid::from_bytes(request.id).hyphenated().to_string();
    let account_id = Uuid::from_bytes([1; 16]).hyphenated().to_string();

    let controller_ctx = CallContext::new(crate::core::ic_cdk::TEST_CONTROLLER_ID);
    for (method, arg) in request_calls(&request_id) {
        let reader =
            field_texts(&fields_display(&ctx, &controller_ctx, method, arg.clone()).unwrap());
        assert_eq!(
            field(&reader, "From account"),
            format!("Treasury ({account_id})")
        );

        let anonymous =
            field_texts(&fields_display(&ctx, &ctx.anonymous_ctx, method, arg).unwrap());
        assert_eq!(field(&anonymous, "From account"), account_id);
    }
}

#[test]
fn describes_request_cancellation() {
    let ctx = setup();
    let request = store_request(&ctx, mock_request().operation);
    let request_id = Uuid::from_bytes(request.id).hyphenated().to_string();

    let arg = Encode!(&CancelRequestInput {
        request_id: request_id.clone(),
        reason: Some("Wrong amount".to_string()),
    })
    .unwrap();
    let display = fields_display(&ctx, &ctx.user_ctx, "cancel_request", arg).unwrap();
    let fields = field_texts(&display);

    assert_eq!(display.intent, "Cancel request");
    assert_eq!(field(&fields, "Request ID"), request_id);
    assert_eq!(field(&fields, "Title"), "Pay the auditors");
    assert_eq!(field(&fields, "Reason"), "Wrong amount");
    assert_eq!(field(&fields, "Operation"), "Transfer");
    assert_eq!(field(&fields, "Amount"), "0.000001 ICP");
}

#[test]
fn does_not_change_the_request() {
    let ctx = setup();
    let request = store_request(&ctx, mock_request().operation);

    let arg = Encode!(&SubmitRequestApprovalInput {
        decision: RequestApprovalStatusDTO::Approved,
        request_id: Uuid::from_bytes(request.id).hyphenated().to_string(),
        reason: None,
    })
    .unwrap();
    fields_display(&ctx, &ctx.user_ctx, "submit_request_approval", arg).unwrap();

    assert_eq!(REQUEST_REPOSITORY.get(&request.to_key()), Some(request));
}
