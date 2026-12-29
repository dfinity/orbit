//! Consent message fields describing request operations.
//!
//! Operations are described from the `create_request` argument for new requests, and from the
//! stored operation for existing requests. Both share the same renderers, so that a request is
//! described the same way when it is created and when it is approved.
use super::display::{format_cycles, ConsentMessage};
use crate::errors::ConsentMessageError;
use candid::Principal;
use orbit_essentials::cmc::SubnetSelection;
use sha2::{Digest, Sha256};
use station_api::{
    AddAccountOperationInput, AddAddressBookEntryOperationInput, AddAssetOperationInput,
    AddNamedRuleOperationInput, AddRequestPolicyOperationInput, AddUserGroupOperationInput,
    AddUserOperationInput, AllowDTO, AuthScopeDTO, CallExternalCanisterResourceTargetDTO,
    CanisterInstallMode, CanisterMethodDTO, ChangeAssets, ChangeMetadataDTO,
    ConfigureExternalCanisterOperationInput, ConfigureExternalCanisterOperationKindDTO,
    CreateExternalCanisterOperationInput, CreateExternalCanisterOperationKindDTO,
    CycleObtainStrategyInput, DefiniteCanisterSettingsInput, DisasterRecoveryCommitteeDTO,
    EditAccountOperationInput, EditAddressBookEntryOperationInput, EditAssetOperationInput,
    EditNamedRuleOperationInput, EditPermissionOperationInput, EditRequestPolicyOperationInput,
    EditUserGroupOperationInput, EditUserOperationInput, ExecutionMethodResourceTargetDTO,
    ExternalCanisterCallPermissionDTO, ExternalCanisterChangeCallPermissionsInput,
    ExternalCanisterChangeCallRequestPoliciesInput, ExternalCanisterChangeRequestPolicyRuleInput,
    ExternalCanisterIdDTO, ExternalCanisterResourceActionDTO, ExternalCanisterStateDTO,
    FundExternalCanisterOperationInput, FundExternalCanisterOperationKindDTO, LogVisibility,
    ManageSystemInfoOperationInput, MetadataDTO, MonitorExternalCanisterOperationInput,
    MonitorExternalCanisterOperationKindDTO, MonitorExternalCanisterStrategyDTO,
    PruneExternalCanisterOperationInput, PruneExternalCanisterResourceDTO,
    RemoveAddressBookEntryOperationInput, RemoveAssetOperationInput, RemoveNamedRuleOperationInput,
    RemoveRequestPolicyOperationInput, RemoveUserGroupOperationInput, RequestOperationDTO,
    RequestOperationInput, RequestPolicyRuleDTO, RequestPolicyRuleInput, RequestSpecifierDTO,
    ResourceActionDTO, ResourceDTO, ResourceIdDTO, ResourceIdsDTO, ResourceSpecifierDTO,
    RestoreExternalCanisterOperationInput, SnapshotExternalCanisterOperationInput,
    SystemRestoreOperationInput, SystemRestoreTargetDTO, SystemUpgradeTargetDTO,
    TransferOperationInput, UserSpecifierDTO, UserStatusDTO, ValidationMethodResourceTargetDTO,
    WasmMemoryPersistence,
};

/// The maximum nesting depth of request policy rules that is described.
///
/// Deeper rules are not described, so that the cost of building a consent message stays bounded.
pub const MAX_RULE_DEPTH: usize = 32;

/// The symbol and decimals of an asset, used to describe token amounts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenInfo {
    pub symbol: String,
    pub decimals: u32,
}

/// Read access to the station state needed to describe operations.
pub trait OperationLookup {
    /// Returns the symbol and decimals of the asset with the given id, if it exists.
    fn token(&self, asset_id: &str) -> Option<TokenInfo>;

    /// Returns the name of the account with the given id, if the caller can read it.
    fn account_name(&self, account_id: &str) -> Option<String>;
}

/// Returns the human readable name of the operation type of a `create_request` argument.
pub fn operation_input_label(operation: &RequestOperationInput) -> &'static str {
    match operation {
        RequestOperationInput::Transfer(_) => "Transfer",
        RequestOperationInput::AddAccount(_) => "Add account",
        RequestOperationInput::EditAccount(_) => "Edit account",
        RequestOperationInput::AddAddressBookEntry(_) => "Add address book entry",
        RequestOperationInput::EditAddressBookEntry(_) => "Edit address book entry",
        RequestOperationInput::RemoveAddressBookEntry(_) => "Remove address book entry",
        RequestOperationInput::AddUser(_) => "Add user",
        RequestOperationInput::EditUser(_) => "Edit user",
        RequestOperationInput::AddUserGroup(_) => "Add user group",
        RequestOperationInput::EditUserGroup(_) => "Edit user group",
        RequestOperationInput::RemoveUserGroup(_) => "Remove user group",
        RequestOperationInput::SystemUpgrade(_) => "System upgrade",
        RequestOperationInput::SystemRestore(_) => "System restore",
        RequestOperationInput::SetDisasterRecovery(_) => "Set disaster recovery",
        RequestOperationInput::ChangeExternalCanister(_) => "Change external canister",
        RequestOperationInput::CreateExternalCanister(_) => "Create external canister",
        RequestOperationInput::ConfigureExternalCanister(_) => "Configure external canister",
        RequestOperationInput::CallExternalCanister(_) => "Call external canister",
        RequestOperationInput::FundExternalCanister(_) => "Fund external canister",
        RequestOperationInput::MonitorExternalCanister(_) => "Monitor external canister",
        RequestOperationInput::SnapshotExternalCanister(_) => "Snapshot external canister",
        RequestOperationInput::RestoreExternalCanister(_) => "Restore external canister",
        RequestOperationInput::PruneExternalCanister(_) => "Prune external canister",
        RequestOperationInput::EditPermission(_) => "Edit permission",
        RequestOperationInput::AddRequestPolicy(_) => "Add request policy",
        RequestOperationInput::EditRequestPolicy(_) => "Edit request policy",
        RequestOperationInput::RemoveRequestPolicy(_) => "Remove request policy",
        RequestOperationInput::ManageSystemInfo(_) => "Manage system info",
        RequestOperationInput::AddAsset(_) => "Add asset",
        RequestOperationInput::EditAsset(_) => "Edit asset",
        RequestOperationInput::RemoveAsset(_) => "Remove asset",
        RequestOperationInput::AddNamedRule(_) => "Add named rule",
        RequestOperationInput::EditNamedRule(_) => "Edit named rule",
        RequestOperationInput::RemoveNamedRule(_) => "Remove named rule",
    }
}

/// Returns the human readable name of the operation type of an existing request.
pub fn operation_label(operation: &RequestOperationDTO) -> &'static str {
    match operation {
        RequestOperationDTO::Transfer(_) => "Transfer",
        RequestOperationDTO::AddAccount(_) => "Add account",
        RequestOperationDTO::EditAccount(_) => "Edit account",
        RequestOperationDTO::AddAddressBookEntry(_) => "Add address book entry",
        RequestOperationDTO::EditAddressBookEntry(_) => "Edit address book entry",
        RequestOperationDTO::RemoveAddressBookEntry(_) => "Remove address book entry",
        RequestOperationDTO::AddUser(_) => "Add user",
        RequestOperationDTO::EditUser(_) => "Edit user",
        RequestOperationDTO::AddUserGroup(_) => "Add user group",
        RequestOperationDTO::EditUserGroup(_) => "Edit user group",
        RequestOperationDTO::RemoveUserGroup(_) => "Remove user group",
        RequestOperationDTO::SystemUpgrade(_) => "System upgrade",
        RequestOperationDTO::SystemRestore(_) => "System restore",
        RequestOperationDTO::SetDisasterRecovery(_) => "Set disaster recovery",
        RequestOperationDTO::ChangeExternalCanister(_) => "Change external canister",
        RequestOperationDTO::CreateExternalCanister(_) => "Create external canister",
        RequestOperationDTO::ConfigureExternalCanister(_) => "Configure external canister",
        RequestOperationDTO::CallExternalCanister(_) => "Call external canister",
        RequestOperationDTO::FundExternalCanister(_) => "Fund external canister",
        RequestOperationDTO::MonitorExternalCanister(_) => "Monitor external canister",
        RequestOperationDTO::SnapshotExternalCanister(_) => "Snapshot external canister",
        RequestOperationDTO::RestoreExternalCanister(_) => "Restore external canister",
        RequestOperationDTO::PruneExternalCanister(_) => "Prune external canister",
        RequestOperationDTO::EditPermission(_) => "Edit permission",
        RequestOperationDTO::AddRequestPolicy(_) => "Add request policy",
        RequestOperationDTO::EditRequestPolicy(_) => "Edit request policy",
        RequestOperationDTO::RemoveRequestPolicy(_) => "Remove request policy",
        RequestOperationDTO::ManageSystemInfo(_) => "Manage system info",
        RequestOperationDTO::AddAsset(_) => "Add asset",
        RequestOperationDTO::EditAsset(_) => "Edit asset",
        RequestOperationDTO::RemoveAsset(_) => "Remove asset",
        RequestOperationDTO::AddNamedRule(_) => "Add named rule",
        RequestOperationDTO::EditNamedRule(_) => "Edit named rule",
        RequestOperationDTO::RemoveNamedRule(_) => "Remove named rule",
    }
}

/// Adds the fields describing the operation of a `create_request` argument.
pub fn add_operation_input_fields(
    message: &mut ConsentMessage,
    operation: &RequestOperationInput,
    lookup: &dyn OperationLookup,
) -> Result<(), ConsentMessageError> {
    match operation {
        RequestOperationInput::Transfer(input) => {
            let token = lookup.token(&input.from_asset_id);
            let account_name = lookup.account_name(&input.from_account_id);
            transfer(message, input, token.as_ref(), account_name.as_deref());
        }
        RequestOperationInput::AddAccount(input) => add_account(message, input, lookup)?,
        RequestOperationInput::EditAccount(input) => edit_account(message, input, lookup)?,
        RequestOperationInput::AddAddressBookEntry(input) => add_address_book_entry(message, input),
        RequestOperationInput::EditAddressBookEntry(input) => {
            edit_address_book_entry(message, input)
        }
        RequestOperationInput::RemoveAddressBookEntry(input) => {
            remove_address_book_entry(message, input)
        }
        RequestOperationInput::AddUser(input) => add_user(message, input),
        RequestOperationInput::EditUser(input) => edit_user(message, input),
        RequestOperationInput::AddUserGroup(input) => add_user_group(message, input),
        RequestOperationInput::EditUserGroup(input) => edit_user_group(message, input),
        RequestOperationInput::RemoveUserGroup(input) => remove_user_group(message, input),
        RequestOperationInput::SystemUpgrade(input) => {
            let module_hash = match &input.module_extra_chunks {
                Some(extra_chunks) => hex::encode(&extra_chunks.wasm_module_hash),
                None => sha256_hex(&input.module),
            };
            system_upgrade(
                message,
                &input.target,
                &module_hash,
                input.arg.as_deref().map(sha256_hex).as_deref(),
                input.take_backup_snapshot,
            );
            if let Some(extra_chunks) = &input.module_extra_chunks {
                message.add_text(
                    "Module chunks",
                    format!(
                        "stored in {} under key {}",
                        extra_chunks.store_canister, extra_chunks.extra_chunks_key
                    ),
                );
            }
        }
        RequestOperationInput::SystemRestore(input) => system_restore(message, input),
        RequestOperationInput::SetDisasterRecovery(input) => {
            set_disaster_recovery(message, input.committee.as_ref())
        }
        RequestOperationInput::ChangeExternalCanister(input) => {
            let module_hash = match &input.module_extra_chunks {
                Some(extra_chunks) => hex::encode(&extra_chunks.wasm_module_hash),
                None => sha256_hex(&input.module),
            };
            change_external_canister(
                message,
                &input.canister_id,
                &input.mode,
                &module_hash,
                input.arg.as_deref().map(sha256_hex).as_deref(),
            );
            if let Some(extra_chunks) = &input.module_extra_chunks {
                message.add_text(
                    "Module chunks",
                    format!(
                        "stored in {} under key {}",
                        extra_chunks.store_canister, extra_chunks.extra_chunks_key
                    ),
                );
            }
        }
        RequestOperationInput::CreateExternalCanister(input) => {
            create_external_canister(message, input)?
        }
        RequestOperationInput::ConfigureExternalCanister(input) => {
            configure_external_canister(message, input)?
        }
        RequestOperationInput::CallExternalCanister(input) => call_external_canister(
            message,
            input.validation_method.as_ref(),
            &input.execution_method,
            input.arg.as_deref().map(sha256_hex).as_deref(),
            None,
            input.execution_method_cycles,
        ),
        RequestOperationInput::FundExternalCanister(input) => {
            fund_external_canister(message, input)
        }
        RequestOperationInput::MonitorExternalCanister(input) => {
            monitor_external_canister(message, input)
        }
        RequestOperationInput::SnapshotExternalCanister(input) => {
            snapshot_external_canister(message, input)
        }
        RequestOperationInput::RestoreExternalCanister(input) => {
            restore_external_canister(message, input)
        }
        RequestOperationInput::PruneExternalCanister(input) => {
            prune_external_canister(message, input)
        }
        RequestOperationInput::EditPermission(input) => edit_permission(message, input),
        RequestOperationInput::AddRequestPolicy(input) => add_request_policy(message, input)?,
        RequestOperationInput::EditRequestPolicy(input) => edit_request_policy(message, input)?,
        RequestOperationInput::RemoveRequestPolicy(input) => remove_request_policy(message, input),
        RequestOperationInput::ManageSystemInfo(input) => manage_system_info(message, input),
        RequestOperationInput::AddAsset(input) => add_asset(message, input),
        RequestOperationInput::EditAsset(input) => edit_asset(message, input, lookup),
        RequestOperationInput::RemoveAsset(input) => remove_asset(message, input, lookup),
        RequestOperationInput::AddNamedRule(input) => add_named_rule(message, input)?,
        RequestOperationInput::EditNamedRule(input) => edit_named_rule(message, input)?,
        RequestOperationInput::RemoveNamedRule(input) => remove_named_rule(message, input),
    }

    Ok(())
}

/// Adds the fields describing the operation of an existing request.
pub fn add_operation_fields(
    message: &mut ConsentMessage,
    operation: &RequestOperationDTO,
    lookup: &dyn OperationLookup,
) -> Result<(), ConsentMessageError> {
    match operation {
        RequestOperationDTO::Transfer(operation) => {
            // The asset is the one recorded when the request was created.
            let token = TokenInfo {
                symbol: operation.from_asset.symbol.clone(),
                decimals: operation.from_asset.decimals,
            };
            // The account name follows the account read permission of the caller, as when the
            // request is created, rather than the name recorded in the request.
            let account_name = lookup.account_name(&operation.input.from_account_id);
            transfer(
                message,
                &operation.input,
                Some(&token),
                account_name.as_deref(),
            );
        }
        RequestOperationDTO::AddAccount(operation) => {
            add_account(message, &operation.input, lookup)?
        }
        RequestOperationDTO::EditAccount(operation) => {
            edit_account(message, &operation.input, lookup)?
        }
        RequestOperationDTO::AddAddressBookEntry(operation) => {
            add_address_book_entry(message, &operation.input)
        }
        RequestOperationDTO::EditAddressBookEntry(operation) => {
            edit_address_book_entry(message, &operation.input)
        }
        RequestOperationDTO::RemoveAddressBookEntry(operation) => {
            remove_address_book_entry(message, &operation.input)
        }
        RequestOperationDTO::AddUser(operation) => add_user(message, &operation.input),
        RequestOperationDTO::EditUser(operation) => edit_user(message, &operation.input),
        RequestOperationDTO::AddUserGroup(operation) => add_user_group(message, &operation.input),
        RequestOperationDTO::EditUserGroup(operation) => edit_user_group(message, &operation.input),
        RequestOperationDTO::RemoveUserGroup(operation) => {
            remove_user_group(message, &operation.input)
        }
        RequestOperationDTO::SystemUpgrade(operation) => system_upgrade(
            message,
            &operation.target,
            &operation.module_checksum,
            operation.arg_checksum.as_deref(),
            operation.take_backup_snapshot,
        ),
        RequestOperationDTO::SystemRestore(operation) => system_restore(message, &operation.input),
        RequestOperationDTO::SetDisasterRecovery(operation) => {
            set_disaster_recovery(message, operation.committee.as_ref())
        }
        RequestOperationDTO::ChangeExternalCanister(operation) => change_external_canister(
            message,
            &operation.canister_id,
            &operation.mode,
            &operation.module_checksum,
            operation.arg_checksum.as_deref(),
        ),
        RequestOperationDTO::CreateExternalCanister(operation) => {
            create_external_canister(message, &operation.input)?
        }
        RequestOperationDTO::ConfigureExternalCanister(operation) => {
            configure_external_canister(message, operation)?
        }
        RequestOperationDTO::CallExternalCanister(operation) => call_external_canister(
            message,
            operation.validation_method.as_ref(),
            &operation.execution_method,
            operation.arg_checksum.as_deref(),
            operation.arg_rendering.as_deref(),
            operation.execution_method_cycles,
        ),
        RequestOperationDTO::FundExternalCanister(operation) => {
            fund_external_canister(message, operation)
        }
        RequestOperationDTO::MonitorExternalCanister(operation) => {
            monitor_external_canister(message, operation)
        }
        RequestOperationDTO::SnapshotExternalCanister(operation) => {
            snapshot_external_canister(message, &operation.input)
        }
        RequestOperationDTO::RestoreExternalCanister(operation) => {
            restore_external_canister(message, &operation.input)
        }
        RequestOperationDTO::PruneExternalCanister(operation) => {
            prune_external_canister(message, &operation.input)
        }
        RequestOperationDTO::EditPermission(operation) => {
            edit_permission(message, &operation.input)
        }
        RequestOperationDTO::AddRequestPolicy(operation) => {
            add_request_policy(message, &operation.input)?
        }
        RequestOperationDTO::EditRequestPolicy(operation) => {
            edit_request_policy(message, &operation.input)?
        }
        RequestOperationDTO::RemoveRequestPolicy(operation) => {
            remove_request_policy(message, &operation.input)
        }
        RequestOperationDTO::ManageSystemInfo(operation) => {
            manage_system_info(message, &operation.input)
        }
        RequestOperationDTO::AddAsset(operation) => add_asset(message, &operation.input),
        RequestOperationDTO::EditAsset(operation) => edit_asset(message, &operation.input, lookup),
        RequestOperationDTO::RemoveAsset(operation) => {
            remove_asset(message, &operation.input, lookup)
        }
        RequestOperationDTO::AddNamedRule(operation) => add_named_rule(message, &operation.input)?,
        RequestOperationDTO::EditNamedRule(operation) => {
            edit_named_rule(message, &operation.input)?
        }
        RequestOperationDTO::RemoveNamedRule(operation) => {
            remove_named_rule(message, &operation.input)
        }
    }

    Ok(())
}

// Operation renderers.

fn transfer(
    message: &mut ConsentMessage,
    input: &TransferOperationInput,
    token: Option<&TokenInfo>,
    account_name: Option<&str>,
) {
    message.add_text("From account", named(account_name, &input.from_account_id));

    match token {
        Some(token) => {
            message.add_token_amount("Amount", &input.amount, token.decimals, &token.symbol);
        }
        None => {
            message.add_text("Asset", input.from_asset_id.clone());
            message.add_text("Amount", format!("{} (smallest unit)", input.amount.0));
        }
    }

    message.add_text("To", input.to.clone());
    message.add_text("Standard", input.with_standard.clone());

    if let Some(network) = &input.network {
        message.add_text("Network", network.id.clone());
    }

    if let Some(fee) = &input.fee {
        match token {
            Some(token) => message.add_token_amount("Fee", fee, token.decimals, &token.symbol),
            None => message.add_text("Fee", format!("{} (smallest unit)", fee.0)),
        }
    }

    // The station does not store the metadata of transfer requests (see the transfer request
    // factory), so it is not attached to the executed transfer and must not be shown as if it were.
    if !input.metadata.is_empty() {
        message.add_text("Metadata", "ignored, not stored by the station");
    }
}

fn add_account(
    message: &mut ConsentMessage,
    input: &AddAccountOperationInput,
    lookup: &dyn OperationLookup,
) -> Result<(), ConsentMessageError> {
    message.add_text("Name", input.name.clone());
    message.add_text("Assets", assets(&input.assets, lookup));
    if !input.metadata.is_empty() {
        message.add_text("Metadata", metadata(&input.metadata));
    }
    message.add_text("Read access", allow(&input.read_permission));
    message.add_text("Config access", allow(&input.configs_permission));
    message.add_text("Transfer access", allow(&input.transfer_permission));
    message.add_text(
        "Transfer policy",
        optional_rule(input.transfer_request_policy.as_ref())?,
    );
    message.add_text(
        "Config policy",
        optional_rule(input.configs_request_policy.as_ref())?,
    );

    Ok(())
}

fn edit_account(
    message: &mut ConsentMessage,
    input: &EditAccountOperationInput,
    lookup: &dyn OperationLookup,
) -> Result<(), ConsentMessageError> {
    let account_name = lookup.account_name(&input.account_id);
    message.add_text("Account", named(account_name.as_deref(), &input.account_id));

    if let Some(name) = &input.name {
        message.add_text("New name", name.clone());
    }

    match &input.change_assets {
        Some(ChangeAssets::ReplaceWith {
            assets: replacement,
        }) => {
            message.add_text("Assets", assets(replacement, lookup));
        }
        Some(ChangeAssets::Change {
            add_assets,
            remove_assets,
        }) => {
            message.add_text("Add assets", assets(add_assets, lookup));
            message.add_text("Remove assets", assets(remove_assets, lookup));
        }
        None => {}
    }

    if let Some(permission) = &input.read_permission {
        message.add_text("Read access", allow(permission));
    }
    if let Some(permission) = &input.configs_permission {
        message.add_text("Config access", allow(permission));
    }
    if let Some(permission) = &input.transfer_permission {
        message.add_text("Transfer access", allow(permission));
    }
    if let Some(policy) = &input.transfer_request_policy {
        message.add_text("Transfer policy", rule_input(policy)?);
    }
    if let Some(policy) = &input.configs_request_policy {
        message.add_text("Config policy", rule_input(policy)?);
    }

    Ok(())
}

fn add_address_book_entry(message: &mut ConsentMessage, input: &AddAddressBookEntryOperationInput) {
    message.add_text("Owner", input.address_owner.clone());
    message.add_text("Address", input.address.clone());
    message.add_text("Address format", input.address_format.clone());
    message.add_text("Blockchain", input.blockchain.clone());
    if !input.labels.is_empty() {
        message.add_text("Labels", quoted_list(&input.labels));
    }
    if !input.metadata.is_empty() {
        message.add_text("Metadata", metadata(&input.metadata));
    }
}

fn edit_address_book_entry(
    message: &mut ConsentMessage,
    input: &EditAddressBookEntryOperationInput,
) {
    message.add_text("Entry", input.address_book_entry_id.clone());
    if let Some(owner) = &input.address_owner {
        message.add_text("New owner", owner.clone());
    }
    if let Some(labels) = &input.labels {
        message.add_text("Labels", quoted_list(labels));
    }
    if let Some(change) = &input.change_metadata {
        message.add_text("Metadata", change_metadata(change));
    }
}

fn remove_address_book_entry(
    message: &mut ConsentMessage,
    input: &RemoveAddressBookEntryOperationInput,
) {
    message.add_text("Entry", input.address_book_entry_id.clone());
}

fn add_user(message: &mut ConsentMessage, input: &AddUserOperationInput) {
    message.add_text("Name", input.name.clone());
    message.add_text("Identities", principals(&input.identities));
    message.add_text("Groups", list(&input.groups));
    message.add_text("Status", user_status(&input.status));
}

fn edit_user(message: &mut ConsentMessage, input: &EditUserOperationInput) {
    message.add_text("User", input.id.clone());
    if let Some(name) = &input.name {
        message.add_text("New name", name.clone());
    }
    if let Some(identities) = &input.identities {
        message.add_text("Identities", principals(identities));
    }
    if let Some(groups) = &input.groups {
        message.add_text("Groups", list(groups));
    }
    if let Some(status) = &input.status {
        message.add_text("Status", user_status(status));
    }
    if let Some(cancel_pending_requests) = input.cancel_pending_requests {
        message.add_text("Cancel pending requests", yes_no(cancel_pending_requests));
    }
}

fn add_user_group(message: &mut ConsentMessage, input: &AddUserGroupOperationInput) {
    message.add_text("Name", input.name.clone());
}

fn edit_user_group(message: &mut ConsentMessage, input: &EditUserGroupOperationInput) {
    message.add_text("Group", input.user_group_id.clone());
    message.add_text("New name", input.name.clone());
}

fn remove_user_group(message: &mut ConsentMessage, input: &RemoveUserGroupOperationInput) {
    message.add_text("Group", input.user_group_id.clone());
}

fn system_upgrade(
    message: &mut ConsentMessage,
    target: &SystemUpgradeTargetDTO,
    module_hash: &str,
    arg_hash: Option<&str>,
    take_backup_snapshot: Option<bool>,
) {
    message.add_text(
        "Target",
        match target {
            SystemUpgradeTargetDTO::UpgradeStation => "Station",
            SystemUpgradeTargetDTO::UpgradeUpgrader => "Upgrader",
        },
    );
    message.add_text("Module hash", module_hash);
    message.add_text("Argument hash", arg_hash.unwrap_or("none"));
    message.add_text(
        "Backup snapshot",
        yes_no(take_backup_snapshot.unwrap_or(false)),
    );
}

fn system_restore(message: &mut ConsentMessage, input: &SystemRestoreOperationInput) {
    message.add_text(
        "Target",
        match input.target {
            SystemRestoreTargetDTO::RestoreStation => "Station",
            SystemRestoreTargetDTO::RestoreUpgrader => "Upgrader",
        },
    );
    message.add_text("Snapshot", input.snapshot_id.clone());
}

fn set_disaster_recovery(
    message: &mut ConsentMessage,
    committee: Option<&DisasterRecoveryCommitteeDTO>,
) {
    message.add_text(
        "Committee",
        match committee {
            Some(committee) => format!(
                "user group {}, quorum {}",
                committee.user_group_id, committee.quorum
            ),
            None => "none".to_string(),
        },
    );
}

fn change_external_canister(
    message: &mut ConsentMessage,
    canister_id: &Principal,
    mode: &CanisterInstallMode,
    module_hash: &str,
    arg_hash: Option<&str>,
) {
    message.add_text("Canister", canister_id.to_text());
    message.add_text("Mode", install_mode(mode));
    message.add_text("Module hash", module_hash);
    message.add_text("Argument hash", arg_hash.unwrap_or("none"));
}

fn create_external_canister(
    message: &mut ConsentMessage,
    input: &CreateExternalCanisterOperationInput,
) -> Result<(), ConsentMessageError> {
    message.add_text("Name", input.name.clone());

    match &input.kind {
        CreateExternalCanisterOperationKindDTO::CreateNew(kind) => {
            message.add_text("Kind", "create a new canister");
            message.add_text(
                "Initial cycles",
                kind.initial_cycles
                    .map(|cycles| format_cycles(cycles.into()))
                    .unwrap_or_else(|| "default".to_string()),
            );
            if let Some(subnet_selection) = &kind.subnet_selection {
                message.add_text(
                    "Subnet",
                    match subnet_selection {
                        SubnetSelection::Subnet { subnet } => subnet.to_text(),
                        SubnetSelection::Filter(filter) => match &filter.subnet_type {
                            Some(subnet_type) => {
                                format!("any subnet of type {}", quote(subnet_type))
                            }
                            None => "any subnet".to_string(),
                        },
                    },
                );
            }
        }
        CreateExternalCanisterOperationKindDTO::AddExisting(kind) => {
            message.add_text("Kind", "add an existing canister");
            message.add_text("Canister", kind.canister_id.to_text());
        }
    }

    if let Some(description) = &input.description {
        message.add_text("Description", description.clone());
    }
    if let Some(labels) = &input.labels {
        message.add_text("Labels", quoted_list(labels));
    }
    if let Some(entries) = &input.metadata {
        message.add_text("Metadata", metadata(entries));
    }

    message.add_text("Read access", allow(&input.permissions.read));
    message.add_text("Change access", allow(&input.permissions.change));
    message.add_text("Call access", call_permissions(&input.permissions.calls));
    message.add_text(
        "Change policies",
        change_policies(&input.request_policies.change)?,
    );

    let mut call_policies = Vec::new();
    for policy in &input.request_policies.calls {
        call_policies.push(format!(
            "{}: {}",
            method_pair(&policy.execution_method, &policy.validation_method),
            with_policy_id(rule(&policy.rule, 0)?, policy.policy_id.as_deref())
        ));
    }
    message.add_text("Call policies", joined(&call_policies));

    Ok(())
}

fn configure_external_canister(
    message: &mut ConsentMessage,
    input: &ConfigureExternalCanisterOperationInput,
) -> Result<(), ConsentMessageError> {
    message.add_text("Canister", input.canister_id.to_text());

    match &input.kind {
        ConfigureExternalCanisterOperationKindDTO::Settings(settings) => {
            message.add_text("Action", "update station settings");
            if let Some(name) = &settings.name {
                message.add_text("New name", name.clone());
            }
            if let Some(description) = &settings.description {
                message.add_text("Description", description.clone());
            }
            if let Some(labels) = &settings.labels {
                message.add_text("Labels", quoted_list(labels));
            }
            if let Some(change) = &settings.change_metadata {
                message.add_text("Metadata", change_metadata(change));
            }
            if let Some(state) = &settings.state {
                message.add_text(
                    "State",
                    match state {
                        ExternalCanisterStateDTO::Active => "active",
                        ExternalCanisterStateDTO::Archived => "archived",
                    },
                );
            }
            if let Some(permissions) = &settings.permissions {
                if let Some(read) = &permissions.read {
                    message.add_text("Read access", allow(read));
                }
                if let Some(change) = &permissions.change {
                    message.add_text("Change access", allow(change));
                }
                if let Some(calls) = &permissions.calls {
                    message.add_text("Call access", change_call_permissions(calls));
                }
            }
            if let Some(policies) = &settings.request_policies {
                if let Some(change) = &policies.change {
                    message.add_text("Change policies", change_policies(change)?);
                }
                if let Some(calls) = &policies.calls {
                    message.add_text("Call policies", change_call_policies(calls)?);
                }
            }
        }
        ConfigureExternalCanisterOperationKindDTO::SoftDelete => {
            message.add_text("Action", "remove from the station, keep the canister");
        }
        ConfigureExternalCanisterOperationKindDTO::Delete => {
            message.add_text("Action", "delete the canister");
        }
        ConfigureExternalCanisterOperationKindDTO::NativeSettings(settings) => {
            message.add_text("Action", "update canister settings");
            native_settings(message, settings);
        }
    }

    Ok(())
}

fn call_external_canister(
    message: &mut ConsentMessage,
    validation_method: Option<&CanisterMethodDTO>,
    execution_method: &CanisterMethodDTO,
    arg_hash: Option<&str>,
    arg_rendering: Option<&str>,
    cycles: Option<u64>,
) {
    message.add_text("Canister", execution_method.canister_id.to_text());
    message.add_text("Method", execution_method.method_name.clone());
    message.add_text("Argument hash", arg_hash.unwrap_or("none"));
    // The rendering of the argument returned by the validation method when the request was
    // created.
    if let Some(arg_rendering) = arg_rendering {
        message.add_text("Argument (validated)", arg_rendering);
    }
    message.add_text(
        "Attached cycles",
        cycles
            .map(|cycles| format_cycles(cycles.into()))
            .unwrap_or_else(|| "none".to_string()),
    );
    message.add_text(
        "Validation method",
        validation_method
            .map(canister_method)
            .unwrap_or_else(|| "none".to_string()),
    );
}

fn fund_external_canister(
    message: &mut ConsentMessage,
    input: &FundExternalCanisterOperationInput,
) {
    message.add_text("Canister", input.canister_id.to_text());
    match &input.kind {
        FundExternalCanisterOperationKindDTO::Send(send) => {
            message.add_text("Cycles", format_cycles(send.cycles.into()));
        }
    }
}

fn monitor_external_canister(
    message: &mut ConsentMessage,
    input: &MonitorExternalCanisterOperationInput,
) {
    message.add_text("Canister", input.canister_id.to_text());
    match &input.kind {
        MonitorExternalCanisterOperationKindDTO::Start(start) => {
            message.add_text("Action", "start monitoring");
            message.add_text(
                "Funding",
                match &start.funding_strategy {
                    MonitorExternalCanisterStrategyDTO::Always(cycles) => {
                        format!("always fund {}", format_cycles(*cycles))
                    }
                    MonitorExternalCanisterStrategyDTO::BelowThreshold(threshold) => format!(
                        "fund {} when below {}",
                        format_cycles(threshold.fund_cycles),
                        format_cycles(threshold.min_cycles)
                    ),
                    MonitorExternalCanisterStrategyDTO::BelowEstimatedRuntime(runtime) => {
                        format!(
                            "fund {}s of runtime when below {}s of runtime, at most {}; without an estimate fund {} when below {}",
                            runtime.fund_runtime_secs,
                            runtime.min_runtime_secs,
                            format_cycles(runtime.max_runtime_cycles_fund),
                            format_cycles(runtime.fallback_fund_cycles),
                            format_cycles(runtime.fallback_min_cycles)
                        )
                    }
                },
            );
            message.add_text(
                "Cycles source",
                start
                    .cycle_obtain_strategy
                    .as_ref()
                    .map(cycle_obtain_strategy)
                    .unwrap_or_else(|| "station default".to_string()),
            );
        }
        MonitorExternalCanisterOperationKindDTO::Stop => {
            message.add_text("Action", "stop monitoring");
        }
    }
}

fn snapshot_external_canister(
    message: &mut ConsentMessage,
    input: &SnapshotExternalCanisterOperationInput,
) {
    message.add_text("Canister", input.canister_id.to_text());
    message.add_text(
        "Replace snapshot",
        input.replace_snapshot.as_deref().unwrap_or("none"),
    );
    message.add_text("Force", yes_no(input.force));
}

fn restore_external_canister(
    message: &mut ConsentMessage,
    input: &RestoreExternalCanisterOperationInput,
) {
    message.add_text("Canister", input.canister_id.to_text());
    message.add_text("Snapshot", input.snapshot_id.clone());
}

fn prune_external_canister(
    message: &mut ConsentMessage,
    input: &PruneExternalCanisterOperationInput,
) {
    message.add_text("Canister", input.canister_id.to_text());
    message.add_text(
        "Prune",
        match &input.prune {
            PruneExternalCanisterResourceDTO::Snapshot(snapshot_id) => {
                format!("snapshot {snapshot_id}")
            }
            PruneExternalCanisterResourceDTO::ChunkStore => "chunk store".to_string(),
            PruneExternalCanisterResourceDTO::State => "state".to_string(),
        },
    );
}

fn edit_permission(message: &mut ConsentMessage, input: &EditPermissionOperationInput) {
    message.add_text("Resource", resource(&input.resource));
    if let Some(auth_scope) = &input.auth_scope {
        message.add_text("Access", auth_scope_label(auth_scope));
    }
    if let Some(users) = &input.users {
        message.add_text("Users", list(users));
    }
    if let Some(user_groups) = &input.user_groups {
        message.add_text("Groups", list(user_groups));
    }
}

fn add_request_policy(
    message: &mut ConsentMessage,
    input: &AddRequestPolicyOperationInput,
) -> Result<(), ConsentMessageError> {
    message.add_text("Applies to", specifier(&input.specifier));
    message.add_text("Rule", rule(&input.rule, 0)?);

    Ok(())
}

fn edit_request_policy(
    message: &mut ConsentMessage,
    input: &EditRequestPolicyOperationInput,
) -> Result<(), ConsentMessageError> {
    message.add_text("Policy", input.policy_id.clone());
    if let Some(specifier_dto) = &input.specifier {
        message.add_text("Applies to", specifier(specifier_dto));
    }
    if let Some(rule_dto) = &input.rule {
        message.add_text("Rule", rule(rule_dto, 0)?);
    }

    Ok(())
}

fn remove_request_policy(message: &mut ConsentMessage, input: &RemoveRequestPolicyOperationInput) {
    message.add_text("Policy", input.policy_id.clone());
}

fn manage_system_info(message: &mut ConsentMessage, input: &ManageSystemInfoOperationInput) {
    if let Some(name) = &input.name {
        message.add_text("New name", name.clone());
    }
    if let Some(strategy) = &input.cycle_obtain_strategy {
        message.add_text("Cycles source", cycle_obtain_strategy(strategy));
    }
    if let Some(max) = input.max_station_backup_snapshots {
        message.add_text("Max station snapshots", max.to_string());
    }
    if let Some(max) = input.max_upgrader_backup_snapshots {
        message.add_text("Max upgrader snapshots", max.to_string());
    }
}

fn add_asset(message: &mut ConsentMessage, input: &AddAssetOperationInput) {
    message.add_text("Name", input.name.clone());
    message.add_text("Symbol", input.symbol.clone());
    message.add_text("Decimals", input.decimals.to_string());
    message.add_text("Blockchain", input.blockchain.clone());
    message.add_text("Standards", quoted_list(&input.standards));
    if !input.metadata.is_empty() {
        message.add_text("Metadata", metadata(&input.metadata));
    }
}

fn edit_asset(
    message: &mut ConsentMessage,
    input: &EditAssetOperationInput,
    lookup: &dyn OperationLookup,
) {
    message.add_text("Asset", asset(&input.asset_id, lookup));
    if let Some(name) = &input.name {
        message.add_text("New name", name.clone());
    }
    if let Some(symbol) = &input.symbol {
        message.add_text("New symbol", symbol.clone());
    }
    if let Some(blockchain) = &input.blockchain {
        message.add_text("Blockchain", blockchain.clone());
    }
    if let Some(standards) = &input.standards {
        message.add_text("Standards", quoted_list(standards));
    }
    if let Some(change) = &input.change_metadata {
        message.add_text("Metadata", change_metadata(change));
    }
}

fn remove_asset(
    message: &mut ConsentMessage,
    input: &RemoveAssetOperationInput,
    lookup: &dyn OperationLookup,
) {
    message.add_text("Asset", asset(&input.asset_id, lookup));
}

fn add_named_rule(
    message: &mut ConsentMessage,
    input: &AddNamedRuleOperationInput,
) -> Result<(), ConsentMessageError> {
    message.add_text("Name", input.name.clone());
    if let Some(description) = &input.description {
        message.add_text("Description", description.clone());
    }
    message.add_text("Rule", rule(&input.rule, 0)?);

    Ok(())
}

fn edit_named_rule(
    message: &mut ConsentMessage,
    input: &EditNamedRuleOperationInput,
) -> Result<(), ConsentMessageError> {
    message.add_text("Named rule", input.named_rule_id.clone());
    if let Some(name) = &input.name {
        message.add_text("New name", name.clone());
    }
    match &input.description {
        Some(Some(description)) => message.add_text("Description", description.clone()),
        Some(None) => message.add_text("Description", "remove"),
        None => {}
    }
    if let Some(rule_dto) = &input.rule {
        message.add_text("Rule", rule(rule_dto, 0)?);
    }

    Ok(())
}

fn remove_named_rule(message: &mut ConsentMessage, input: &RemoveNamedRuleOperationInput) {
    message.add_text("Named rule", input.named_rule_id.clone());
}

// Formatting helpers.

/// Returns the SHA-256 hash of the bytes as lowercase hex, as shown by the Orbit wallet.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn yes_no(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}

fn joined(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_string()
    } else {
        items.join("; ")
    }
}

fn list(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_string()
    } else {
        items.join(", ")
    }
}

/// Lists caller-chosen text, quoting each item so that separators in it cannot add items.
fn quoted_list(items: &[String]) -> String {
    list(&items.iter().map(|item| quote(item)).collect::<Vec<_>>())
}

fn principals(items: &[Principal]) -> String {
    list(&items.iter().map(Principal::to_text).collect::<Vec<_>>())
}

fn named(name: Option<&str>, id: &str) -> String {
    match name {
        Some(name) => format!("{name} ({id})"),
        None => id.to_string(),
    }
}

/// Quotes text so that separators in it cannot be mistaken for the separators of a list.
fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn metadata(entries: &[MetadataDTO]) -> String {
    list(
        &entries
            .iter()
            .map(|entry| format!("{}={}", quote(&entry.key), quote(&entry.value)))
            .collect::<Vec<_>>(),
    )
}

fn change_metadata(change: &ChangeMetadataDTO) -> String {
    match change {
        ChangeMetadataDTO::ReplaceAllBy(entries) => {
            format!("replace all with {}", metadata(entries))
        }
        ChangeMetadataDTO::OverrideSpecifiedBy(entries) => format!("set {}", metadata(entries)),
        ChangeMetadataDTO::RemoveKeys(keys) => format!(
            "remove keys {}",
            list(&keys.iter().map(|key| quote(key)).collect::<Vec<_>>())
        ),
    }
}

fn asset(asset_id: &str, lookup: &dyn OperationLookup) -> String {
    let symbol = lookup.token(asset_id).map(|token| token.symbol);
    named(symbol.as_deref(), asset_id)
}

fn assets(asset_ids: &[String], lookup: &dyn OperationLookup) -> String {
    list(
        &asset_ids
            .iter()
            .map(|asset_id| asset(asset_id, lookup))
            .collect::<Vec<_>>(),
    )
}

fn user_status(status: &UserStatusDTO) -> &'static str {
    match status {
        UserStatusDTO::Active => "active",
        UserStatusDTO::Inactive => "inactive",
    }
}

fn auth_scope_label(auth_scope: &AuthScopeDTO) -> &'static str {
    match auth_scope {
        AuthScopeDTO::Public => "anyone",
        AuthScopeDTO::Authenticated => "any station user",
        AuthScopeDTO::Restricted => "restricted",
    }
}

fn allow(allow: &AllowDTO) -> String {
    format!(
        "{}; users: {}; groups: {}",
        auth_scope_label(&allow.auth_scope),
        list(&allow.users),
        list(&allow.user_groups)
    )
}

fn user_specifier(specifier: &UserSpecifierDTO) -> String {
    match specifier {
        UserSpecifierDTO::Any => "any user".to_string(),
        UserSpecifierDTO::Id(ids) => format!("users {}", list(ids)),
        UserSpecifierDTO::Group(ids) => format!("users in groups {}", list(ids)),
    }
}

/// Describes a request policy rule, e.g. `2 of users in groups <id>`.
fn rule(rule_dto: &RequestPolicyRuleDTO, depth: usize) -> Result<String, ConsentMessageError> {
    if depth >= MAX_RULE_DEPTH {
        return Err(ConsentMessageError::UnsupportedCanisterCall {
            reason: format!(
                "The request policy rule is nested deeper than {MAX_RULE_DEPTH} levels."
            ),
        });
    }

    let rules = |rules: &[RequestPolicyRuleDTO]| -> Result<String, ConsentMessageError> {
        let rules = rules
            .iter()
            .map(|nested| rule(nested, depth + 1))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rules.join("; "))
    };

    Ok(match rule_dto {
        RequestPolicyRuleDTO::AutoApproved => "auto-approved".to_string(),
        RequestPolicyRuleDTO::Quorum(quorum) => format!(
            "{} of {}",
            quorum.min_approved,
            user_specifier(&quorum.approvers)
        ),
        RequestPolicyRuleDTO::QuorumPercentage(quorum) => format!(
            "{}% of {}",
            quorum.min_approved,
            user_specifier(&quorum.approvers)
        ),
        RequestPolicyRuleDTO::AllowListed => "destination in the address book".to_string(),
        RequestPolicyRuleDTO::AllowListedByMetadata(entry) => format!(
            "destination in the address book with metadata {}={}",
            quote(&entry.key),
            quote(&entry.value)
        ),
        RequestPolicyRuleDTO::AnyOf(nested) => format!("any of ({})", rules(nested)?),
        RequestPolicyRuleDTO::AllOf(nested) => format!("all of ({})", rules(nested)?),
        RequestPolicyRuleDTO::Not(nested) => format!("not ({})", rule(nested, depth + 1)?),
        RequestPolicyRuleDTO::NamedRule(id) => format!("named rule {id}"),
    })
}

fn optional_rule(rule_dto: Option<&RequestPolicyRuleDTO>) -> Result<String, ConsentMessageError> {
    match rule_dto {
        Some(rule_dto) => rule(rule_dto, 0),
        None => Ok("none".to_string()),
    }
}

fn rule_input(input: &RequestPolicyRuleInput) -> Result<String, ConsentMessageError> {
    match input {
        RequestPolicyRuleInput::Remove => Ok("remove".to_string()),
        RequestPolicyRuleInput::Set(rule_dto) => rule(rule_dto, 0),
    }
}

fn with_policy_id(rule: String, policy_id: Option<&str>) -> String {
    match policy_id {
        Some(policy_id) => format!("{rule} (policy {policy_id})"),
        None => rule,
    }
}

fn change_policies(
    policies: &[ExternalCanisterChangeRequestPolicyRuleInput],
) -> Result<String, ConsentMessageError> {
    let policies = policies
        .iter()
        .map(|policy| {
            Ok(with_policy_id(
                rule(&policy.rule, 0)?,
                policy.policy_id.as_deref(),
            ))
        })
        .collect::<Result<Vec<_>, ConsentMessageError>>()?;

    Ok(joined(&policies))
}

fn canister_method(method: &CanisterMethodDTO) -> String {
    format!("{} on {}", quote(&method.method_name), method.canister_id)
}

fn validation_method(target: &ValidationMethodResourceTargetDTO) -> String {
    match target {
        ValidationMethodResourceTargetDTO::No => "none".to_string(),
        ValidationMethodResourceTargetDTO::ValidationMethod(method) => canister_method(method),
    }
}

fn method_pair(execution_method: &str, validation: &ValidationMethodResourceTargetDTO) -> String {
    format!(
        "method {} (validation: {})",
        quote(execution_method),
        validation_method(validation)
    )
}

fn call_permissions(permissions: &[ExternalCanisterCallPermissionDTO]) -> String {
    joined(
        &permissions
            .iter()
            .map(|permission| {
                format!(
                    "{}: {}",
                    method_pair(&permission.execution_method, &permission.validation_method),
                    allow(&permission.allow)
                )
            })
            .collect::<Vec<_>>(),
    )
}

fn change_call_permissions(change: &ExternalCanisterChangeCallPermissionsInput) -> String {
    match change {
        ExternalCanisterChangeCallPermissionsInput::ReplaceAllBy(permissions) => {
            format!("replace all with: {}", call_permissions(permissions))
        }
        ExternalCanisterChangeCallPermissionsInput::OverrideSpecifiedByExecutionMethods(
            methods,
        ) => {
            let methods = methods
                .iter()
                .map(|method| {
                    let entries = method
                        .permissions
                        .iter()
                        .map(|entry| {
                            format!(
                                "validation: {}: {}",
                                validation_method(&entry.validation_method),
                                allow(&entry.allow)
                            )
                        })
                        .collect::<Vec<_>>();
                    format!(
                        "method {}: {}",
                        quote(&method.execution_method),
                        if entries.is_empty() {
                            "none".to_string()
                        } else {
                            entries.join(", ")
                        }
                    )
                })
                .collect::<Vec<_>>();
            format!("set for methods: {}", joined(&methods))
        }
        ExternalCanisterChangeCallPermissionsInput::OverrideSpecifiedByExecutionValidationMethodPairs(
            pairs,
        ) => {
            let pairs = pairs
                .iter()
                .map(|pair| {
                    format!(
                        "{}: {}",
                        method_pair(
                            &pair.method_configuration.execution_method,
                            &pair.method_configuration.validation_method
                        ),
                        pair.allow
                            .as_ref()
                            .map(allow)
                            .unwrap_or_else(|| "remove".to_string())
                    )
                })
                .collect::<Vec<_>>();
            format!("set for method pairs: {}", joined(&pairs))
        }
    }
}

fn change_call_policies(
    change: &ExternalCanisterChangeCallRequestPoliciesInput,
) -> Result<String, ConsentMessageError> {
    Ok(match change {
        ExternalCanisterChangeCallRequestPoliciesInput::ReplaceAllBy(policies) => {
            let policies = policies
                .iter()
                .map(|policy| {
                    Ok(format!(
                        "{}: {}",
                        method_pair(&policy.execution_method, &policy.validation_method),
                        with_policy_id(rule(&policy.rule, 0)?, policy.policy_id.as_deref())
                    ))
                })
                .collect::<Result<Vec<_>, ConsentMessageError>>()?;
            format!("replace all with: {}", joined(&policies))
        }
        ExternalCanisterChangeCallRequestPoliciesInput::RemoveByPolicyIds(policy_ids) => {
            format!("remove policies {}", list(policy_ids))
        }
        ExternalCanisterChangeCallRequestPoliciesInput::OverrideSpecifiedByExecutionMethods(
            methods,
        ) => {
            let methods = methods
                .iter()
                .map(|method| {
                    let policies = method
                        .policies
                        .iter()
                        .map(|policy| {
                            Ok(format!(
                                "validation: {}: {}",
                                validation_method(&policy.validation_method),
                                with_policy_id(rule(&policy.rule, 0)?, policy.policy_id.as_deref())
                            ))
                        })
                        .collect::<Result<Vec<_>, ConsentMessageError>>()?;
                    Ok(format!(
                        "method {}: {}",
                        quote(&method.execution_method),
                        if policies.is_empty() {
                            "none".to_string()
                        } else {
                            policies.join(", ")
                        }
                    ))
                })
                .collect::<Result<Vec<_>, ConsentMessageError>>()?;
            format!("set for methods: {}", joined(&methods))
        }
        ExternalCanisterChangeCallRequestPoliciesInput::OverrideSpecifiedByExecutionValidationMethodPairs(
            pairs,
        ) => {
            let pairs = pairs
                .iter()
                .map(|pair| {
                    Ok(format!(
                        "{}: {}",
                        method_pair(
                            &pair.method_configuration.execution_method,
                            &pair.method_configuration.validation_method
                        ),
                        change_policies(&pair.policies)?
                    ))
                })
                .collect::<Result<Vec<_>, ConsentMessageError>>()?;
            format!("set for method pairs: {}", joined(&pairs))
        }
    })
}

fn native_settings(message: &mut ConsentMessage, settings: &DefiniteCanisterSettingsInput) {
    if let Some(controllers) = &settings.controllers {
        message.add_text("Controllers", principals(controllers));
    }
    if let Some(value) = &settings.compute_allocation {
        message.add_text("Compute allocation", value.0.to_string());
    }
    if let Some(value) = &settings.memory_allocation {
        message.add_text("Memory allocation", value.0.to_string());
    }
    if let Some(value) = &settings.freezing_threshold {
        message.add_text("Freezing threshold", value.0.to_string());
    }
    if let Some(value) = &settings.reserved_cycles_limit {
        message.add_text("Reserved cycles limit", value.0.to_string());
    }
    if let Some(value) = &settings.wasm_memory_limit {
        message.add_text("Wasm memory limit", value.0.to_string());
    }
    if let Some(log_visibility) = &settings.log_visibility {
        message.add_text(
            "Log visibility",
            match log_visibility {
                LogVisibility::Public => "public".to_string(),
                LogVisibility::Controllers => "controllers".to_string(),
                LogVisibility::AllowedViewers(viewers) => {
                    format!("viewers {}", principals(viewers))
                }
            },
        );
    }
}

fn install_mode(mode: &CanisterInstallMode) -> String {
    match mode {
        CanisterInstallMode::Install => "install".to_string(),
        CanisterInstallMode::Reinstall => "reinstall".to_string(),
        CanisterInstallMode::Upgrade(None) => "upgrade".to_string(),
        CanisterInstallMode::Upgrade(Some(options)) => {
            let mut details = Vec::new();
            if let Some(persistence) = &options.wasm_memory_persistence {
                details.push(format!(
                    "wasm memory: {}",
                    match persistence {
                        WasmMemoryPersistence::Keep => "keep",
                        WasmMemoryPersistence::Replace => "replace",
                    }
                ));
            }
            if let Some(skip_pre_upgrade) = options.skip_pre_upgrade {
                details.push(format!("skip pre-upgrade: {}", yes_no(skip_pre_upgrade)));
            }
            if details.is_empty() {
                "upgrade".to_string()
            } else {
                format!("upgrade ({})", details.join(", "))
            }
        }
    }
}

fn cycle_obtain_strategy(strategy: &CycleObtainStrategyInput) -> String {
    match strategy {
        CycleObtainStrategyInput::Disabled => "disabled".to_string(),
        CycleObtainStrategyInput::MintFromNativeToken { account_id } => {
            format!("mint from ICP of account {account_id}")
        }
        CycleObtainStrategyInput::WithdrawFromCyclesLedger { account_id } => {
            format!("withdraw from the cycles ledger account {account_id}")
        }
    }
}

fn resource_id(id: &ResourceIdDTO) -> String {
    match id {
        ResourceIdDTO::Any => "Any".to_string(),
        ResourceIdDTO::Id(id) => format!("Id({id})"),
    }
}

fn resource_ids(ids: &ResourceIdsDTO) -> String {
    match ids {
        ResourceIdsDTO::Any => "any".to_string(),
        ResourceIdsDTO::Ids(ids) => list(ids),
    }
}

fn resource_action(action: &ResourceActionDTO) -> String {
    match action {
        ResourceActionDTO::List => "List".to_string(),
        ResourceActionDTO::Create => "Create".to_string(),
        ResourceActionDTO::Read(id) => format!("Read({})", resource_id(id)),
        ResourceActionDTO::Update(id) => format!("Update({})", resource_id(id)),
        ResourceActionDTO::Delete(id) => format!("Delete({})", resource_id(id)),
    }
}

fn external_canister_id(id: &ExternalCanisterIdDTO) -> String {
    match id {
        ExternalCanisterIdDTO::Any => "Any".to_string(),
        ExternalCanisterIdDTO::Canister(canister_id) => format!("Canister({canister_id})"),
    }
}

fn call_target(target: &CallExternalCanisterResourceTargetDTO) -> String {
    format!(
        "execution: {}, validation: {}",
        match &target.execution_method {
            ExecutionMethodResourceTargetDTO::Any => "any method".to_string(),
            ExecutionMethodResourceTargetDTO::ExecutionMethod(method) => canister_method(method),
        },
        validation_method(&target.validation_method)
    )
}

/// Describes a resource in the same notation as the station uses in its errors, e.g.
/// `Account(Transfer(Id(<id>)))`.
fn resource(resource: &ResourceDTO) -> String {
    use station_api::{
        AccountResourceActionDTO, NotificationResourceActionDTO, PermissionResourceActionDTO,
        RequestResourceActionDTO, SystemResourceActionDTO, UserResourceActionDTO,
    };

    match resource {
        ResourceDTO::Permission(action) => format!(
            "Permission({})",
            match action {
                PermissionResourceActionDTO::Read => "Read",
                PermissionResourceActionDTO::Update => "Update",
            }
        ),
        ResourceDTO::Account(action) => format!(
            "Account({})",
            match action {
                AccountResourceActionDTO::List => "List".to_string(),
                AccountResourceActionDTO::Create => "Create".to_string(),
                AccountResourceActionDTO::Transfer(id) => format!("Transfer({})", resource_id(id)),
                AccountResourceActionDTO::Read(id) => format!("Read({})", resource_id(id)),
                AccountResourceActionDTO::Update(id) => format!("Update({})", resource_id(id)),
            }
        ),
        ResourceDTO::AddressBook(action) => format!("AddressBook({})", resource_action(action)),
        ResourceDTO::ExternalCanister(action) => format!(
            "ExternalCanister({})",
            match action {
                ExternalCanisterResourceActionDTO::List => "List".to_string(),
                ExternalCanisterResourceActionDTO::Create => "Create".to_string(),
                ExternalCanisterResourceActionDTO::Read(id) => {
                    format!("Read({})", external_canister_id(id))
                }
                ExternalCanisterResourceActionDTO::Fund(id) => {
                    format!("Fund({})", external_canister_id(id))
                }
                ExternalCanisterResourceActionDTO::Change(id) => {
                    format!("Change({})", external_canister_id(id))
                }
                ExternalCanisterResourceActionDTO::Call(target) => {
                    format!("Call({})", call_target(target))
                }
            }
        ),
        ResourceDTO::Notification(action) => format!(
            "Notification({})",
            match action {
                NotificationResourceActionDTO::List => "List".to_string(),
                NotificationResourceActionDTO::Update(id) => format!("Update({})", resource_id(id)),
            }
        ),
        ResourceDTO::Request(action) => format!(
            "Request({})",
            match action {
                RequestResourceActionDTO::List => "List".to_string(),
                RequestResourceActionDTO::Read(id) => format!("Read({})", resource_id(id)),
            }
        ),
        ResourceDTO::RequestPolicy(action) => format!("RequestPolicy({})", resource_action(action)),
        ResourceDTO::System(action) => format!(
            "System({})",
            match action {
                SystemResourceActionDTO::SystemInfo => "SystemInfo",
                SystemResourceActionDTO::Capabilities => "Capabilities",
                SystemResourceActionDTO::ManageSystemInfo => "ManageSystemInfo",
                SystemResourceActionDTO::Upgrade => "Upgrade",
            }
        ),
        ResourceDTO::User(action) => format!(
            "User({})",
            match action {
                UserResourceActionDTO::List => "List".to_string(),
                UserResourceActionDTO::Create => "Create".to_string(),
                UserResourceActionDTO::Read(id) => format!("Read({})", resource_id(id)),
                UserResourceActionDTO::Update(id) => format!("Update({})", resource_id(id)),
            }
        ),
        ResourceDTO::UserGroup(action) => format!("UserGroup({})", resource_action(action)),
        ResourceDTO::Asset(action) => format!("Asset({})", resource_action(action)),
        ResourceDTO::NamedRule(action) => format!("NamedRule({})", resource_action(action)),
    }
}

/// Describes the requests that a request policy applies to, e.g. `Transfer (accounts: any)`.
fn specifier(specifier: &RequestSpecifierDTO) -> String {
    match specifier {
        RequestSpecifierDTO::AddAccount => "Add account".to_string(),
        RequestSpecifierDTO::AddUser => "Add user".to_string(),
        RequestSpecifierDTO::EditAccount(ids) => {
            format!("Edit account (accounts: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::EditUser(ids) => format!("Edit user (users: {})", resource_ids(ids)),
        RequestSpecifierDTO::AddAddressBookEntry => "Add address book entry".to_string(),
        RequestSpecifierDTO::EditAddressBookEntry(ids) => {
            format!("Edit address book entry (entries: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::RemoveAddressBookEntry(ids) => {
            format!("Remove address book entry (entries: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::Transfer(ids) => {
            format!("Transfer (accounts: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::SystemUpgrade => "System upgrade".to_string(),
        RequestSpecifierDTO::SetDisasterRecovery => "Set disaster recovery".to_string(),
        RequestSpecifierDTO::ChangeExternalCanister(id) => {
            format!("Change external canister ({})", external_canister_id(id))
        }
        RequestSpecifierDTO::FundExternalCanister(id) => {
            format!("Fund external canister ({})", external_canister_id(id))
        }
        RequestSpecifierDTO::CreateExternalCanister => "Create external canister".to_string(),
        RequestSpecifierDTO::CallExternalCanister(target) => {
            format!("Call external canister ({})", call_target(target))
        }
        RequestSpecifierDTO::EditPermission(resource_specifier) => format!(
            "Edit permission ({})",
            match resource_specifier {
                ResourceSpecifierDTO::Any => "any resource".to_string(),
                ResourceSpecifierDTO::Resource(resource_dto) => resource(resource_dto),
            }
        ),
        RequestSpecifierDTO::AddRequestPolicy => "Add request policy".to_string(),
        RequestSpecifierDTO::EditRequestPolicy(ids) => {
            format!("Edit request policy (policies: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::RemoveRequestPolicy(ids) => {
            format!("Remove request policy (policies: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::AddUserGroup => "Add user group".to_string(),
        RequestSpecifierDTO::EditUserGroup(ids) => {
            format!("Edit user group (groups: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::RemoveUserGroup(ids) => {
            format!("Remove user group (groups: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::ManageSystemInfo => "Manage system info".to_string(),
        RequestSpecifierDTO::AddAsset => "Add asset".to_string(),
        RequestSpecifierDTO::EditAsset(ids) => {
            format!("Edit asset (assets: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::RemoveAsset(ids) => {
            format!("Remove asset (assets: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::AddNamedRule => "Add named rule".to_string(),
        RequestSpecifierDTO::EditNamedRule(ids) => {
            format!("Edit named rule (rules: {})", resource_ids(ids))
        }
        RequestSpecifierDTO::RemoveNamedRule(ids) => {
            format!("Remove named rule (rules: {})", resource_ids(ids))
        }
    }
}
