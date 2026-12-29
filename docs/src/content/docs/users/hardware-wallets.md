---
title: Signing Requests with a Hardware Wallet
sidebar:
  label: Hardware Wallets
description: How to create, approve and cancel Orbit requests with a hardware wallet such as Ledger.
---

Orbit stations support [ICRC-21](https://github.com/dfinity/wg-identity-authentication/blob/main/topics/ICRC-21/icrc_21_consent_msg.md) consent messages. Before a hardware wallet signs a call to the station, it shows a human readable description of that call, so you can check on the device what you approve: the request, the decision, the amounts, the destinations, the canisters and the hashes of the code that will run.

## **Supported Calls**

| Call              | Signed method     | What the device shows                                                                                             |
| ----------------- | ----------------- | ----------------------------------------------------------------------------------------------------------------- |
| Create a request  | `create_request`  | The operation and all its details, the title, the summary, when it executes and when it expires                   |
| Approve or reject | `approve_request` | The request id and title, your decision and reason, the operation and its details, the schedule and the requester |
| Cancel a request  | `cancel_request`  | The request id and title, your reason, the operation and its details, the schedule and the requester              |

`approve_request` is the same call as `submit_request_approval`: it takes the same argument, returns the same result, has the same permissions and records the approval in the same way. It exists because hardware wallets limit the length of method names (the Ledger ICP app accepts at most 20 bytes) and `submit_request_approval` is longer. Signing tools for hardware wallets use `approve_request`; other clients can keep using `submit_request_approval`.

The station also lists the standards it supports with `icrc10_supported_standards`.

## **Who Can Fetch a Consent Message**

Consent messages describe a call from the station data, and they never show more than the person fetching them could read through the station otherwise:

- **Creating a request:** anyone can fetch the message. Account names are only shown to principals that can read the account, others see the account id.
- **Approving or cancelling a request:** the message includes the stored request, so it is only returned to principals that can read that request. Anyone else, including anonymous callers, gets a `ConsentMessageUnavailable` error that says a principal with read access must fetch the message.

## **Recommended Setup for Hardware Wallets**

Signing tools usually fetch consent messages separately from the signing device, often anonymously. Because anonymous callers cannot read requests, the supported way to approve and cancel requests with a hardware wallet is the following:

1. **Create a read-only viewer.** Add a user to the station for the signing tool, with its own principal (for example a key stored by the signing tool). Do not add it to any approver group or approval policy.
2. **Allow the viewer to read requests.** In **Settings > User Groups & Permissions > Manage Permissions** (see [Permissions & Policies](permissions-policies)), add the viewer user to the **Read** permission for **Requests**. Only approvers can approve a request and only its requester can cancel it, so the viewer cannot do either.
3. **Fetch with the viewer, sign with the device.** The signing tool calls `icrc21_canister_call_consent_message` with the viewer principal, passing the call the hardware wallet will sign (for example `approve_request` with the request id and decision). The station returns the full description of the request. The hardware wallet shows it and signs the call with the approver's own identity.

The approver's identity on the hardware wallet stays the only identity that can approve; the viewer only allows the signing tool to show the request on the device.

## **How Messages Appear on the Device**

Hardware wallets display the message as a title followed by one screen per field. For example, approving a transfer request:

```
Approve request
  Request ID: 1eb83e62-0e61-4726-b737-937339b4d643
  Title: Pay the auditors
  Decision: approve
  Operation: Transfer
  From account: 01010101-0101-0101-0101-010101010101
  Amount: 1.5 ICP
  To: 0e2dd59a4d0e4d4b0d0c6d3c6e0f3c9a6b4f1d2e3c4b5a69788796a5b4c3d2e1
  Standard: icp_native
  Network: mainnet
  Execution: immediately once approved
  Expires: 2025-01-08T12:00:00Z
  Requested by: Alice
```

Messages are in English. Text that users entered, such as titles and names, is shown with characters outside printable ASCII written as `\u{...}`, so that invisible or right-to-left characters cannot change what the device displays.

Upgrades and external canister changes show the SHA-256 hash of the module and of the argument, the same checksums that the wallet shows on the request. Calls with large arguments, such as upgrades that include the whole module in the request, can exceed the amount of data a hardware wallet can sign. For those, upload the module in chunks first, so that the request only refers to the uploaded chunks and their hash.
