use crate::core::ic_cdk::api::{print, time};
use crate::core::{canister_config, write_canister_config, CallContext};
use crate::errors::CanisterError;
use crate::repositories::{UserRepository, USER_REPOSITORY};
use crate::SYSTEM_VERSION;
use canfund::errors::Error as CanfundError;
use canfund::manager::options::{CyclesThreshold, FundManagerOptions, FundStrategy};
use canfund::manager::RegisterOpts;
use canfund::operations::fetch::{FetchCyclesBalance, FetchCyclesBalanceFromPrometheusMetrics};
use canfund::FundManager;
use control_panel_api::UploadCanisterModulesInput;
use futures::channel::oneshot;
use futures::future::{select, Either};
use ic_cdk::api::call::RejectionCode;
use ic_cdk::api::management_canister::main::CanisterId;
use lazy_static::lazy_static;
use orbit_essentials::api::ServiceResult;
use orbit_essentials::repository::Repository;
use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

lazy_static! {
    pub static ref CANISTER_SERVICE: Arc<CanisterService> =
        Arc::new(CanisterService::new(Arc::clone(&USER_REPOSITORY)));
}

thread_local! {
    /// Monitor the cycles of canisters and top up if necessary.
    pub static FUND_MANAGER: RefCell<FundManager> = RefCell::new(FundManager::new());
}

/// Upper bound on a station's reported cycles balance, far above what any station holds.
///
/// canfund derives a consumption rate from consecutive readings as
/// `(previous - current) * 1_000_000_000 / elapsed_ns` and keeps a `u64` sum of those rates. With
/// readings at or below this bound, the product fits in `u128`, and for rounds at least a second
/// apart each rate is at most this bound, so a history of up to 100 rates fits in `u64`.
const MAX_REPORTED_STATION_CYCLES: u128 = 100_000_000_000_000_000;

/// Rejects reported cycles balances above `MAX_REPORTED_STATION_CYCLES`.
///
/// A rejected reading is returned as a fetch failure, which canfund records for that canister
/// and the rest of the round continues.
struct BoundedCyclesFetcher<T: FetchCyclesBalance> {
    inner: T,
}

impl<T: FetchCyclesBalance> BoundedCyclesFetcher<T> {
    fn new(inner: T) -> Self {
        Self { inner }
    }
}

#[async_trait::async_trait]
impl<T: FetchCyclesBalance> FetchCyclesBalance for BoundedCyclesFetcher<T> {
    async fn fetch_cycles_balance(&self, canister_id: CanisterId) -> Result<u128, CanfundError> {
        let cycles = self.inner.fetch_cycles_balance(canister_id).await?;

        if cycles > MAX_REPORTED_STATION_CYCLES {
            return Err(CanfundError::MetricsHttpRequestFailed {
                code: RejectionCode::CanisterError,
                reason: format!(
                    "canister {canister_id} reported a cycles balance of {cycles}, above the accepted maximum"
                ),
            });
        }

        Ok(cycles)
    }
}

/// How long the monitoring round waits for one canister's balance.
const BALANCE_FETCH_TIMEOUT: Duration = Duration::from_secs(5 * 60);

thread_local! {
    /// Canisters whose balance request has not returned yet.
    static FETCHES_IN_FLIGHT: RefCell<HashSet<CanisterId>> = RefCell::new(HashSet::new());
}

/// Bounds how long the monitoring round waits for each balance.
///
/// The request runs in its own task, and the round waits for its result for at most
/// `BALANCE_FETCH_TIMEOUT`. A canister whose previous request has not returned gets no new one
/// and is reported as a fetch failure for this round.
struct TimeBoundedCyclesFetcher {
    inner: Arc<dyn FetchCyclesBalance>,
}

impl TimeBoundedCyclesFetcher {
    fn new(inner: Arc<dyn FetchCyclesBalance>) -> Self {
        Self { inner }
    }
}

fn fetch_failed(canister_id: CanisterId, reason: &str) -> CanfundError {
    CanfundError::MetricsHttpRequestFailed {
        code: RejectionCode::CanisterError,
        reason: format!("cycles balance of canister {canister_id}: {reason}"),
    }
}

#[async_trait::async_trait]
impl FetchCyclesBalance for TimeBoundedCyclesFetcher {
    async fn fetch_cycles_balance(&self, canister_id: CanisterId) -> Result<u128, CanfundError> {
        let newly_in_flight =
            FETCHES_IN_FLIGHT.with(|in_flight| in_flight.borrow_mut().insert(canister_id));
        if !newly_in_flight {
            return Err(fetch_failed(
                canister_id,
                "the previous request has not returned",
            ));
        }

        let (result_sender, result_receiver) = oneshot::channel();
        let inner = Arc::clone(&self.inner);
        crate::core::ic_cdk::spawn(async move {
            let result = inner.fetch_cycles_balance(canister_id).await;
            FETCHES_IN_FLIGHT.with(|in_flight| {
                in_flight.borrow_mut().remove(&canister_id);
            });
            let _ = result_sender.send(result);
        });

        let (timeout_sender, timeout_receiver) = oneshot::channel::<()>();
        let timer_id = ic_cdk_timers::set_timer(BALANCE_FETCH_TIMEOUT, move || {
            let _ = timeout_sender.send(());
        });

        match select(result_receiver, timeout_receiver).await {
            Either::Left((result, _)) => {
                ic_cdk_timers::clear_timer(timer_id);
                result.unwrap_or_else(|_| Err(fetch_failed(canister_id, "the request was dropped")))
            }
            Either::Right(_) => Err(fetch_failed(canister_id, "no reply within the timeout")),
        }
    }
}

#[derive(Default, Debug)]
pub struct CanisterService {
    user_repository: Arc<UserRepository>,
}

impl CanisterService {
    pub fn new(user_repository: Arc<UserRepository>) -> Self {
        Self { user_repository }
    }

    /// Checks if the caller is a controller.
    fn assert_controller(&self, ctx: &CallContext, method: String) -> ServiceResult<()> {
        if !ctx.is_controller() {
            Err(CanisterError::Forbidden { method })?
        }

        Ok(())
    }

    pub async fn upload_canister_modules(
        &self,
        input: UploadCanisterModulesInput,
    ) -> ServiceResult<()> {
        self.assert_controller(&CallContext::get(), "upload_canister_modules".to_string())?;

        let mut config = canister_config().unwrap_or_default();

        if let Some(upgrader_wasm_module) = input.upgrader_wasm_module {
            config.upgrader_wasm_module = upgrader_wasm_module;
        }
        if let Some(station_wasm_module) = input.station_wasm_module {
            config.station_wasm_module = station_wasm_module;
        }
        if let Some(station_wasm_module_extra_chunks) = input.station_wasm_module_extra_chunks {
            config.station_wasm_module_extra_chunks = station_wasm_module_extra_chunks;
        }

        write_canister_config(config);

        Ok(())
    }

    pub async fn init_canister(&self) -> ServiceResult<()> {
        self.start_canister_cycles_monitoring();

        if let Some(mut config) = canister_config() {
            config.last_upgrade_timestamp = time();
            self.handle_version_upgrades(config.version.as_deref());

            config.version = Some(SYSTEM_VERSION.to_string());
            write_canister_config(config);
        }

        Ok(())
    }

    pub fn create_station_cycles_fetcher(&self) -> Arc<dyn FetchCyclesBalance> {
        Arc::new(TimeBoundedCyclesFetcher::new(Arc::new(
            BoundedCyclesFetcher::new(FetchCyclesBalanceFromPrometheusMetrics::new(
                "/metrics".to_string(),
                "station_canister_cycles_balance".to_string(),
            )),
        )))
    }

    // Monitor the cycles of active canisters that have been deployed by the control panel
    // and top up if necessary.
    fn start_canister_cycles_monitoring(&self) {
        let users = self.user_repository.list();
        let deployed_stations = users
            .iter()
            .flat_map(|user| {
                user.get_deployed_stations()
                    .into_iter()
                    .filter(|canister_id| {
                        user.stations
                            .iter()
                            .any(|station| station.canister_id == *canister_id)
                    })
            })
            .collect::<HashSet<_>>();

        FUND_MANAGER.with(|fund_manager| {
            let mut fund_manager = fund_manager.borrow_mut();

            fund_manager.with_options(
                FundManagerOptions::new()
                    .with_interval_secs(24 * 60 * 60) // once a day
                    .with_strategy(FundStrategy::BelowThreshold(
                        CyclesThreshold::new()
                            .with_min_cycles(500_000_000_000)
                            .with_fund_cycles(500_000_000_000),
                    )),
            );

            for canister_id in deployed_stations {
                fund_manager.register(
                    canister_id,
                    RegisterOpts::new().with_cycles_fetcher(self.create_station_cycles_fetcher()),
                );
            }

            fund_manager.start();
        });
    }

    pub fn handle_version_upgrades(&self, version: Option<&str>) {
        match version {
            // None is the initial version when the canister was not yet storing the version to stable memory.
            None => USER_REPOSITORY.list().iter_mut().for_each(|user| {
                user.stations.iter_mut().for_each(|station| {
                    station.labels = vec!["orbit-wallet".to_string()];
                });

                USER_REPOSITORY.insert(user.to_key(), user.clone());
            }),
            Some(version) => print(format!("No migration for version: {version}")),
        };
    }
}

#[cfg(test)]
mod bounded_cycles_fetcher_tests {
    use super::*;

    struct StubFetcher(u128);

    #[async_trait::async_trait]
    impl FetchCyclesBalance for StubFetcher {
        async fn fetch_cycles_balance(
            &self,
            _canister_id: CanisterId,
        ) -> Result<u128, CanfundError> {
            Ok(self.0)
        }
    }

    #[tokio::test]
    async fn accepts_a_plausible_balance() {
        let fetcher = BoundedCyclesFetcher::new(StubFetcher(500_000_000_000));

        assert_eq!(
            fetcher
                .fetch_cycles_balance(CanisterId::anonymous())
                .await
                .unwrap(),
            500_000_000_000
        );
    }

    #[tokio::test]
    async fn accepts_a_balance_at_the_bound() {
        let fetcher = BoundedCyclesFetcher::new(StubFetcher(MAX_REPORTED_STATION_CYCLES));

        assert!(fetcher
            .fetch_cycles_balance(CanisterId::anonymous())
            .await
            .is_ok());
    }

    #[tokio::test]
    async fn rejects_a_balance_that_would_overflow_the_consumption_rate() {
        let fetcher = BoundedCyclesFetcher::new(StubFetcher(u128::MAX));

        assert!(fetcher
            .fetch_cycles_balance(CanisterId::anonymous())
            .await
            .is_err());
    }

    #[test]
    fn bound_keeps_the_consumption_rate_arithmetic_in_range() {
        let largest_product = MAX_REPORTED_STATION_CYCLES.checked_mul(1_000_000_000);
        assert!(largest_product.is_some());

        // A rate over at least one second is at most the bound; 100 of them fit in canfund's u64 sum.
        let largest_rate = largest_product.unwrap() / 1_000_000_000;
        assert!(largest_rate * 100 <= u64::MAX as u128);
    }

    #[tokio::test]
    async fn does_not_start_a_second_request_while_one_is_in_flight() {
        let canister_id = CanisterId::from_slice(&[12; 29]);
        FETCHES_IN_FLIGHT.with(|in_flight| {
            in_flight.borrow_mut().insert(canister_id);
        });

        let fetcher = TimeBoundedCyclesFetcher::new(Arc::new(StubFetcher(1_000)));

        assert!(fetcher.fetch_cycles_balance(canister_id).await.is_err());
        assert_eq!(
            FETCHES_IN_FLIGHT.with(|in_flight| in_flight.borrow().len()),
            1
        );
    }
}
