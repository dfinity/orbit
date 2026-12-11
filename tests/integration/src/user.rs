use crate::setup::{setup_new_env, WALLET_ADMIN_USER};
use crate::station_test_data::request_policy::{edit_request_policy, list_request_policies};
use crate::utils::{
    add_user, bump_time_to_avoid_ratelimit, execute_request, get_request, submit_request,
    submit_request_approval, user_test_id, ADMIN_GROUP_ID,
};
use crate::TestEnv;
use orbit_essentials::api::ApiResult;
use pocket_ic::update_candid_as;
use station_api::{
    AddAddressBookEntryOperationInput, AddUserOperationInput, EditPermissionOperationInput,
    EditRequestPolicyOperationInput, EditUserOperationInput, GetRequestInput, GetRequestResponse,
    QuorumDTO, QuorumPercentageDTO, RequestApprovalStatusDTO, RequestOperationDTO,
    RequestOperationInput, RequestPolicyRuleDTO, RequestResourceActionDTO, RequestSpecifierDTO,
    RequestStatusDTO, ResourceIdDTO, SubmitRequestApprovalInput, SubmitRequestApprovalResponse,
    SystemResourceActionDTO, SystemUpgradeOperationInput, SystemUpgradeTargetDTO, UserSpecifierDTO,
    UserStatusDTO,
};

#[test]
fn cancel_pending_requests() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env();

    // allow anyone to create system upgrade requests
    let add_permission = RequestOperationInput::EditPermission(EditPermissionOperationInput {
        resource: station_api::ResourceDTO::System(SystemResourceActionDTO::Upgrade),
        auth_scope: Some(station_api::AuthScopeDTO::Authenticated),
        user_groups: None,
        users: None,
    });
    execute_request(
        &env,
        WALLET_ADMIN_USER,
        canister_ids.station,
        add_permission,
    )
    .unwrap();

    // register a new user (Alice)
    let alice_user_id = user_test_id(0);
    let add_user = RequestOperationInput::AddUser(AddUserOperationInput {
        name: "Alice".to_string(),
        identities: vec![alice_user_id],
        groups: vec![],
        status: station_api::UserStatusDTO::Active,
    });
    let request_dto =
        execute_request(&env, WALLET_ADMIN_USER, canister_ids.station, add_user).unwrap();
    let alice_user_dto = match request_dto.operation {
        RequestOperationDTO::AddUser(operation) => operation.user.unwrap(),
        _ => panic!("Unexpected request operation: {:?}", request_dto.operation),
    };

    // register a new user (Bob)
    let bob_user_id = user_test_id(1);
    let add_user = RequestOperationInput::AddUser(AddUserOperationInput {
        name: "Bob".to_string(),
        identities: vec![bob_user_id],
        groups: vec![],
        status: station_api::UserStatusDTO::Active,
    });
    execute_request(&env, WALLET_ADMIN_USER, canister_ids.station, add_user).unwrap();

    // Alice makes a bunch of system upgrade requests
    let station_upgrade = RequestOperationInput::SystemUpgrade(SystemUpgradeOperationInput {
        target: SystemUpgradeTargetDTO::UpgradeStation,
        module: vec![],
        module_extra_chunks: None,
        arg: None,
        take_backup_snapshot: None,
    });
    let mut alice_request_dtos = vec![];
    for _ in 0..10 {
        let request_dto = submit_request(
            &env,
            alice_user_id,
            canister_ids.station,
            station_upgrade.clone(),
        );
        bump_time_to_avoid_ratelimit(&env);
        alice_request_dtos.push(request_dto);
    }
    for request_dto in alice_request_dtos.clone() {
        let new_request_dto = get_request(&env, alice_user_id, canister_ids.station, request_dto);
        match new_request_dto.status {
            RequestStatusDTO::Created => (),
            _ => panic!("Unexpected request status: {:?}", new_request_dto.status),
        };
    }

    // Bob makes a bunch of system upgrade requests
    let mut bob_request_dtos = vec![];
    for _ in 0..10 {
        let request_dto = submit_request(
            &env,
            bob_user_id,
            canister_ids.station,
            station_upgrade.clone(),
        );
        bump_time_to_avoid_ratelimit(&env);
        bob_request_dtos.push(request_dto);
    }
    for request_dto in bob_request_dtos.clone() {
        let new_request_dto = get_request(&env, bob_user_id, canister_ids.station, request_dto);
        match new_request_dto.status {
            RequestStatusDTO::Created => (),
            _ => panic!("Unexpected request status: {:?}", new_request_dto.status),
        };
    }

    // the admin makes a no-op `EditUserOperation`
    let edit_user = RequestOperationInput::EditUser(EditUserOperationInput {
        id: alice_user_dto.id.clone(),
        name: None,
        identities: None,
        groups: None,
        status: None,
        cancel_pending_requests: None,
    });
    execute_request(&env, WALLET_ADMIN_USER, canister_ids.station, edit_user).unwrap();
    for request_dto in alice_request_dtos.clone() {
        let new_request_dto = get_request(&env, alice_user_id, canister_ids.station, request_dto);
        match new_request_dto.status {
            RequestStatusDTO::Created => (),
            _ => panic!("Unexpected request status: {:?}", new_request_dto.status),
        };
    }

    // now the admin cancels all Alice's pending requests
    let edit_user = RequestOperationInput::EditUser(EditUserOperationInput {
        id: alice_user_dto.id,
        name: None,
        identities: None,
        groups: None,
        status: None,
        cancel_pending_requests: Some(true),
    });
    execute_request(&env, WALLET_ADMIN_USER, canister_ids.station, edit_user).unwrap();
    for request_dto in alice_request_dtos {
        let new_request_dto = get_request(&env, alice_user_id, canister_ids.station, request_dto);
        match new_request_dto.status {
            RequestStatusDTO::Cancelled { reason } => assert!(reason
                .unwrap()
                .contains("The request has been cancelled by an `EditUserOperation`.")),
            _ => panic!("Unexpected request status: {:?}", new_request_dto.status),
        };
    }
    // leaving Bob's pending requests unchanged
    for request_dto in bob_request_dtos {
        let new_request_dto = get_request(&env, bob_user_id, canister_ids.station, request_dto);
        match new_request_dto.status {
            RequestStatusDTO::Created => (),
            _ => panic!("Unexpected request status: {:?}", new_request_dto.status),
        };
    }
}

#[test]
fn inactive_user_cannot_submit_request_approval() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env();

    // allow anyone to create system upgrade requests and to read every request
    for (resource, auth_scope) in [
        (
            station_api::ResourceDTO::System(SystemResourceActionDTO::Upgrade),
            station_api::AuthScopeDTO::Authenticated,
        ),
        (
            station_api::ResourceDTO::Request(RequestResourceActionDTO::Read(ResourceIdDTO::Any)),
            station_api::AuthScopeDTO::Public,
        ),
    ] {
        let edit_permission = RequestOperationInput::EditPermission(EditPermissionOperationInput {
            resource,
            auth_scope: Some(auth_scope),
            user_groups: None,
            users: None,
        });
        execute_request(
            &env,
            WALLET_ADMIN_USER,
            canister_ids.station,
            edit_permission,
        )
        .unwrap();
    }

    let requester = user_test_id(0);
    add_user(&env, requester, vec![], canister_ids.station);
    let approver = user_test_id(1);
    let approver_dto = add_user(
        &env,
        approver,
        vec![ADMIN_GROUP_ID.hyphenated().to_string()],
        canister_ids.station,
    );

    let station_upgrade = RequestOperationInput::SystemUpgrade(SystemUpgradeOperationInput {
        target: SystemUpgradeTargetDTO::UpgradeStation,
        module: vec![],
        module_extra_chunks: None,
        arg: None,
        take_backup_snapshot: None,
    });
    let first_request = submit_request(
        &env,
        requester,
        canister_ids.station,
        station_upgrade.clone(),
    );
    bump_time_to_avoid_ratelimit(&env);
    let second_request = submit_request(&env, requester, canister_ids.station, station_upgrade);

    // an active admin can submit an approval decision
    submit_request_approval(
        &env,
        approver,
        canister_ids.station,
        first_request,
        RequestApprovalStatusDTO::Rejected,
    );

    let edit_user = RequestOperationInput::EditUser(EditUserOperationInput {
        id: approver_dto.id.clone(),
        name: None,
        identities: None,
        groups: None,
        status: Some(UserStatusDTO::Inactive),
        cancel_pending_requests: None,
    });
    execute_request(&env, WALLET_ADMIN_USER, canister_ids.station, edit_user).unwrap();

    // the same admin, now inactive, cannot submit an approval decision
    let submit_request_approval_input = SubmitRequestApprovalInput {
        request_id: second_request.id.clone(),
        decision: RequestApprovalStatusDTO::Rejected,
        reason: None,
    };
    let res: (ApiResult<SubmitRequestApprovalResponse>,) = update_candid_as(
        &env,
        canister_ids.station,
        approver,
        "submit_request_approval",
        (submit_request_approval_input,),
    )
    .unwrap();
    assert_eq!(res.0.unwrap_err().code, "APPROVAL_NOT_ALLOWED");

    let second_request = get_request(&env, requester, canister_ids.station, second_request);
    assert!(second_request
        .approvals
        .iter()
        .all(|approval| approval.approver_id != approver_dto.id));
    match second_request.status {
        RequestStatusDTO::Created => (),
        _ => panic!("Unexpected request status: {:?}", second_request.status),
    };

    // the inactive admin is not reported as able to approve
    let get_request_input = GetRequestInput {
        request_id: second_request.id.clone(),
        with_full_info: Some(false),
    };
    let res: (ApiResult<GetRequestResponse>,) = update_candid_as(
        &env,
        canister_ids.station,
        approver,
        "get_request",
        (get_request_input,),
    )
    .unwrap();
    assert!(!res.0.unwrap().privileges.can_approve);
}

#[test]
fn approvals_of_inactive_users_are_not_counted() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env();

    let first_approver = add_user(&env, user_test_id(0), vec![], canister_ids.station);
    let second_approver = add_user(&env, user_test_id(1), vec![], canister_ids.station);
    let third_approver = add_user(&env, user_test_id(2), vec![], canister_ids.station);

    // address book entries need two approvals from the three approvers
    let add_address_book_entry_policy =
        list_request_policies(&env, canister_ids.station, WALLET_ADMIN_USER)
            .unwrap()
            .0
            .unwrap()
            .policies
            .into_iter()
            .find(|policy| matches!(policy.specifier, RequestSpecifierDTO::AddAddressBookEntry))
            .unwrap();
    edit_request_policy(
        &env,
        canister_ids.station,
        WALLET_ADMIN_USER,
        EditRequestPolicyOperationInput {
            policy_id: add_address_book_entry_policy.id,
            specifier: Some(RequestSpecifierDTO::AddAddressBookEntry),
            rule: Some(RequestPolicyRuleDTO::Quorum(QuorumDTO {
                approvers: UserSpecifierDTO::Id(vec![
                    first_approver.id.clone(),
                    second_approver.id.clone(),
                    third_approver.id.clone(),
                ]),
                min_approved: 2,
            })),
        },
    )
    .unwrap();

    let request = submit_request(
        &env,
        WALLET_ADMIN_USER,
        canister_ids.station,
        RequestOperationInput::AddAddressBookEntry(AddAddressBookEntryOperationInput {
            address: "f2ca1bb6c7e907d06dafe4687e579fce76b37e4e93b7605022da52e6ccc26fd2".to_string(),
            address_owner: "test".to_string(),
            address_format: "icp_account_identifier".to_string(),
            blockchain: "icp".to_string(),
            metadata: vec![],
            labels: vec![],
        }),
    );

    submit_request_approval(
        &env,
        first_approver.identities[0],
        canister_ids.station,
        request.clone(),
        RequestApprovalStatusDTO::Approved,
    );

    let edit_user = RequestOperationInput::EditUser(EditUserOperationInput {
        id: first_approver.id.clone(),
        name: None,
        identities: None,
        groups: None,
        status: Some(UserStatusDTO::Inactive),
        cancel_pending_requests: None,
    });
    execute_request(&env, WALLET_ADMIN_USER, canister_ids.station, edit_user).unwrap();

    // the approval of the now inactive user is not counted towards the quorum
    submit_request_approval(
        &env,
        second_approver.identities[0],
        canister_ids.station,
        request.clone(),
        RequestApprovalStatusDTO::Approved,
    );
    let pending_request = get_request(
        &env,
        WALLET_ADMIN_USER,
        canister_ids.station,
        request.clone(),
    );
    match pending_request.status {
        RequestStatusDTO::Created => (),
        _ => panic!("Unexpected request status: {:?}", pending_request.status),
    };

    submit_request_approval(
        &env,
        third_approver.identities[0],
        canister_ids.station,
        request.clone(),
        RequestApprovalStatusDTO::Approved,
    );
    let approved_request = get_request(&env, WALLET_ADMIN_USER, canister_ids.station, request);
    match approved_request.status {
        RequestStatusDTO::Approved
        | RequestStatusDTO::Scheduled { .. }
        | RequestStatusDTO::Processing { .. }
        | RequestStatusDTO::Completed { .. } => (),
        _ => panic!("Unexpected request status: {:?}", approved_request.status),
    };
}

#[test]
fn rejections_of_inactive_users_are_not_counted() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env();

    let approvers = (0..4)
        .map(|i| add_user(&env, user_test_id(i), vec![], canister_ids.station))
        .collect::<Vec<_>>();

    // address book entries need approvals from 67% of the four approvers
    let add_address_book_entry_policy =
        list_request_policies(&env, canister_ids.station, WALLET_ADMIN_USER)
            .unwrap()
            .0
            .unwrap()
            .policies
            .into_iter()
            .find(|policy| matches!(policy.specifier, RequestSpecifierDTO::AddAddressBookEntry))
            .unwrap();
    edit_request_policy(
        &env,
        canister_ids.station,
        WALLET_ADMIN_USER,
        EditRequestPolicyOperationInput {
            policy_id: add_address_book_entry_policy.id,
            specifier: Some(RequestSpecifierDTO::AddAddressBookEntry),
            rule: Some(RequestPolicyRuleDTO::QuorumPercentage(
                QuorumPercentageDTO {
                    approvers: UserSpecifierDTO::Id(
                        approvers.iter().map(|user| user.id.clone()).collect(),
                    ),
                    min_approved: 67,
                },
            )),
        },
    )
    .unwrap();

    let request = submit_request(
        &env,
        WALLET_ADMIN_USER,
        canister_ids.station,
        RequestOperationInput::AddAddressBookEntry(AddAddressBookEntryOperationInput {
            address: "f2ca1bb6c7e907d06dafe4687e579fce76b37e4e93b7605022da52e6ccc26fd2".to_string(),
            address_owner: "test".to_string(),
            address_format: "icp_account_identifier".to_string(),
            blockchain: "icp".to_string(),
            metadata: vec![],
            labels: vec![],
        }),
    );

    submit_request_approval(
        &env,
        approvers[0].identities[0],
        canister_ids.station,
        request.clone(),
        RequestApprovalStatusDTO::Rejected,
    );

    let edit_user = RequestOperationInput::EditUser(EditUserOperationInput {
        id: approvers[0].id.clone(),
        name: None,
        identities: None,
        groups: None,
        status: Some(UserStatusDTO::Inactive),
        cancel_pending_requests: None,
    });
    execute_request(&env, WALLET_ADMIN_USER, canister_ids.station, edit_user).unwrap();

    // the rejection of the now inactive user is not counted, so all three active approvers are still needed
    for approver in &approvers[1..3] {
        submit_request_approval(
            &env,
            approver.identities[0],
            canister_ids.station,
            request.clone(),
            RequestApprovalStatusDTO::Approved,
        );
        let pending_request = get_request(
            &env,
            WALLET_ADMIN_USER,
            canister_ids.station,
            request.clone(),
        );
        match pending_request.status {
            RequestStatusDTO::Created => (),
            _ => panic!("Unexpected request status: {:?}", pending_request.status),
        };
    }

    submit_request_approval(
        &env,
        approvers[3].identities[0],
        canister_ids.station,
        request.clone(),
        RequestApprovalStatusDTO::Approved,
    );
    let approved_request = get_request(&env, WALLET_ADMIN_USER, canister_ids.station, request);
    match approved_request.status {
        RequestStatusDTO::Approved
        | RequestStatusDTO::Scheduled { .. }
        | RequestStatusDTO::Processing { .. }
        | RequestStatusDTO::Completed { .. } => (),
        _ => panic!("Unexpected request status: {:?}", approved_request.status),
    };
}
