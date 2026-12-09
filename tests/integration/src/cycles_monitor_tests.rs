use crate::interfaces::{get_icp_account_balance, send_icp_to_account, ICP};
use crate::setup::{
    get_canister_wasm, setup_new_env, setup_new_env_with_config, SetupConfig, WALLET_ADMIN_USER,
};
use crate::utils::{
    advance_time_to_burn_cycles, create_icp_account, create_icp_account_with_name, execute_request,
    get_core_canister_health_status, get_icp_account_identifier, get_system_info, get_user,
    upgrade_station, user_test_id, NNS_ROOT_CANISTER_ID,
};
use crate::TestEnv;
use control_panel_api::{
    AssociateWithCallerInput, DeployStationAdminUserInput, DeployStationInput,
    DeployStationResponse, RegisterUserInput, RegisterUserResponse,
};
use ic_ledger_types::AccountIdentifier;
use orbit_essentials::api::ApiResult;

use candid::Principal;
use pocket_ic::update_candid_as;
use pocket_ic::PocketIc;
use sha2::{Digest, Sha256};
use station_api::{
    AccountDTO, AllowDTO, AuthScopeDTO, ConfigureExternalCanisterOperationInput,
    ConfigureExternalCanisterOperationKindDTO, CreateExternalCanisterOperationInput,
    CreateExternalCanisterOperationKindCreateNewDTO, CreateExternalCanisterOperationKindDTO,
    CycleObtainStrategyDTO, CycleObtainStrategyInput, ExternalCanisterPermissionsCreateInput,
    ExternalCanisterRequestPoliciesCreateInput, HealthStatus, ManageSystemInfoOperationInput,
    MonitorExternalCanisterOperationInput, MonitorExternalCanisterOperationKindDTO,
    MonitorExternalCanisterStartInput, MonitorExternalCanisterStrategyDTO, RequestOperationDTO,
    RequestOperationInput, SystemInfoResponse,
};
use std::time::Duration;

#[test]
fn successful_monitors_upgrader_and_tops_up() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env();

    // get station wasm
    let station_wasm = get_canister_wasm("station").to_vec();
    let mut hasher = Sha256::new();
    hasher.update(&station_wasm);

    // check if canister is healthy
    let health_status =
        get_core_canister_health_status(&env, WALLET_ADMIN_USER, canister_ids.station);
    assert_eq!(health_status, HealthStatus::Healthy);

    let upgrader_id = get_system_info(&env, WALLET_ADMIN_USER, canister_ids.station).upgrader_id;

    let top_up_should_happen_when_cycles_below = 125_000_000_000;
    advance_time_to_burn_cycles(
        &env,
        NNS_ROOT_CANISTER_ID,
        upgrader_id,
        top_up_should_happen_when_cycles_below + 5_000_000_000,
    );

    let upgrader_cycles_balance = env.cycle_balance(upgrader_id);
    if upgrader_cycles_balance <= top_up_should_happen_when_cycles_below {
        panic!("Upgrader cycles balance is too low to run the test");
    }

    // wait for the fund manager to complete and release the lock
    for _ in 0..2 {
        env.tick();
    }

    advance_time_to_burn_cycles(
        &env,
        NNS_ROOT_CANISTER_ID,
        upgrader_id,
        top_up_should_happen_when_cycles_below - 5_000_000_000,
    );

    // wait for the fund manager to complete and top up the cycles
    for _ in 0..2 {
        env.tick();
    }

    assert!(env.cycle_balance(upgrader_id) > 250_000_000_000);
}

#[test]
fn successful_monitors_stations_and_tops_up() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env();

    let user_id = user_test_id(0);

    // register user
    let register_args = RegisterUserInput { station: None };
    let res: (ApiResult<RegisterUserResponse>,) = update_candid_as(
        &env,
        canister_ids.control_panel,
        user_id,
        "register_user",
        (register_args,),
    )
    .unwrap();
    let user_dto = res.0.unwrap().user;
    assert_eq!(user_dto.identity, user_id);

    // deploy user station
    let deploy_station_args = DeployStationInput {
        name: "test_station".to_string(),
        admins: vec![DeployStationAdminUserInput {
            identity: user_id,
            username: "admin".to_string(),
        }],
        associate_with_caller: Some(AssociateWithCallerInput { labels: Vec::new() }),
        subnet_selection: None,
    };
    let res: (ApiResult<DeployStationResponse>,) = update_candid_as(
        &env,
        canister_ids.control_panel,
        user_id,
        "deploy_station",
        (deploy_station_args,),
    )
    .unwrap();
    let newly_created_user_station = res.0.unwrap().canister_id;

    // rounds required for station initialization
    let rounds_required_for_station_initialization = 7;
    for _ in 0..rounds_required_for_station_initialization {
        env.tick();
    }

    // the newly created station should be healthy at this point
    let res: (HealthStatus,) = update_candid_as(
        &env,
        newly_created_user_station,
        user_id,
        "health_status",
        (),
    )
    .unwrap();
    let health_status = res.0;
    assert_eq!(health_status, HealthStatus::Healthy);

    // WALLET_ADMIN_USER is not admin of the newly created station and thus the following call should trap
    let user_error = update_candid_as::<_, (ApiResult<SystemInfoResponse>,)>(
        &env,
        newly_created_user_station,
        WALLET_ADMIN_USER,
        "system_info",
        (),
    )
    .unwrap_err();
    assert!(user_error.reject_message.contains(
        "Canister called `ic0.trap` with message: 'Unauthorized access to resources: System(SystemInfo)'."
    ));

    let upgrader_id = get_system_info(&env, user_id, newly_created_user_station).upgrader_id;

    // add cycles to the upgrader so that the station won't top it up
    env.add_cycles(upgrader_id, 100_000_000_000_000);

    advance_time_to_burn_cycles(
        &env,
        NNS_ROOT_CANISTER_ID,
        newly_created_user_station,
        130_000_000_000,
    );

    let cycles_balance = env.cycle_balance(newly_created_user_station);
    if cycles_balance <= 125_000_000_000 {
        panic!("Cycles balance is too low to run the test, cycles_balance: {cycles_balance}");
    }

    advance_time_to_burn_cycles(
        &env,
        NNS_ROOT_CANISTER_ID,
        newly_created_user_station,
        120_000_000_000,
    );

    // wait for the fund manager to complete and top up the cycles
    env.advance_time(Duration::from_secs(24 * 60 * 60));
    for _ in 0..3 {
        env.tick();
    }

    assert!(env.cycle_balance(newly_created_user_station) > 350_000_000_000)
}

#[test]
fn can_mint_cycles_to_top_up_self() {
    let TestEnv {
        env,
        canister_ids,
        controller,
        ..
    } = setup_new_env_with_config(SetupConfig {
        start_cycles: Some(10_000_000_000_000),
        ..Default::default()
    });

    let system_info = get_system_info(&env, WALLET_ADMIN_USER, canister_ids.station);
    let upgrader_id = system_info.upgrader_id;

    // top the upgrader up so that it wont run out of cycles
    env.add_cycles(upgrader_id, 100_000_000_000_000);

    env.stop_canister(upgrader_id, Some(NNS_ROOT_CANISTER_ID))
        .expect("stop canister failed");

    // set starting cycle balance to 200b
    advance_time_to_burn_cycles(
        &env,
        NNS_ROOT_CANISTER_ID,
        canister_ids.station,
        450_000_000_000,
    );

    let user_id = WALLET_ADMIN_USER;

    let user = get_user(&env, user_id, canister_ids.station);

    let account = create_icp_account(&env, canister_ids.station, user.id);
    let account_id = AccountIdentifier::from_hex(
        &get_icp_account_identifier(&account.addresses).expect("no icp address found"),
    )
    .unwrap();

    send_icp_to_account(&env, controller, account_id, 100 * ICP, 0, None, None).unwrap();
    let pre_account_balance = get_icp_account_balance(&env, account_id);
    let pre_cycle_balance = env.cycle_balance(canister_ids.station);
    assert_eq!(pre_account_balance, 100 * ICP);

    env.tick();
    env.advance_time(Duration::from_secs(24 * 60 * 60));
    env.tick();
    env.tick();
    env.tick();
    env.tick();
    env.tick();
    env.tick();
    env.tick();

    let post_account_balance = get_icp_account_balance(&env, account_id);
    let post_cycle_balance = env.cycle_balance(canister_ids.station);

    assert!(post_account_balance < pre_account_balance);
    assert!(post_cycle_balance > pre_cycle_balance);

    // assert that while we lose some cycles during the process, it'll be roughly what we expect,
    // which is currently set to `fallback_fund_cycles=300_000_000_000`
    assert!(
        post_cycle_balance - pre_cycle_balance > 299_000_000_000
            && post_cycle_balance - pre_cycle_balance < 300_000_000_000
    );
}

fn create_external_canister(env: &PocketIc, station_id: Principal, name: &str) -> Principal {
    let restricted = AllowDTO {
        auth_scope: AuthScopeDTO::Restricted,
        user_groups: vec![],
        users: vec![],
    };
    let request = execute_request(
        env,
        WALLET_ADMIN_USER,
        station_id,
        RequestOperationInput::CreateExternalCanister(CreateExternalCanisterOperationInput {
            kind: CreateExternalCanisterOperationKindDTO::CreateNew(
                CreateExternalCanisterOperationKindCreateNewDTO {
                    initial_cycles: Some(500_000_000_000),
                    subnet_selection: None,
                },
            ),
            name: name.to_string(),
            description: None,
            labels: None,
            metadata: None,
            permissions: ExternalCanisterPermissionsCreateInput {
                calls: vec![],
                read: restricted.clone(),
                change: restricted,
            },
            request_policies: ExternalCanisterRequestPoliciesCreateInput {
                change: vec![],
                calls: vec![],
            },
        }),
    )
    .unwrap();

    match request.operation {
        RequestOperationDTO::CreateExternalCanister(operation) => operation.canister_id.unwrap(),
        operation => panic!("Unexpected request operation type: {operation:?}"),
    }
}

fn monitor_external_canister(
    env: &PocketIc,
    station_id: Principal,
    canister_id: Principal,
    fund_cycles: u128,
    cycle_obtain_strategy: Option<CycleObtainStrategyInput>,
) -> bool {
    execute_request(
        env,
        WALLET_ADMIN_USER,
        station_id,
        RequestOperationInput::MonitorExternalCanister(MonitorExternalCanisterOperationInput {
            canister_id,
            kind: MonitorExternalCanisterOperationKindDTO::Start(
                MonitorExternalCanisterStartInput {
                    funding_strategy: MonitorExternalCanisterStrategyDTO::Always(fund_cycles),
                    cycle_obtain_strategy,
                },
            ),
        }),
    )
    .is_ok()
}

fn run_fund_manager(env: &PocketIc) {
    env.advance_time(Duration::from_secs(24 * 60 * 60));
    for _ in 0..20 {
        env.tick();
    }
}

#[test]
fn external_canisters_are_funded_only_from_station_balance() {
    let TestEnv {
        env,
        canister_ids,
        controller,
        ..
    } = setup_new_env_with_config(SetupConfig {
        start_cycles: Some(10_000_000_000_000),
        ..Default::default()
    });
    let station_id = canister_ids.station;

    // keep the station and upgrader well funded so that neither needs to obtain cycles
    let upgrader_id = get_system_info(&env, WALLET_ADMIN_USER, station_id).upgrader_id;
    env.add_cycles(upgrader_id, 100_000_000_000_000);
    env.add_cycles(station_id, 100_000_000_000_000);

    // the station can afford to fund this canister from its own balance
    let funded = create_external_canister(&env, station_id, "funded");
    assert!(monitor_external_canister(
        &env,
        station_id,
        funded,
        1_000_000_000_000,
        None
    ));

    // the station cannot afford to fund this canister from its own balance, but minting from
    // the ICP account could
    let unfunded = create_external_canister(&env, station_id, "unfunded");
    assert!(monitor_external_canister(
        &env,
        station_id,
        unfunded,
        200_000_000_000_000,
        Some(CycleObtainStrategyInput::Disabled)
    ));

    // creating the first ICP account enables minting cycles for the station after the
    // external canisters are monitored
    let user = get_user(&env, WALLET_ADMIN_USER, station_id);
    let account = create_icp_account(&env, station_id, user.id);
    let account_identifier = AccountIdentifier::from_hex(
        &get_icp_account_identifier(&account.addresses).expect("no icp address found"),
    )
    .unwrap();
    send_icp_to_account(
        &env,
        controller,
        account_identifier,
        100 * ICP,
        0,
        None,
        None,
    )
    .unwrap();

    // external canisters cannot be configured to obtain cycles
    let rejected = create_external_canister(&env, station_id, "rejected");
    for cycle_obtain_strategy in [
        CycleObtainStrategyInput::MintFromNativeToken {
            account_id: account.id.clone(),
        },
        CycleObtainStrategyInput::WithdrawFromCyclesLedger {
            account_id: account.id.clone(),
        },
    ] {
        assert!(!monitor_external_canister(
            &env,
            station_id,
            rejected,
            1_000_000_000_000,
            Some(cycle_obtain_strategy)
        ));
    }

    let assert_funding_round = |env: &PocketIc| {
        let pre_funded_balance = env.cycle_balance(funded);
        let pre_unfunded_balance = env.cycle_balance(unfunded);

        run_fund_manager(env);

        let funded_top_up = env.cycle_balance(funded) - pre_funded_balance;
        assert!(
            funded_top_up > 990_000_000_000 && funded_top_up <= 1_000_000_000_000,
            "unexpected top up of {funded_top_up} cycles"
        );
        assert!(env.cycle_balance(unfunded) <= pre_unfunded_balance);
        assert_eq!(get_icp_account_balance(env, account_identifier), 100 * ICP);
    };

    assert_funding_round(&env);

    // monitoring is restored after an upgrade with the same behavior
    upgrade_station(&env, WALLET_ADMIN_USER, station_id, None);
    assert_funding_round(&env);
}

#[test]
fn cycle_obtain_strategy_change_applies_without_upgrade() {
    let TestEnv {
        env,
        canister_ids,
        controller,
        ..
    } = setup_new_env_with_config(SetupConfig {
        start_cycles: Some(10_000_000_000_000),
        ..Default::default()
    });
    let station_id = canister_ids.station;

    // keep the upgrader out of the funding rounds
    let upgrader_id = get_system_info(&env, WALLET_ADMIN_USER, station_id).upgrader_id;
    env.add_cycles(upgrader_id, 100_000_000_000_000);
    env.stop_canister(upgrader_id, Some(NNS_ROOT_CANISTER_ID))
        .expect("stop canister failed");

    let user = get_user(&env, WALLET_ADMIN_USER, station_id);
    let funded_icp_account = |name: &str| -> (AccountDTO, AccountIdentifier) {
        let account = create_icp_account_with_name(&env, station_id, user.id.clone(), name);
        let account_identifier = AccountIdentifier::from_hex(
            &get_icp_account_identifier(&account.addresses).expect("no icp address found"),
        )
        .unwrap();
        send_icp_to_account(
            &env,
            controller,
            account_identifier,
            100 * ICP,
            0,
            None,
            None,
        )
        .unwrap();

        (account, account_identifier)
    };

    // the first ICP account becomes the station's cycle obtain strategy
    let (_, first_account_identifier) = funded_icp_account("first");
    let (second_account, second_account_identifier) = funded_icp_account("second");

    let set_cycle_obtain_strategy = |strategy: CycleObtainStrategyInput| {
        execute_request(
            &env,
            WALLET_ADMIN_USER,
            station_id,
            RequestOperationInput::ManageSystemInfo(ManageSystemInfoOperationInput {
                name: None,
                cycle_obtain_strategy: Some(strategy),
                max_station_backup_snapshots: None,
                max_upgrader_backup_snapshots: None,
            }),
        )
        .unwrap();
    };

    let run_station_top_up_round = || {
        while env.cycle_balance(station_id) > 450_000_000_000 {
            advance_time_to_burn_cycles(&env, NNS_ROOT_CANISTER_ID, station_id, 450_000_000_000);
        }
        run_fund_manager(&env);
    };

    set_cycle_obtain_strategy(CycleObtainStrategyInput::MintFromNativeToken {
        account_id: second_account.id.clone(),
    });

    run_station_top_up_round();

    assert_eq!(
        get_icp_account_balance(&env, first_account_identifier),
        100 * ICP
    );
    assert!(get_icp_account_balance(&env, second_account_identifier) < 100 * ICP);
    assert!(env.cycle_balance(station_id) > 450_000_000_000);

    set_cycle_obtain_strategy(CycleObtainStrategyInput::Disabled);
    assert!(matches!(
        get_system_info(&env, WALLET_ADMIN_USER, station_id).cycle_obtain_strategy,
        CycleObtainStrategyDTO::Disabled
    ));

    let second_account_balance = get_icp_account_balance(&env, second_account_identifier);
    run_station_top_up_round();

    assert_eq!(
        get_icp_account_balance(&env, first_account_identifier),
        100 * ICP
    );
    assert_eq!(
        get_icp_account_balance(&env, second_account_identifier),
        second_account_balance
    );
    assert!(env.cycle_balance(station_id) <= 450_000_000_000);
}

#[test]
fn soft_deleted_external_canister_is_no_longer_monitored() {
    let TestEnv {
        env, canister_ids, ..
    } = setup_new_env_with_config(SetupConfig {
        start_cycles: Some(10_000_000_000_000),
        ..Default::default()
    });
    let station_id = canister_ids.station;

    let upgrader_id = get_system_info(&env, WALLET_ADMIN_USER, station_id).upgrader_id;
    env.add_cycles(upgrader_id, 100_000_000_000_000);
    env.add_cycles(station_id, 100_000_000_000_000);

    let canister_id = create_external_canister(&env, station_id, "unlinked");
    assert!(monitor_external_canister(
        &env,
        station_id,
        canister_id,
        1_000_000_000_000,
        None
    ));

    let pre_balance = env.cycle_balance(canister_id);
    run_fund_manager(&env);
    assert!(env.cycle_balance(canister_id) > pre_balance);

    execute_request(
        &env,
        WALLET_ADMIN_USER,
        station_id,
        RequestOperationInput::ConfigureExternalCanister(ConfigureExternalCanisterOperationInput {
            canister_id,
            kind: ConfigureExternalCanisterOperationKindDTO::SoftDelete,
        }),
    )
    .unwrap();

    let pre_balance = env.cycle_balance(canister_id);
    run_fund_manager(&env);
    assert!(env.cycle_balance(canister_id) <= pre_balance);
}
