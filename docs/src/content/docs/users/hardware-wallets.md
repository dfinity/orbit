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

Consent messages describe a call from the station data:

- **Creating a request:** anyone can fetch the message. Account names are only shown to principals that can read the account, others see the account id.
- **Approving or cancelling a request:** the message includes the stored request. It is returned to principals that can read that request, and to the anonymous principal while the request is still open (awaiting approvals). Once the request has been approved, rejected, cancelled or executed, only principals that can read it get the message; anyone else gets a `ConsentMessageUnavailable` error.

The anonymous principal gets the same message as readers, except that account names follow the account read permission (it sees account ids) and the requester is shown by user name, never by identity. Request ids are random, so only someone who was given the id of an open request can fetch its description.

## **Approving and Cancelling with a Ledger**

The Ledger ICP app (version 4.2.18 and later) only accepts a consent message that was fetched by the anonymous principal or by the device's own principal, and the device cannot fetch it itself. Signing tools therefore:

1. Call `icrc21_canister_call_consent_message` **anonymously**, passing the call the device will sign (for example `approve_request` with the request id and decision), while the request is open.
2. Pass the consent request, the call and the certificate of the consent response to the device, which verifies the certificate, shows the message and signs the call with the approver's identity.

The approver's identity on the hardware wallet stays the only identity that can approve or cancel; fetching the message anonymously only lets the signing tool show the request on the device. A request that is no longer open cannot be approved or cancelled, so its message is not needed for signing.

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
