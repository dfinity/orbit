## 0.8.3 (2026-12-16)

This was a version bump only for wallet-dapp to align it with other projects, there were no code changes.

## 0.8.2 (2026-11-10)


### 🩹 Fixes

- **wallet:** ship the security headers config in the build output ([#683](https://github.com/dfinity/orbit/pull/683))


### ❤️  Thank You

- Arshavir Ter-Gabrielyan @aterga

## 0.8.1 (2026-11-09)


### 🩹 Fixes

- **wallet:** prevent stale navigation on page load and de-flake the disaster recovery e2e test ([#671](https://github.com/dfinity/orbit/pull/671))

- **wallet:** filter group tooltip users to active only ([#680](https://github.com/dfinity/orbit/pull/680))

- **wallet:** consistently use verified calls in the request dialog ([#679](https://github.com/dfinity/orbit/pull/679))

- **station,wallet:** remove a deleted user group from its members ([#675](https://github.com/dfinity/orbit/pull/675))


### ❤️  Thank You

- Arshavir Ter-Gabrielyan @aterga
- Björn Tackmann @Dfinity-Bjoern
- sea-snake @sea-snake

## 0.8.0 (2026-09-21)


### 🚀 Features

- **cli:** audit subcommand for station configuration sanity checks ([#638](https://github.com/dfinity/orbit/pull/638))

- **wallet:** show wasm_memory_persistence upgrade options on change canister requests ([#660](https://github.com/dfinity/orbit/pull/660))


### 🩹 Fixes

- **wallet:** stop pinning the playground build to orbitwallet.io ([#664](https://github.com/dfinity/orbit/pull/664))

- **wallet:** lock the ledger canister id once an asset has one ([#667](https://github.com/dfinity/orbit/pull/667))

- **e2e:** wait for the asset page before reading the balance in disaster recovery ([#668](https://github.com/dfinity/orbit/pull/668))


### ❤️  Thank You

- Arshavir Ter-Gabrielyan @aterga
- Mario Ruci @MRmarioruci

## 0.7.0 (2026-06-08)


### 🚀 Features

- **station:** request deduplication ([#589](https://github.com/dfinity/orbit/pull/589))

- **station:** Add tags to the request ([#590](https://github.com/dfinity/orbit/pull/590))

- **station,upgrader,control-panel:** enable overflow-checks in production canister builds ([#571](https://github.com/dfinity/orbit/pull/571))


### ❤️  Thank You

- mraszyk @mraszyk
- tomer-dfinity

## 0.6.1 (2025-07-28)


### 🩹 Fixes

- **ui:** degraded experience when failed to load system info ([#585](https://github.com/dfinity/orbit/pull/585))

- **wallet:** remove invalid check for new controller input ([#593](https://github.com/dfinity/orbit/pull/593))


### ❤️  Thank You

- Jan Hrubes @jedna
- Kepler Vital

## 0.6.0 (2025-06-02)


### 🚀 Features

- **station:** configurable station initialization ([#482](https://github.com/dfinity/orbit/pull/482))

- **upgrader:** new endpoint to list station snapshots ([#545](https://github.com/dfinity/orbit/pull/545))

- **station:** update Request::last_modification_timestamp on adding approval ([#576](https://github.com/dfinity/orbit/pull/576))

- **wallet:** DR UI ([#557](https://github.com/dfinity/orbit/pull/557))


### 🩹 Fixes

- **station:** bump ic-cdk to fix canister_status parsing ([#538](https://github.com/dfinity/orbit/pull/538))


### ❤️  Thank You

- Jan Hrubes @jedna
- Kepler Vital
- mraszyk @mraszyk
- olaszakos

## 0.5.1 (2025-03-12)


### 🩹 Fixes

- **wallet:** add aggregator to CSP ([#530](https://github.com/dfinity/orbit/pull/530))

- **CI:** use rustup 1.27.1 for docker build ([#532](https://github.com/dfinity/orbit/pull/532))


### ❤️  Thank You

- olaszakos

## 0.5.0 (2025-03-03)


### 🚀 Features

- **control-panel:** public beta ([#519](https://github.com/dfinity/orbit/pull/519))

- **marketing:** marketing site home page ([#500](https://github.com/dfinity/orbit/pull/500))

- **docs:** initial docs portal ([#493](https://github.com/dfinity/orbit/pull/493))


### ❤️  Thank You

- Jan Hrubes @jedna
- Kepler Vital
- olaszakos

## 0.4.0 (2025-02-26)


### 🚀 Features

- **wallet:** searchable address book; pick from address book at transfer ([#470](https://github.com/dfinity/orbit/pull/470))

- **wallet:** extend asset creation dialog with ck/sns tokens ([#480](https://github.com/dfinity/orbit/pull/480))

- **wallet:** requesters can cancel their requests ([#481](https://github.com/dfinity/orbit/pull/481))

- **station:** enable station top up from the cycles ledger balance ([#472](https://github.com/dfinity/orbit/pull/472))

- **station:** support named rules ([#483](https://github.com/dfinity/orbit/pull/483))

- **control-panel:** reduce initial station and upgrader cycles to 1T ([#485](https://github.com/dfinity/orbit/pull/485))

- **docs:** docs portal ([#486](https://github.com/dfinity/orbit/pull/486))

- **wallet:** Approval Policy aka Named Rules UI ([#488](https://github.com/dfinity/orbit/pull/488))

- **station:** updated permission management ux ([#491](https://github.com/dfinity/orbit/pull/491))

- **apps:** init marketing project ([#498](https://github.com/dfinity/orbit/pull/498))

- **wallet:** updated branding ([#497](https://github.com/dfinity/orbit/pull/497))


### 🩹 Fixes

- **ci:** install CMC in Orbit local deployment ([#465](https://github.com/dfinity/orbit/pull/465))

- **ci:** build and CI issues ([#467](https://github.com/dfinity/orbit/pull/467))

- **station:** docker build ([#492](https://github.com/dfinity/orbit/pull/492))

- **station:** security issue 42 ([#505](https://github.com/dfinity/orbit/pull/505))

- **wallet:** security issue 36, 37, 38, 39, 40, 41 ([#503](https://github.com/dfinity/orbit/pull/503))

- **station:** security issue 19, 54 ([#509](https://github.com/dfinity/orbit/pull/509))

- **station:** security issue 45 ([#510](https://github.com/dfinity/orbit/pull/510))

- **wallet:** update approval rules permission locales; add permission check for tabs ([#514](https://github.com/dfinity/orbit/pull/514))


### ❤️  Thank You

- Jan Hrubes @jedna
- Kepler Vital
- mraszyk @mraszyk
- olaszakos

## 0.3.0 (2024-12-17)


### 🚀 Features

- **wallet:** add user groups to users page ([#454](https://github.com/dfinity/orbit/pull/454))

- **wallet:** add request URL to export; copy request URL button ([#453](https://github.com/dfinity/orbit/pull/453))

- **station:** display station and upgrader cycle balance on Administration page ([#457](https://github.com/dfinity/orbit/pull/457))


### 🩹 Fixes

- **wallet:** update lockfile ([#459](https://github.com/dfinity/orbit/pull/459))

- **wallet:** fix typo in template ([#462](https://github.com/dfinity/orbit/pull/462))

- **wallet:** fix CSV upload ([#463](https://github.com/dfinity/orbit/pull/463))


### ❤️  Thank You

- Jan Hrubes @jedna
- olaszakos

## 0.2.0 (2024-12-03)


### 🚀 Features

- **wallet:** show upgrader ID on station info card ([#446](https://github.com/dfinity/orbit/pull/446))

- **station:** external canister snapshots ([#429](https://github.com/dfinity/orbit/pull/429))

- **station:** monitor external canisters ([#416](https://github.com/dfinity/orbit/pull/416))

- **wallet:** search for address on address book page ([#450](https://github.com/dfinity/orbit/pull/450))


### 🩹 Fixes

- **wallet:** fix request export order ([#449](https://github.com/dfinity/orbit/pull/449))


### ❤️  Thank You

- Jan Hrubes @jedna
- mraszyk @mraszyk
- olaszakos

## 0.1.1 (2024-11-28)


### 🩹 Fixes

- **wallet:** add new opt candid metadata field ([#447](https://github.com/dfinity/orbit/pull/447))


### ❤️  Thank You

- Kepler Vital

## 0.1.0 (2024-11-27)


### 🚀 Features

- ⚠️  **station:** multi chain support ([#374](https://github.com/dfinity/orbit/pull/374))


### 🩹 Fixes

- **control-panel:** fix initial station deploy ([#441](https://github.com/dfinity/orbit/pull/441))

- **wallet:** fix semver compatibility check ([#442](https://github.com/dfinity/orbit/pull/442))


### ⚠️  Breaking Changes

- ⚠️  **station:** multi chain support ([#374](https://github.com/dfinity/orbit/pull/374))

### ❤️  Thank You

- Kepler Vital
- olaszakos

## 0.0.2-alpha.15 (2024-11-22)


### 🩹 Fixes

- **wallet:** transfer requests page should only show transfers ([#438](https://github.com/dfinity/orbit/pull/438))


### ❤️  Thank You

- Kepler Vital

## 0.0.2-alpha.14 (2024-11-22)


### 🚀 Features

- **station:** add metadata to external canisters ([#418](https://github.com/dfinity/orbit/pull/418))

- **station:** add expiration dt during request creation ([#424](https://github.com/dfinity/orbit/pull/424))

- **station:** requestor can cancel pending requests ([#426](https://github.com/dfinity/orbit/pull/426))

- **enable:** wallet ui accepts wasm chunk store from registry ([#433](https://github.com/dfinity/orbit/pull/433))

- **wallet:** add close btn to error dialog ([#434](https://github.com/dfinity/orbit/pull/434))


### 🩹 Fixes

- **station:** add missing metadata field from UI ([#427](https://github.com/dfinity/orbit/pull/427))


### ❤️  Thank You

- Jan Hrubes @jedna
- Kepler Vital
- olaszakos

## 0.0.2-alpha.13 (2024-10-28)


### 🚀 Features

- **wallet:** enable webassembly loading ([#409](https://github.com/dfinity/orbit/pull/409))


### ❤️  Thank You

- Kepler Vital

## 0.0.2-alpha.12 (2024-10-25)


### 🚀 Features

- **dfx-orbit:** Review list pagination ([#403](https://github.com/dfinity/orbit/pull/403))

- **wallet:** use didc for candid parsing ([#402](https://github.com/dfinity/orbit/pull/402))


### ❤️  Thank You

- Kepler Vital
- Leon Tan

## 0.0.2-alpha.11 (2024-10-22)


### 🚀 Features

- **control-panel:** support deploying large station WASM ([#364](https://github.com/dfinity/orbit/pull/364))

- **control-panel:** support large WASM in registry ([#365](https://github.com/dfinity/orbit/pull/365))

- **dfx-orbit:** dfx-orbit version 0.5.0 ([#370](https://github.com/dfinity/orbit/pull/370))

- **control-panel:** allow deploying station to subnet of choice ([#372](https://github.com/dfinity/orbit/pull/372))

- **dfx-orbit:** support installing canisters with large WASM ([#380](https://github.com/dfinity/orbit/pull/380))

- **station:** add canister execution method and validation pair edit variant ([#381](https://github.com/dfinity/orbit/pull/381))

- **station:** allow external canister creation on subnet of choice ([#383](https://github.com/dfinity/orbit/pull/383))

- **wallet:** add external canister method call ui ([#385](https://github.com/dfinity/orbit/pull/385))

- **station:** init with default external canisters policies ([#393](https://github.com/dfinity/orbit/pull/393))


### 🩹 Fixes

- **release:** workaround nx bug in release script ([#375](https://github.com/dfinity/orbit/pull/375))


### ❤️  Thank You

- Kepler Vital
- Leon Tan
- mraszyk @mraszyk

## 0.0.2-alpha.10 (2024-10-02)


### 🚀 Features

- **station:** notify failed station upgrade

- **wallet:** external canisters list page

- **wallet:** add external canister setup wizard

- **wallet:** bootstrap external canister detail page

- **wallet:** add canister top up dialog

- **station:** add ability to cancel pending requests to EditUserOperation

- **wallet:** add canister unlink dialog

- **station,upgrader:** support large station and upgrader wasm

- **wallet:** add canister ic settings dialog

- **wallet:** add canister install dialog

- **wallet:** add default json visualizer to unknown operations

- **station:** external canister input to accept opt policies and permissions by type

- **station:** large WASM support for external canisters


### ❤️  Thank You

- Jan Hrubes
- Kepler Vital
- Leon Tan
- mraszyk

## 0.0.2-alpha.9 (2024-08-27)


### 🚀 Features

- **wallet:** show global external canister permissions


### 🩹 Fixes

- **release:** compat file includes correct api version


### ❤️  Thank You

- Kepler Vital

## 0.0.2-alpha.8 (2024-08-26)


### 🚀 Features

- **wallet:** add disaster recovery config UI

- **station:** address book of external canisters

- **station:** add external canister management

- **station:** external canister method calls permissions

- **station:** integrate request policies and external canisters

- **station:** add external canister endpoints

- **station:** mint cycles to top up station

- **station:** use different types for input and get of external canister policies

- **station:** use own policies & permissions for canisters cycles fund

- **station:** add comments to batch transfers via CSV

- **station:** add frontend to manage cycle obtain startegies

- **station:** add fee, comment, from address to csv export

- **station:** optimized repository lookups


### 🩹 Fixes

- **station:** requests are visible to users with approval rights


### ❤️  Thank You

- Kepler Vital
- Leon Tan
- olaszakos

## 0.0.2-alpha.7 (2024-07-29)


### 🚀 Features

- **wallet:** remove unsafe-eval csp by bumping the agent

- **wallet:** add advanced and automated mode to upgrades

- **wallet:** prompt the user to update if new version available


### ❤️  Thank You

- Kepler Vital

## 0.0.2-alpha.6 (2024-07-04)


### 🚀 Features

- **station:** disaster recovery MVP

- **wallet:** Always lowercase ICP Ledger addresses

- **upgrader:** disaster recovery flow reuses the same upgrader canister

- **upgrader:** disaster recovery recreates accounts


### ❤️  Thank You

- Kepler Vital
- Max
- olaszakos

## 0.0.2-alpha.5 (2024-06-24)


### 🚀 Features

- **station:** introduce ChangeManagedCanister request type

- **station:** add CreateManagedCanister request type

- **station:** add canister_status endpoint

- **control-panel:** add artifact api

- **control-panel:** add registry api interface and repository

- **station:** add CallExternalCanister request type

- **control-panel:** add registry api implementation

- **control-panel:** add find next module version

- **station:** optional fallback controller


### 🩹 Fixes

- **wallet:** permission page shows individual resource section


### ❤️  Thank You

- Kepler Vital
- Max
- mraszyk

## 0.0.2-alpha.4 (2024-05-29)


### 🚀 Features

- **wallet:** add versioned path to wallet ui

- **wallet:** assure api compatibility check is resilient to missing file


### ❤️  Thank You

- Jan Wendling
- Kepler Vital
- mraszyk

## 0.0.2-alpha.3 (2024-05-17)

### 🚀 Features

- add user station labels

### 🔥 Performance

- reduce canister running costs

### ❤️ Thank You

- Kepler Vital
- mraszyk
- olaszakos

## 0.0.2-alpha.2 (2024-05-13)

### 🚀 Features

- show manage system info permission

### ❤️ Thank You

- Kepler Vital

## 0.0.2-alpha.1 (2024-05-13)

### 🚀 Features

- enable users to update the station name

### ❤️ Thank You

- Kepler Vital

## 0.0.2-alpha.0 (2024-05-12)

### 🚀 Features

- show deploy wallet quota exceeded error screen

- let user add station name

- show acceptance rules for proposal

- add notifications for the requester for failed/rejected request

- add core logger using pino

- support login with internet identity

- add control-panel canister integrated with the wallet ui

- added wallet management user interface

### 🩹 Fixes

- safari can open ii window

### ❤️ Thank You

- Kepler Vital
- olaszakos
