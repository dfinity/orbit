use super::HelperMapper;
use crate::models::{
    request_policy_rule::RequestPolicyRule,
    request_specifier::{RequestSpecifier, ResourceSpecifier, UserSpecifier},
    resource::{
        AccountResourceAction, ExternalCanisterResourceAction, PermissionResourceAction, Resource,
        ResourceAction, ResourceId, ResourceIds, SystemResourceAction, UserResourceAction,
    },
    EvaluatedRequestPolicyRule, EvaluationStatus, Percentage, RequestEvaluationResult,
    RequestOperation, RequestPolicy, RequestPolicyCallerPrivileges, RequestPolicyRuleResult,
};
use station_api::{
    EvaluatedRequestPolicyRuleDTO, EvaluationStatusDTO, QuorumDTO, QuorumPercentageDTO,
    RequestEvaluationResultDTO, RequestPolicyRuleDTO, RequestPolicyRuleResultDTO, UserSpecifierDTO,
};
use uuid::Uuid;

impl From<RequestPolicyRule> for RequestPolicyRuleDTO {
    fn from(policy_rule: RequestPolicyRule) -> Self {
        match policy_rule {
            RequestPolicyRule::AutoApproved => RequestPolicyRuleDTO::AutoApproved,
            RequestPolicyRule::QuorumPercentage(specifier, min_approved) => {
                RequestPolicyRuleDTO::QuorumPercentage(QuorumPercentageDTO {
                    approvers: specifier.into(),
                    min_approved: min_approved.0,
                })
            }
            RequestPolicyRule::Quorum(specifier, min_approved) => {
                RequestPolicyRuleDTO::Quorum(QuorumDTO {
                    approvers: specifier.into(),
                    min_approved,
                })
            }
            RequestPolicyRule::AllowListedByMetadata(metadata) => {
                RequestPolicyRuleDTO::AllowListedByMetadata(metadata.into())
            }
            RequestPolicyRule::AllowListed => RequestPolicyRuleDTO::AllowListed,
            RequestPolicyRule::Or(policy_rules) => {
                RequestPolicyRuleDTO::AnyOf(policy_rules.into_iter().map(Into::into).collect())
            }
            RequestPolicyRule::And(policy_rules) => {
                RequestPolicyRuleDTO::AllOf(policy_rules.into_iter().map(Into::into).collect())
            }
            RequestPolicyRule::Not(policy_rule) => {
                RequestPolicyRuleDTO::Not(Box::new(Into::into(*policy_rule)))
            }

            RequestPolicyRule::NamedRule(rule_id) => {
                RequestPolicyRuleDTO::NamedRule(Uuid::from_bytes(rule_id).hyphenated().to_string())
            }
        }
    }
}

impl From<RequestPolicyRuleDTO> for RequestPolicyRule {
    fn from(dto: RequestPolicyRuleDTO) -> Self {
        match dto {
            RequestPolicyRuleDTO::AutoApproved => RequestPolicyRule::AutoApproved,
            RequestPolicyRuleDTO::QuorumPercentage(config) => RequestPolicyRule::QuorumPercentage(
                config.approvers.into(),
                Percentage(config.min_approved),
            ),
            RequestPolicyRuleDTO::Quorum(config) => {
                RequestPolicyRule::Quorum(config.approvers.into(), config.min_approved)
            }
            RequestPolicyRuleDTO::AllowListedByMetadata(metadata) => {
                RequestPolicyRule::AllowListedByMetadata(metadata.into())
            }
            RequestPolicyRuleDTO::AllowListed => RequestPolicyRule::AllowListed,
            RequestPolicyRuleDTO::AnyOf(policy_rules) => {
                RequestPolicyRule::Or(policy_rules.into_iter().map(Into::into).collect())
            }
            RequestPolicyRuleDTO::AllOf(policy_rules) => {
                RequestPolicyRule::And(policy_rules.into_iter().map(Into::into).collect())
            }
            RequestPolicyRuleDTO::Not(policy_rule) => {
                RequestPolicyRule::Not(Box::new(Into::into(*policy_rule)))
            }
            RequestPolicyRuleDTO::NamedRule(id) => RequestPolicyRule::NamedRule(
                *HelperMapper::to_uuid(id).expect("invalid uuid").as_bytes(),
            ),
        }
    }
}

impl From<RequestPolicyRuleResult> for RequestPolicyRuleResultDTO {
    fn from(value: RequestPolicyRuleResult) -> Self {
        RequestPolicyRuleResultDTO {
            status: value.status.into(),
            evaluated_rule: value.evaluated_rule.into(),
        }
    }
}

impl From<RequestEvaluationResult> for RequestEvaluationResultDTO {
    fn from(value: RequestEvaluationResult) -> Self {
        RequestEvaluationResultDTO {
            request_id: Uuid::from_bytes(value.request_id).hyphenated().to_string(),
            result_reasons: Some(value.get_status_reason()),
            status: value.status.into(),
            policy_results: value.policy_results.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<EvaluationStatus> for EvaluationStatusDTO {
    fn from(value: EvaluationStatus) -> Self {
        match value {
            EvaluationStatus::Approved => EvaluationStatusDTO::Approved,
            EvaluationStatus::Rejected => EvaluationStatusDTO::Rejected,
            EvaluationStatus::Pending => EvaluationStatusDTO::Pending,
        }
    }
}

impl From<EvaluatedRequestPolicyRule> for EvaluatedRequestPolicyRuleDTO {
    fn from(value: EvaluatedRequestPolicyRule) -> Self {
        match value {
            EvaluatedRequestPolicyRule::AutoApproved => EvaluatedRequestPolicyRuleDTO::AutoApproved,
            EvaluatedRequestPolicyRule::QuorumPercentage {
                min_approved,
                total_possible_approvers,
                approvers,
            } => EvaluatedRequestPolicyRuleDTO::QuorumPercentage {
                min_approved,
                total_possible_approvers,
                approvers: approvers
                    .into_iter()
                    .map(|id| Uuid::from_bytes(id).hyphenated().to_string())
                    .collect(),
            },
            EvaluatedRequestPolicyRule::Quorum {
                min_approved,
                total_possible_approvers,
                approvers,
            } => EvaluatedRequestPolicyRuleDTO::Quorum {
                min_approved,
                total_possible_approvers,
                approvers: approvers
                    .into_iter()
                    .map(|id| Uuid::from_bytes(id).hyphenated().to_string())
                    .collect(),
            },
            EvaluatedRequestPolicyRule::AllowListedByMetadata { metadata } => {
                EvaluatedRequestPolicyRuleDTO::AllowListedByMetadata {
                    metadata: metadata.into(),
                }
            }
            EvaluatedRequestPolicyRule::AllowListed => EvaluatedRequestPolicyRuleDTO::AllowListed,
            EvaluatedRequestPolicyRule::Or(policy_rules) => EvaluatedRequestPolicyRuleDTO::AnyOf(
                policy_rules.into_iter().map(Into::into).collect(),
            ),
            EvaluatedRequestPolicyRule::And(policy_rules) => EvaluatedRequestPolicyRuleDTO::AllOf(
                policy_rules.into_iter().map(Into::into).collect(),
            ),
            EvaluatedRequestPolicyRule::Not(policy_rule) => {
                EvaluatedRequestPolicyRuleDTO::Not(Box::new(Into::into(*policy_rule)))
            }
        }
    }
}

impl From<UserSpecifierDTO> for UserSpecifier {
    fn from(dto: UserSpecifierDTO) -> Self {
        match dto {
            UserSpecifierDTO::Any => UserSpecifier::Any,
            UserSpecifierDTO::Group(ids) => UserSpecifier::Group(
                ids.into_iter()
                    .map(|id| *HelperMapper::to_uuid(id).expect("invalid uuid").as_bytes())
                    .collect(),
            ),
            UserSpecifierDTO::Id(ids) => UserSpecifier::Id(
                ids.into_iter()
                    .map(|id| *HelperMapper::to_uuid(id).expect("invalid uuid").as_bytes())
                    .collect(),
            ),
        }
    }
}

impl From<UserSpecifier> for UserSpecifierDTO {
    fn from(specifier: UserSpecifier) -> Self {
        match specifier {
            UserSpecifier::Any => UserSpecifierDTO::Any,
            UserSpecifier::Group(ids) => UserSpecifierDTO::Group(
                ids.into_iter()
                    .map(|id| Uuid::from_bytes(id).hyphenated().to_string())
                    .collect::<Vec<_>>(),
            ),
            UserSpecifier::Id(ids) => UserSpecifierDTO::Id(
                ids.into_iter()
                    .map(|id| Uuid::from_bytes(id).hyphenated().to_string())
                    .collect::<Vec<_>>(),
            ),
        }
    }
}

impl From<station_api::ResourceSpecifierDTO> for ResourceSpecifier {
    fn from(dto: station_api::ResourceSpecifierDTO) -> Self {
        match dto {
            station_api::ResourceSpecifierDTO::Any => ResourceSpecifier::Any,
            station_api::ResourceSpecifierDTO::Resource(resource) => {
                ResourceSpecifier::Resource(resource.into())
            }
        }
    }
}

impl From<ResourceSpecifier> for station_api::ResourceSpecifierDTO {
    fn from(specifier: ResourceSpecifier) -> Self {
        match specifier {
            ResourceSpecifier::Any => station_api::ResourceSpecifierDTO::Any,
            ResourceSpecifier::Resource(resource) => {
                station_api::ResourceSpecifierDTO::Resource(resource.into())
            }
        }
    }
}

impl RequestPolicy {
    pub fn to_dto(self) -> station_api::RequestPolicyDTO {
        station_api::RequestPolicyDTO {
            id: Uuid::from_bytes(self.id).hyphenated().to_string(),
            specifier: self.specifier.into(),
            rule: self.rule.into(),
        }
    }
}

impl From<RequestSpecifier> for station_api::RequestSpecifierDTO {
    fn from(specifier: RequestSpecifier) -> Self {
        match specifier {
            RequestSpecifier::AddAccount => station_api::RequestSpecifierDTO::AddAccount,
            RequestSpecifier::AddUser => station_api::RequestSpecifierDTO::AddUser,
            RequestSpecifier::EditAccount(account) => {
                station_api::RequestSpecifierDTO::EditAccount(account.into())
            }
            RequestSpecifier::EditUser(user) => {
                station_api::RequestSpecifierDTO::EditUser(user.into())
            }
            RequestSpecifier::AddAddressBookEntry => {
                station_api::RequestSpecifierDTO::AddAddressBookEntry
            }
            RequestSpecifier::EditAddressBookEntry(address_book_entry) => {
                station_api::RequestSpecifierDTO::EditAddressBookEntry(address_book_entry.into())
            }
            RequestSpecifier::RemoveAddressBookEntry(address_book_entry) => {
                station_api::RequestSpecifierDTO::RemoveAddressBookEntry(address_book_entry.into())
            }
            RequestSpecifier::Transfer(account) => {
                station_api::RequestSpecifierDTO::Transfer(account.into())
            }
            RequestSpecifier::SystemUpgrade => station_api::RequestSpecifierDTO::SystemUpgrade,
            RequestSpecifier::SetDisasterRecovery => {
                station_api::RequestSpecifierDTO::SetDisasterRecovery
            }
            RequestSpecifier::ChangeExternalCanister(target) => {
                station_api::RequestSpecifierDTO::ChangeExternalCanister(target.into())
            }
            RequestSpecifier::FundExternalCanister(target) => {
                station_api::RequestSpecifierDTO::FundExternalCanister(target.into())
            }
            RequestSpecifier::CreateExternalCanister => {
                station_api::RequestSpecifierDTO::CreateExternalCanister
            }
            RequestSpecifier::CallExternalCanister(target) => {
                station_api::RequestSpecifierDTO::CallExternalCanister(target.into())
            }
            RequestSpecifier::EditPermission(policy) => {
                station_api::RequestSpecifierDTO::EditPermission(policy.into())
            }
            RequestSpecifier::AddRequestPolicy => {
                station_api::RequestSpecifierDTO::AddRequestPolicy
            }
            RequestSpecifier::EditRequestPolicy(policy) => {
                station_api::RequestSpecifierDTO::EditRequestPolicy(policy.into())
            }
            RequestSpecifier::RemoveRequestPolicy(policy) => {
                station_api::RequestSpecifierDTO::RemoveRequestPolicy(policy.into())
            }
            RequestSpecifier::AddUserGroup => station_api::RequestSpecifierDTO::AddUserGroup,
            RequestSpecifier::EditUserGroup(group) => {
                station_api::RequestSpecifierDTO::EditUserGroup(group.into())
            }
            RequestSpecifier::RemoveUserGroup(group) => {
                station_api::RequestSpecifierDTO::RemoveUserGroup(group.into())
            }
            RequestSpecifier::ManageSystemInfo => {
                station_api::RequestSpecifierDTO::ManageSystemInfo
            }
            RequestSpecifier::AddAsset => station_api::RequestSpecifierDTO::AddAsset,
            RequestSpecifier::EditAsset(resource_ids) => {
                station_api::RequestSpecifierDTO::EditAsset(resource_ids.into())
            }
            RequestSpecifier::RemoveAsset(resource_ids) => {
                station_api::RequestSpecifierDTO::RemoveAsset(resource_ids.into())
            }

            RequestSpecifier::AddNamedRule => station_api::RequestSpecifierDTO::AddNamedRule,
            RequestSpecifier::EditNamedRule(resource_ids) => {
                station_api::RequestSpecifierDTO::EditNamedRule(resource_ids.into())
            }
            RequestSpecifier::RemoveNamedRule(resource_ids) => {
                station_api::RequestSpecifierDTO::RemoveNamedRule(resource_ids.into())
            }
        }
    }
}

impl From<station_api::RequestSpecifierDTO> for RequestSpecifier {
    fn from(dto: station_api::RequestSpecifierDTO) -> Self {
        match dto {
            station_api::RequestSpecifierDTO::AddAccount => RequestSpecifier::AddAccount,
            station_api::RequestSpecifierDTO::AddUser => RequestSpecifier::AddUser,
            station_api::RequestSpecifierDTO::EditAccount(account) => {
                RequestSpecifier::EditAccount(account.into())
            }
            station_api::RequestSpecifierDTO::EditUser(user) => {
                RequestSpecifier::EditUser(user.into())
            }
            station_api::RequestSpecifierDTO::AddAddressBookEntry => {
                RequestSpecifier::AddAddressBookEntry
            }
            station_api::RequestSpecifierDTO::EditAddressBookEntry(address_book_entry) => {
                RequestSpecifier::EditAddressBookEntry(address_book_entry.into())
            }
            station_api::RequestSpecifierDTO::RemoveAddressBookEntry(address_book_entry) => {
                RequestSpecifier::RemoveAddressBookEntry(address_book_entry.into())
            }
            station_api::RequestSpecifierDTO::Transfer(transfer_specifier) => {
                RequestSpecifier::Transfer(transfer_specifier.into())
            }
            station_api::RequestSpecifierDTO::SystemUpgrade => RequestSpecifier::SystemUpgrade,
            station_api::RequestSpecifierDTO::SetDisasterRecovery => {
                RequestSpecifier::SetDisasterRecovery
            }
            station_api::RequestSpecifierDTO::ChangeExternalCanister(target) => {
                RequestSpecifier::ChangeExternalCanister(target.into())
            }
            station_api::RequestSpecifierDTO::FundExternalCanister(target) => {
                RequestSpecifier::FundExternalCanister(target.into())
            }
            station_api::RequestSpecifierDTO::CreateExternalCanister => {
                RequestSpecifier::CreateExternalCanister
            }
            station_api::RequestSpecifierDTO::CallExternalCanister(target) => {
                RequestSpecifier::CallExternalCanister(target.into())
            }
            station_api::RequestSpecifierDTO::EditPermission(policy) => {
                RequestSpecifier::EditPermission(policy.into())
            }
            station_api::RequestSpecifierDTO::AddRequestPolicy => {
                RequestSpecifier::AddRequestPolicy
            }
            station_api::RequestSpecifierDTO::EditRequestPolicy(policy) => {
                RequestSpecifier::EditRequestPolicy(policy.into())
            }
            station_api::RequestSpecifierDTO::RemoveRequestPolicy(policy) => {
                RequestSpecifier::RemoveRequestPolicy(policy.into())
            }
            station_api::RequestSpecifierDTO::AddUserGroup => RequestSpecifier::AddUserGroup,
            station_api::RequestSpecifierDTO::EditUserGroup(group) => {
                RequestSpecifier::EditUserGroup(group.into())
            }
            station_api::RequestSpecifierDTO::RemoveUserGroup(group) => {
                RequestSpecifier::RemoveUserGroup(group.into())
            }
            station_api::RequestSpecifierDTO::ManageSystemInfo => {
                RequestSpecifier::ManageSystemInfo
            }
            station_api::RequestSpecifierDTO::AddAsset => RequestSpecifier::AddAsset,
            station_api::RequestSpecifierDTO::EditAsset(resource_ids) => {
                RequestSpecifier::EditAsset(resource_ids.into())
            }
            station_api::RequestSpecifierDTO::RemoveAsset(resource_ids) => {
                RequestSpecifier::RemoveAsset(resource_ids.into())
            }

            station_api::RequestSpecifierDTO::AddNamedRule => RequestSpecifier::AddNamedRule,
            station_api::RequestSpecifierDTO::EditNamedRule(resource_ids) => {
                RequestSpecifier::EditNamedRule(resource_ids.into())
            }
            station_api::RequestSpecifierDTO::RemoveNamedRule(resource_ids) => {
                RequestSpecifier::RemoveNamedRule(resource_ids.into())
            }
        }
    }
}

impl From<RequestPolicyCallerPrivileges> for station_api::RequestPolicyCallerPrivilegesDTO {
    fn from(privileges: RequestPolicyCallerPrivileges) -> Self {
        station_api::RequestPolicyCallerPrivilegesDTO {
            id: Uuid::from_bytes(privileges.id).hyphenated().to_string(),
            can_delete: privileges.can_delete,
            can_edit: privileges.can_edit,
        }
    }
}

impl RequestSpecifier {
    /// Whether this specifier is narrower than the resource index keys it is filed under.
    ///
    /// Such a policy is selected by the index for operations it does not govern, so every
    /// lookup through the index must confirm the match with [`RequestSpecifier::governs`].
    pub fn narrows_index(&self) -> bool {
        matches!(
            self,
            RequestSpecifier::EditPermission(ResourceSpecifier::Resource(_))
        )
    }

    /// Whether a policy with this specifier governs `operation`.
    ///
    /// The resource index only answers "does the operation emit one of the keys this policy is
    /// filed under". That is exact for every specifier except those reported by
    /// [`RequestSpecifier::narrows_index`], which are filed under a coarser key and must be
    /// checked against the operation itself.
    pub fn governs(&self, operation: &RequestOperation) -> bool {
        match self {
            RequestSpecifier::EditPermission(ResourceSpecifier::Resource(target)) => {
                match operation {
                    RequestOperation::EditPermission(op) => op.input.resource == *target,
                    _ => false,
                }
            }
            _ => true,
        }
    }

    pub fn to_resources(&self) -> Vec<Resource> {
        match self {
            RequestSpecifier::AddAccount => vec![Resource::Account(AccountResourceAction::Create)],
            RequestSpecifier::AddUser => vec![Resource::User(UserResourceAction::Create)],
            RequestSpecifier::ManageSystemInfo => {
                vec![Resource::System(SystemResourceAction::ManageSystemInfo)]
            }

            RequestSpecifier::Transfer(account_specifier) => match account_specifier {
                ResourceIds::Any => vec![Resource::Account(AccountResourceAction::Transfer(
                    ResourceId::Any,
                ))],
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| {
                        Resource::Account(AccountResourceAction::Transfer(ResourceId::Id(*id)))
                    })
                    .collect::<_>(),
            },

            RequestSpecifier::EditUser(user_spec) => match user_spec {
                ResourceIds::Any => {
                    vec![Resource::User(UserResourceAction::Update(ResourceId::Any))]
                }
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::User(UserResourceAction::Update(ResourceId::Id(*id))))
                    .collect::<_>(),
            },

            RequestSpecifier::EditAccount(resource_ids) => match resource_ids {
                ResourceIds::Any => vec![Resource::Account(AccountResourceAction::Update(
                    ResourceId::Any,
                ))],
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::Account(AccountResourceAction::Update(ResourceId::Id(*id))))
                    .collect::<_>(),
            },
            RequestSpecifier::AddAddressBookEntry => {
                vec![Resource::AddressBook(ResourceAction::Create)]
            }

            RequestSpecifier::EditAddressBookEntry(resource_ids) => match resource_ids {
                ResourceIds::Any => vec![Resource::AddressBook(ResourceAction::Update(
                    ResourceId::Any,
                ))],
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::AddressBook(ResourceAction::Update(ResourceId::Id(*id))))
                    .collect::<_>(),
            },
            RequestSpecifier::RemoveAddressBookEntry(resource_ids) => match resource_ids {
                ResourceIds::Any => vec![Resource::AddressBook(ResourceAction::Delete(
                    ResourceId::Any,
                ))],
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::AddressBook(ResourceAction::Delete(ResourceId::Id(*id))))
                    .collect::<_>(),
            },
            RequestSpecifier::SetDisasterRecovery | RequestSpecifier::SystemUpgrade => {
                vec![Resource::System(SystemResourceAction::Upgrade)]
            }
            RequestSpecifier::ChangeExternalCanister(target) => {
                vec![Resource::ExternalCanister(
                    ExternalCanisterResourceAction::Change(target.clone()),
                )]
            }
            RequestSpecifier::FundExternalCanister(target) => {
                vec![Resource::ExternalCanister(
                    ExternalCanisterResourceAction::Fund(target.clone()),
                )]
            }
            RequestSpecifier::CreateExternalCanister => {
                vec![Resource::ExternalCanister(
                    ExternalCanisterResourceAction::Create,
                )]
            }
            RequestSpecifier::CallExternalCanister(target) => {
                vec![Resource::ExternalCanister(
                    ExternalCanisterResourceAction::Call(target.clone()),
                )]
            }
            // Both scopes index under what the EditPermission *operation* produces. Filing the
            // granular form under its target resource put it in the same bucket as that
            // resource's own operations, where OR-combined evaluation turned a
            // permission-administration rule into an extra approval path for those operations.
            // The index key is therefore coarser than the granular scope; `governs` narrows it
            // back to the targeted resource.
            RequestSpecifier::EditPermission(_) => {
                vec![Resource::Permission(PermissionResourceAction::Update)]
            }
            RequestSpecifier::AddRequestPolicy => {
                vec![Resource::RequestPolicy(ResourceAction::Create)]
            }
            RequestSpecifier::EditRequestPolicy(resources) => match resources {
                ResourceIds::Any => vec![Resource::RequestPolicy(ResourceAction::Update(
                    ResourceId::Any,
                ))],
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::RequestPolicy(ResourceAction::Update(ResourceId::Id(*id))))
                    .collect::<_>(),
            },
            RequestSpecifier::RemoveRequestPolicy(resources) => match resources {
                ResourceIds::Any => vec![Resource::RequestPolicy(ResourceAction::Delete(
                    ResourceId::Any,
                ))],
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::RequestPolicy(ResourceAction::Delete(ResourceId::Id(*id))))
                    .collect::<_>(),
            },
            RequestSpecifier::AddUserGroup => vec![Resource::UserGroup(ResourceAction::Create)],
            RequestSpecifier::EditUserGroup(resources) => match resources {
                ResourceIds::Any => {
                    vec![Resource::UserGroup(ResourceAction::Update(ResourceId::Any))]
                }
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::UserGroup(ResourceAction::Update(ResourceId::Id(*id))))
                    .collect::<_>(),
            },
            RequestSpecifier::RemoveUserGroup(resources) => match resources {
                ResourceIds::Any => {
                    vec![Resource::UserGroup(ResourceAction::Delete(ResourceId::Any))]
                }
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::UserGroup(ResourceAction::Delete(ResourceId::Id(*id))))
                    .collect::<_>(),
            },

            RequestSpecifier::AddAsset => vec![Resource::Asset(ResourceAction::Create)],
            RequestSpecifier::EditAsset(resource_ids) => match resource_ids {
                ResourceIds::Any => vec![Resource::Asset(ResourceAction::Update(ResourceId::Any))],
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::Asset(ResourceAction::Update(ResourceId::Id(*id))))
                    .collect::<_>(),
            },
            RequestSpecifier::RemoveAsset(resource_ids) => match resource_ids {
                ResourceIds::Any => vec![Resource::Asset(ResourceAction::Delete(ResourceId::Any))],
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::Asset(ResourceAction::Delete(ResourceId::Id(*id))))
                    .collect::<_>(),
            },

            RequestSpecifier::AddNamedRule => vec![Resource::NamedRule(ResourceAction::Create)],
            RequestSpecifier::EditNamedRule(resource_ids) => match resource_ids {
                ResourceIds::Any => {
                    vec![Resource::NamedRule(ResourceAction::Update(ResourceId::Any))]
                }
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::NamedRule(ResourceAction::Update(ResourceId::Id(*id))))
                    .collect::<_>(),
            },

            RequestSpecifier::RemoveNamedRule(resource_ids) => match resource_ids {
                ResourceIds::Any => {
                    vec![Resource::NamedRule(ResourceAction::Delete(ResourceId::Any))]
                }
                ResourceIds::Ids(ids) => ids
                    .iter()
                    .map(|id| Resource::NamedRule(ResourceAction::Delete(ResourceId::Id(*id))))
                    .collect::<_>(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        asset_test_utils::mock_asset,
        permission::Allow,
        resource::{
            CallExternalCanisterResourceTarget, ExecutionMethodResourceTarget, ExternalCanisterId,
            ValidationMethodResourceTarget,
        },
        AddAccountOperation, AddAccountOperationInput, AddAddressBookEntryOperation,
        AddAddressBookEntryOperationInput, AddAssetOperation, AddAssetOperationInput,
        AddNamedRuleOperation, AddNamedRuleOperationInput, AddRequestPolicyOperation,
        AddRequestPolicyOperationInput, AddUserGroupOperation, AddUserGroupOperationInput,
        AddUserOperation, AddUserOperationInput, AddressFormat, Blockchain,
        CallExternalCanisterOperation, CallExternalCanisterOperationInput, CanisterInstallMode,
        CanisterInstallModeArgs, CanisterMethod, ChangeExternalCanisterOperation,
        ChangeExternalCanisterOperationInput, ConfigureExternalCanisterOperationInput,
        ConfigureExternalCanisterOperationKind, CreateExternalCanisterOperation,
        CreateExternalCanisterOperationInput, CreateExternalCanisterOperationKind,
        CreateExternalCanisterOperationKindCreateNew, EditAccountOperation,
        EditAccountOperationInput, EditAddressBookEntryOperation,
        EditAddressBookEntryOperationInput, EditAssetOperation, EditAssetOperationInput,
        EditNamedRuleOperation, EditNamedRuleOperationInput, EditPermissionOperation,
        EditPermissionOperationInput, EditRequestPolicyOperation, EditRequestPolicyOperationInput,
        EditUserGroupOperation, EditUserGroupOperationInput, EditUserOperation,
        EditUserOperationInput, ExternalCanisterPermissionsCreateInput,
        ExternalCanisterRequestPoliciesCreateInput, FundExternalCanisterOperationInput,
        FundExternalCanisterOperationKind, FundExternalCanisterSendCyclesInput,
        ManageSystemInfoOperation, ManageSystemInfoOperationInput, Metadata,
        MonitorExternalCanisterOperationInput, MonitorExternalCanisterOperationKind,
        PruneExternalCanisterOperation, PruneExternalCanisterOperationInput,
        PruneExternalCanisterResource, RemoveAddressBookEntryOperation,
        RemoveAddressBookEntryOperationInput, RemoveAssetOperation, RemoveAssetOperationInput,
        RemoveNamedRuleOperation, RemoveNamedRuleOperationInput, RemoveRequestPolicyOperation,
        RemoveRequestPolicyOperationInput, RemoveUserGroupOperation, RemoveUserGroupOperationInput,
        RequestOperationType, RestoreExternalCanisterOperation,
        RestoreExternalCanisterOperationInput, SetDisasterRecoveryOperation,
        SetDisasterRecoveryOperationInput, SnapshotExternalCanisterOperation,
        SnapshotExternalCanisterOperationInput, SystemRestoreOperation,
        SystemRestoreOperationInput, SystemRestoreTarget, SystemUpgradeOperation,
        SystemUpgradeOperationInput, SystemUpgradeTarget, TokenStandard, TransferOperation,
        TransferOperationInput, UserStatus,
    };
    use candid::Principal;
    use std::collections::BTreeSet;
    use strum::VariantNames;

    /// The id every sample operation targets.
    const TARGET: [u8; 16] = [7; 16];
    /// An id no sample operation targets.
    const OTHER: [u8; 16] = [8; 16];

    fn target_canister() -> Principal {
        Principal::from_slice(&[7; 10])
    }

    fn other_canister() -> Principal {
        Principal::from_slice(&[8; 10])
    }

    fn target_method() -> CanisterMethod {
        CanisterMethod {
            canister_id: target_canister(),
            method_name: "target_method".to_string(),
        }
    }

    fn target_permission_resource() -> Resource {
        Resource::Account(AccountResourceAction::Transfer(ResourceId::Id(TARGET)))
    }

    fn other_permission_resource() -> Resource {
        Resource::Account(AccountResourceAction::Transfer(ResourceId::Id(OTHER)))
    }

    /// One operation per `RequestOperation` variant, each targeting `TARGET`, `target_canister()`,
    /// `target_method()` or `target_permission_resource()` where it has a target.
    fn sample_operations() -> Vec<RequestOperation> {
        let canister_id = target_canister();

        vec![
            RequestOperation::Transfer(TransferOperation {
                transfer_id: None,
                asset: mock_asset(),
                fee: None,
                input: TransferOperationInput {
                    from_account_id: TARGET,
                    from_asset_id: [0; 16],
                    with_standard: TokenStandard::InternetComputerNative,
                    to: "0x1234567890abcdef".to_string(),
                    amount: 100u64.into(),
                    metadata: Metadata::default(),
                    network: "mainnet".to_string(),
                    fee: None,
                },
            }),
            RequestOperation::AddAccount(AddAccountOperation {
                account_id: None,
                input: AddAccountOperationInput {
                    name: "account".to_string(),
                    assets: vec![],
                    metadata: Metadata::default(),
                    read_permission: Allow::default(),
                    configs_permission: Allow::default(),
                    transfer_permission: Allow::default(),
                    configs_request_policy: None,
                    transfer_request_policy: None,
                },
            }),
            RequestOperation::EditAccount(EditAccountOperation {
                input: EditAccountOperationInput {
                    account_id: TARGET,
                    change_assets: None,
                    name: None,
                    read_permission: None,
                    configs_permission: None,
                    transfer_permission: None,
                    configs_request_policy: None,
                    transfer_request_policy: None,
                },
            }),
            RequestOperation::AddAddressBookEntry(AddAddressBookEntryOperation {
                address_book_entry_id: None,
                input: AddAddressBookEntryOperationInput {
                    address_owner: "owner".to_string(),
                    address: "address".to_string(),
                    address_format: AddressFormat::ICPAccountIdentifier,
                    blockchain: Blockchain::InternetComputer,
                    labels: vec![],
                    metadata: vec![],
                },
            }),
            RequestOperation::EditAddressBookEntry(EditAddressBookEntryOperation {
                input: EditAddressBookEntryOperationInput {
                    address_book_entry_id: TARGET,
                    address_owner: None,
                    change_metadata: None,
                    labels: None,
                },
            }),
            RequestOperation::RemoveAddressBookEntry(RemoveAddressBookEntryOperation {
                input: RemoveAddressBookEntryOperationInput {
                    address_book_entry_id: TARGET,
                },
            }),
            RequestOperation::AddUser(AddUserOperation {
                user_id: None,
                input: AddUserOperationInput {
                    name: "user".to_string(),
                    identities: vec![],
                    groups: vec![],
                    status: UserStatus::Active,
                },
            }),
            RequestOperation::EditUser(EditUserOperation {
                input: EditUserOperationInput {
                    user_id: TARGET,
                    name: None,
                    identities: None,
                    groups: None,
                    status: None,
                    cancel_pending_requests: None,
                },
            }),
            RequestOperation::EditPermission(EditPermissionOperation {
                input: EditPermissionOperationInput {
                    resource: target_permission_resource(),
                    auth_scope: None,
                    users: None,
                    user_groups: None,
                },
            }),
            RequestOperation::AddUserGroup(AddUserGroupOperation {
                user_group_id: None,
                input: AddUserGroupOperationInput {
                    name: "group".to_string(),
                },
            }),
            RequestOperation::EditUserGroup(EditUserGroupOperation {
                input: EditUserGroupOperationInput {
                    user_group_id: TARGET,
                    name: "group".to_string(),
                },
            }),
            RequestOperation::RemoveUserGroup(RemoveUserGroupOperation {
                input: RemoveUserGroupOperationInput {
                    user_group_id: TARGET,
                },
            }),
            RequestOperation::SystemUpgrade(SystemUpgradeOperation {
                module_checksum: vec![],
                arg_checksum: None,
                take_backup_snapshot: None,
                input: SystemUpgradeOperationInput {
                    target: SystemUpgradeTarget::UpgradeStation,
                    module: vec![],
                    module_extra_chunks: None,
                    arg: None,
                    take_backup_snapshot: None,
                },
            }),
            RequestOperation::SystemRestore(SystemRestoreOperation {
                input: SystemRestoreOperationInput {
                    target: SystemRestoreTarget::RestoreStation,
                    snapshot_id: vec![],
                },
            }),
            RequestOperation::ChangeExternalCanister(ChangeExternalCanisterOperation {
                module_checksum: vec![],
                arg_checksum: None,
                input: ChangeExternalCanisterOperationInput {
                    canister_id,
                    mode: CanisterInstallMode::Install(CanisterInstallModeArgs {}),
                    module: vec![],
                    module_extra_chunks: None,
                    arg: None,
                },
            }),
            RequestOperation::ConfigureExternalCanister(ConfigureExternalCanisterOperationInput {
                canister_id,
                kind: ConfigureExternalCanisterOperationKind::SoftDelete,
            }),
            RequestOperation::CreateExternalCanister(CreateExternalCanisterOperation {
                canister_id: None,
                input: CreateExternalCanisterOperationInput {
                    kind: CreateExternalCanisterOperationKind::CreateNew(
                        CreateExternalCanisterOperationKindCreateNew {
                            initial_cycles: None,
                            subnet_selection: None,
                        },
                    ),
                    name: "canister".to_string(),
                    description: None,
                    labels: None,
                    metadata: None,
                    permissions: ExternalCanisterPermissionsCreateInput {
                        read: Allow::default(),
                        change: Allow::default(),
                        calls: vec![],
                    },
                    request_policies: ExternalCanisterRequestPoliciesCreateInput {
                        change: vec![],
                        calls: vec![],
                    },
                },
            }),
            RequestOperation::CallExternalCanister(CallExternalCanisterOperation {
                input: CallExternalCanisterOperationInput {
                    validation_method: None,
                    execution_method: target_method(),
                    arg: None,
                    execution_method_cycles: None,
                },
                arg_checksum: None,
                arg_rendering: None,
                execution_method_reply: None,
            }),
            RequestOperation::FundExternalCanister(FundExternalCanisterOperationInput {
                canister_id,
                kind: FundExternalCanisterOperationKind::Send(
                    FundExternalCanisterSendCyclesInput { cycles: 1 },
                ),
            }),
            RequestOperation::MonitorExternalCanister(MonitorExternalCanisterOperationInput {
                canister_id,
                kind: MonitorExternalCanisterOperationKind::Stop,
            }),
            RequestOperation::SnapshotExternalCanister(SnapshotExternalCanisterOperation {
                snapshot_id: None,
                input: SnapshotExternalCanisterOperationInput {
                    canister_id,
                    replace_snapshot: None,
                    force: false,
                },
            }),
            RequestOperation::RestoreExternalCanister(RestoreExternalCanisterOperation {
                input: RestoreExternalCanisterOperationInput {
                    canister_id,
                    snapshot_id: vec![],
                },
            }),
            RequestOperation::PruneExternalCanister(PruneExternalCanisterOperation {
                input: PruneExternalCanisterOperationInput {
                    canister_id,
                    prune: PruneExternalCanisterResource::ChunkStore,
                },
            }),
            RequestOperation::AddRequestPolicy(AddRequestPolicyOperation {
                policy_id: None,
                input: AddRequestPolicyOperationInput {
                    specifier: RequestSpecifier::AddAccount,
                    rule: RequestPolicyRule::AutoApproved,
                },
            }),
            RequestOperation::EditRequestPolicy(EditRequestPolicyOperation {
                input: EditRequestPolicyOperationInput {
                    policy_id: TARGET,
                    specifier: None,
                    rule: None,
                },
            }),
            RequestOperation::RemoveRequestPolicy(RemoveRequestPolicyOperation {
                input: RemoveRequestPolicyOperationInput { policy_id: TARGET },
            }),
            RequestOperation::ManageSystemInfo(ManageSystemInfoOperation {
                input: ManageSystemInfoOperationInput {
                    name: None,
                    cycle_obtain_strategy: None,
                    max_station_backup_snapshots: None,
                    max_upgrader_backup_snapshots: None,
                },
            }),
            RequestOperation::SetDisasterRecovery(SetDisasterRecoveryOperation {
                input: SetDisasterRecoveryOperationInput { committee: None },
            }),
            RequestOperation::AddAsset(AddAssetOperation {
                asset_id: None,
                input: AddAssetOperationInput {
                    name: "asset".to_string(),
                    symbol: "AST".to_string(),
                    decimals: 8,
                    metadata: Metadata::default(),
                    blockchain: Blockchain::InternetComputer,
                    standards: vec![],
                },
            }),
            RequestOperation::EditAsset(EditAssetOperation {
                input: EditAssetOperationInput {
                    asset_id: TARGET,
                    name: None,
                    symbol: None,
                    change_metadata: None,
                    blockchain: None,
                    standards: None,
                },
            }),
            RequestOperation::RemoveAsset(RemoveAssetOperation {
                input: RemoveAssetOperationInput { asset_id: TARGET },
            }),
            RequestOperation::AddNamedRule(AddNamedRuleOperation {
                named_rule_id: None,
                input: AddNamedRuleOperationInput {
                    name: "rule".to_string(),
                    description: None,
                    rule: RequestPolicyRule::AutoApproved,
                },
            }),
            RequestOperation::EditNamedRule(EditNamedRuleOperation {
                input: EditNamedRuleOperationInput {
                    named_rule_id: TARGET,
                    name: None,
                    description: None,
                    rule: None,
                },
            }),
            RequestOperation::RemoveNamedRule(RemoveNamedRuleOperation {
                input: RemoveNamedRuleOperationInput {
                    named_rule_id: TARGET,
                },
            }),
        ]
    }

    /// Fails to compile when a `RequestOperation` variant is added, so that `sample_operations`
    /// is extended with it. Each arm is the index of that variant's sample.
    fn sample_index(operation: &RequestOperation) -> usize {
        match operation {
            RequestOperation::Transfer(_) => 0,
            RequestOperation::AddAccount(_) => 1,
            RequestOperation::EditAccount(_) => 2,
            RequestOperation::AddAddressBookEntry(_) => 3,
            RequestOperation::EditAddressBookEntry(_) => 4,
            RequestOperation::RemoveAddressBookEntry(_) => 5,
            RequestOperation::AddUser(_) => 6,
            RequestOperation::EditUser(_) => 7,
            RequestOperation::EditPermission(_) => 8,
            RequestOperation::AddUserGroup(_) => 9,
            RequestOperation::EditUserGroup(_) => 10,
            RequestOperation::RemoveUserGroup(_) => 11,
            RequestOperation::SystemUpgrade(_) => 12,
            RequestOperation::SystemRestore(_) => 13,
            RequestOperation::ChangeExternalCanister(_) => 14,
            RequestOperation::ConfigureExternalCanister(_) => 15,
            RequestOperation::CreateExternalCanister(_) => 16,
            RequestOperation::CallExternalCanister(_) => 17,
            RequestOperation::FundExternalCanister(_) => 18,
            RequestOperation::MonitorExternalCanister(_) => 19,
            RequestOperation::SnapshotExternalCanister(_) => 20,
            RequestOperation::RestoreExternalCanister(_) => 21,
            RequestOperation::PruneExternalCanister(_) => 22,
            RequestOperation::AddRequestPolicy(_) => 23,
            RequestOperation::EditRequestPolicy(_) => 24,
            RequestOperation::RemoveRequestPolicy(_) => 25,
            RequestOperation::ManageSystemInfo(_) => 26,
            RequestOperation::SetDisasterRecovery(_) => 27,
            RequestOperation::AddAsset(_) => 28,
            RequestOperation::EditAsset(_) => 29,
            RequestOperation::RemoveAsset(_) => 30,
            RequestOperation::AddNamedRule(_) => 31,
            RequestOperation::EditNamedRule(_) => 32,
            RequestOperation::RemoveNamedRule(_) => 33,
        }
    }

    /// The `Any`, matching-id and non-matching-id forms of a `ResourceIds` specifier. Only the
    /// first two govern the sample operations, which all target `TARGET`.
    fn id_forms(
        specifier: fn(ResourceIds) -> RequestSpecifier,
        governs: Vec<RequestOperationType>,
    ) -> Vec<(RequestSpecifier, Vec<RequestOperationType>)> {
        vec![
            (specifier(ResourceIds::Any), governs.clone()),
            (specifier(ResourceIds::Ids(vec![TARGET])), governs),
            (specifier(ResourceIds::Ids(vec![OTHER])), vec![]),
        ]
    }

    fn canister_forms(
        specifier: fn(ExternalCanisterId) -> RequestSpecifier,
        governs: Vec<RequestOperationType>,
    ) -> Vec<(RequestSpecifier, Vec<RequestOperationType>)> {
        vec![
            (specifier(ExternalCanisterId::Any), governs.clone()),
            (
                specifier(ExternalCanisterId::Canister(target_canister())),
                governs,
            ),
            (
                specifier(ExternalCanisterId::Canister(other_canister())),
                vec![],
            ),
        ]
    }

    /// Every `RequestSpecifier` variant, in each of its scopes, with the operation types a policy
    /// using it is meant to govern among `sample_operations()`.
    fn sample_specifiers() -> Vec<(RequestSpecifier, Vec<RequestOperationType>)> {
        use RequestOperationType as T;

        // Deliberately shared keys. All three system operations are approved under the same
        // `System(Upgrade)` policy, as are all mutations of an external canister under `Change`
        // and its cycle top-ups and monitoring under `Fund`.
        let system = vec![T::SystemUpgrade, T::SystemRestore, T::SetDisasterRecovery];
        let change_canister = vec![
            T::ChangeExternalCanister,
            T::ConfigureExternalCanister,
            T::SnapshotExternalCanister,
            T::RestoreExternalCanister,
            T::PruneExternalCanister,
        ];
        let fund_canister = vec![T::FundExternalCanister, T::MonitorExternalCanister];

        let call = |validation_method, execution_method| {
            RequestSpecifier::CallExternalCanister(CallExternalCanisterResourceTarget {
                validation_method,
                execution_method,
            })
        };

        let mut specifiers = vec![
            (RequestSpecifier::AddAccount, vec![T::AddAccount]),
            (RequestSpecifier::AddUser, vec![T::AddUser]),
            (
                RequestSpecifier::AddAddressBookEntry,
                vec![T::AddAddressBookEntry],
            ),
            (RequestSpecifier::SetDisasterRecovery, system.clone()),
            (RequestSpecifier::SystemUpgrade, system),
            (
                RequestSpecifier::CreateExternalCanister,
                vec![T::CreateExternalCanister],
            ),
            (
                call(
                    ValidationMethodResourceTarget::No,
                    ExecutionMethodResourceTarget::Any,
                ),
                vec![T::CallExternalCanister],
            ),
            (
                call(
                    ValidationMethodResourceTarget::No,
                    ExecutionMethodResourceTarget::ExecutionMethod(CanisterMethod {
                        canister_id: target_canister(),
                        method_name: CanisterMethod::WILDCARD.to_string(),
                    }),
                ),
                vec![T::CallExternalCanister],
            ),
            (
                call(
                    ValidationMethodResourceTarget::No,
                    ExecutionMethodResourceTarget::ExecutionMethod(target_method()),
                ),
                vec![T::CallExternalCanister],
            ),
            (
                call(
                    ValidationMethodResourceTarget::No,
                    ExecutionMethodResourceTarget::ExecutionMethod(CanisterMethod {
                        canister_id: other_canister(),
                        method_name: CanisterMethod::WILDCARD.to_string(),
                    }),
                ),
                vec![],
            ),
            (
                call(
                    ValidationMethodResourceTarget::ValidationMethod(target_method()),
                    ExecutionMethodResourceTarget::Any,
                ),
                vec![],
            ),
            (
                RequestSpecifier::EditPermission(ResourceSpecifier::Any),
                vec![T::EditPermission],
            ),
            (
                RequestSpecifier::EditPermission(ResourceSpecifier::Resource(
                    target_permission_resource(),
                )),
                vec![T::EditPermission],
            ),
            (
                RequestSpecifier::EditPermission(ResourceSpecifier::Resource(
                    other_permission_resource(),
                )),
                vec![],
            ),
            (
                RequestSpecifier::AddRequestPolicy,
                vec![T::AddRequestPolicy],
            ),
            (RequestSpecifier::AddUserGroup, vec![T::AddUserGroup]),
            (
                RequestSpecifier::ManageSystemInfo,
                vec![T::ManageSystemInfo],
            ),
            (RequestSpecifier::AddAsset, vec![T::AddAsset]),
            (RequestSpecifier::AddNamedRule, vec![T::AddNamedRule]),
        ];

        specifiers.extend(canister_forms(
            RequestSpecifier::ChangeExternalCanister,
            change_canister,
        ));
        specifiers.extend(canister_forms(
            RequestSpecifier::FundExternalCanister,
            fund_canister,
        ));

        for (specifier, governs) in [
            (
                RequestSpecifier::EditAccount as fn(ResourceIds) -> RequestSpecifier,
                T::EditAccount,
            ),
            (RequestSpecifier::EditUser, T::EditUser),
            (
                RequestSpecifier::EditAddressBookEntry,
                T::EditAddressBookEntry,
            ),
            (
                RequestSpecifier::RemoveAddressBookEntry,
                T::RemoveAddressBookEntry,
            ),
            (RequestSpecifier::Transfer, T::Transfer),
            (RequestSpecifier::EditRequestPolicy, T::EditRequestPolicy),
            (
                RequestSpecifier::RemoveRequestPolicy,
                T::RemoveRequestPolicy,
            ),
            (RequestSpecifier::EditUserGroup, T::EditUserGroup),
            (RequestSpecifier::RemoveUserGroup, T::RemoveUserGroup),
            (RequestSpecifier::EditAsset, T::EditAsset),
            (RequestSpecifier::RemoveAsset, T::RemoveAsset),
            (RequestSpecifier::EditNamedRule, T::EditNamedRule),
            (RequestSpecifier::RemoveNamedRule, T::RemoveNamedRule),
        ] {
            specifiers.extend(id_forms(specifier, vec![governs]));
        }

        specifiers
    }

    /// The policy lookup, as `find_governing_policies` performs it, for one policy and one
    /// operation: the index selects the policy, and the specifier confirms it.
    fn is_selected(specifier: &RequestSpecifier, operation: &RequestOperation) -> bool {
        let operation_keys = operation.to_resources();

        specifier
            .to_resources()
            .iter()
            .any(|key| operation_keys.contains(key))
            && specifier.governs(operation)
    }

    #[test]
    fn sample_tables_cover_every_variant() {
        let operations = sample_operations();
        for (index, operation) in operations.iter().enumerate() {
            assert_eq!(
                sample_index(operation),
                index,
                "{operation} is out of place"
            );
        }
        assert_eq!(operations.len(), 34);

        let covered = sample_specifiers()
            .iter()
            .map(|(specifier, _)| specifier.to_string())
            .collect::<BTreeSet<_>>();
        let all = RequestSpecifier::VARIANTS
            .iter()
            .map(|name| name.to_string())
            .collect::<BTreeSet<_>>();
        assert_eq!(covered, all);
    }

    /// Round-trip invariant over every specifier variant and every operation: a policy is
    /// selected for an operation if and only if it is meant to govern it, and when it is, every
    /// key it is filed under is one that operation emits.
    #[test]
    fn every_specifier_selects_exactly_the_operations_it_governs() {
        let operations = sample_operations();
        let mut failures = Vec::new();

        for (specifier, governed) in sample_specifiers() {
            let keys = specifier.to_resources();
            assert!(!keys.is_empty(), "{specifier:?} is filed under no key");

            for operation in &operations {
                let operation_type = RequestOperationType::from(operation.clone());
                let expected = governed.contains(&operation_type);

                if is_selected(&specifier, operation) != expected {
                    failures.push(format!(
                        "{specifier:?} {} {operation_type:?} (filed under {keys:?}, operation \
                         emits {:?})",
                        if expected { "misses" } else { "selects" },
                        operation.to_resources(),
                    ));
                }

                if expected {
                    let operation_keys = operation.to_resources();
                    if let Some(key) = keys.iter().find(|key| !operation_keys.contains(key)) {
                        failures.push(format!(
                            "{specifier:?} is filed under {key:?}, which {operation_type:?} \
                             never emits"
                        ));
                    }
                }
            }
        }

        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn edit_permission_specifier_indexes_under_the_operation_resource() {
        let expected = vec![Resource::Permission(PermissionResourceAction::Update)];

        let scoped = RequestSpecifier::EditPermission(ResourceSpecifier::Resource(
            target_permission_resource(),
        ));
        let any = RequestSpecifier::EditPermission(ResourceSpecifier::Any);

        assert_eq!(scoped.to_resources(), expected);
        assert_eq!(any.to_resources(), expected);
    }

    #[test]
    fn only_the_granular_edit_permission_specifier_narrows_its_index_key() {
        for (specifier, _) in sample_specifiers() {
            assert_eq!(
                specifier.narrows_index(),
                matches!(
                    specifier,
                    RequestSpecifier::EditPermission(ResourceSpecifier::Resource(_))
                ),
                "{specifier:?}"
            );
        }
    }
}
