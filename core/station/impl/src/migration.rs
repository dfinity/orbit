use crate::core::ic_cdk::api::trap;
use crate::core::{read_system_info, write_system_info};
use crate::repositories::request_policy::{RequestPolicyRepository, REQUEST_POLICY_REPOSITORY};
use crate::STABLE_MEMORY_VERSION;
use orbit_essentials::repository::{IndexedRepository, StableDb};

/// Handles stable memory schema migrations for the station canister.
///
/// Stable memory migration conditions:
///
/// - The migration is only applied once per each version.
/// - Stable memory versions can't be skipped, the upgrade must be sequential.
/// - The migration is applied is the previous version is `STABLE_MEMORY_VERSION - 1`.
pub struct MigrationHandler;

impl MigrationHandler {
    /// Run migrations for the station canister to ensure the stable memory schema is up-to-date.
    ///
    /// WARNING: This needs to be run before any other access to stable memory happens.
    pub fn run() {
        let mut system_info = read_system_info();
        let stored_version = system_info.get_stable_memory_version();

        if stored_version == STABLE_MEMORY_VERSION {
            // Run the post-run checks that need to be run on every upgrade.
            post_run();
            return;
        }

        if stored_version > STABLE_MEMORY_VERSION {
            trap(&format!(
                "Cannot downgrade the station from memory layout version {stored_version} to {STABLE_MEMORY_VERSION}"
            ));
        }

        if stored_version != STABLE_MEMORY_VERSION - 1 {
            trap(&format!(
                "Cannot skip upgrades between station memory layout version {stored_version} to {STABLE_MEMORY_VERSION}"
            ));
        }

        apply_migration();

        // Update the stable memory version to the latest version.
        system_info.set_stable_memory_version(STABLE_MEMORY_VERSION);
        write_system_info(system_info);

        // Run the post-run checks that need to be run on every upgrade.
        post_run();
    }
}

/// If there is a check that needs to be run on every upgrade, regardless if the memory version has changed,
/// it should be added here.
fn post_run() {
    rebuild_request_policy_resource_index();
}

/// Rebuilds the request policy resource index from the policies themselves.
///
/// The index is derived from `RequestSpecifier::to_resources()` and is written once, when a policy
/// is inserted. Entries written before that mapping is corrected keep pointing at the old keys, so
/// correcting the mapping alone would leave existing policies matching the wrong operations. This
/// is idempotent and reads the policies one at a time, so the full set is never held in memory.
fn rebuild_request_policy_resource_index() {
    REQUEST_POLICY_REPOSITORY.clear_indexes();

    RequestPolicyRepository::with_db(|db| {
        for (_, policy) in db.iter() {
            REQUEST_POLICY_REPOSITORY.add_entry_indexes(&policy);
        }
    });
}

/// The migration to apply to the station canister stable memory.
///
/// Please include the migration steps in the `apply_migration` function.
fn apply_migration() {}
