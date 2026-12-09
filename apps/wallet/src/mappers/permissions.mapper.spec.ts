import { describe, expect, it } from 'vitest';
import { Principal } from '@dfinity/principal';
import { Resource } from '~/generated/station/station.did';
import {
  fromResourceToDisplayText,
  fromResourceToTargetId,
  fromResourceToTargetMethod,
} from '~/mappers/permissions.mapper';

const CANISTER_ID = 'ryjl3-tyaaa-aaaaa-aaaba-cai';

const callResource = (method_name: string): Resource => ({
  ExternalCanister: {
    Call: {
      execution_method: {
        ExecutionMethod: { canister_id: Principal.fromText(CANISTER_ID), method_name },
      },
      validation_method: { No: null },
    },
  },
});

describe('PermissionsMapper', () => {
  it('should map resource to a display key', () => {
    expect(fromResourceToDisplayText({ Account: { List: null } })).toBe('account_list');
    expect(fromResourceToDisplayText({ Account: { Create: null } })).toBe('account_create');
    expect(fromResourceToDisplayText({ Account: { Read: { Id: '1' } } })).toBe('account_read_id');
    expect(fromResourceToDisplayText({ Account: { Read: { Any: null } } })).toBe(
      'account_read_any',
    );
    expect(fromResourceToDisplayText({ System: { ManageSystemInfo: null } })).toBe(
      'system_managesysteminfo',
    );
    expect(fromResourceToDisplayText({ System: { Upgrade: null } })).toBe('system_upgrade');
    expect(
      fromResourceToDisplayText({
        ExternalCanister: {
          Call: { execution_method: { Any: null }, validation_method: { No: null } },
        },
      }),
    ).toBe('externalcanister_call_execution_method_any_validation_method_no');
  });

  it('should map a resource to the id of the record it targets', () => {
    expect(fromResourceToTargetId({ Account: { Transfer: { Id: '1' } } })).toBe('1');
    expect(fromResourceToTargetId({ Account: { Transfer: { Any: null } } })).toBeUndefined();
    expect(fromResourceToTargetId({ User: { Update: { Id: '2' } } })).toBe('2');
    expect(fromResourceToTargetId({ Account: { List: null } })).toBeUndefined();
    expect(fromResourceToTargetId({ System: { Upgrade: null } })).toBeUndefined();
    expect(
      fromResourceToTargetId({
        ExternalCanister: { Fund: { Canister: Principal.fromText(CANISTER_ID) } },
      }),
    ).toBe(CANISTER_ID);
    expect(fromResourceToTargetId({ ExternalCanister: { Fund: { Any: null } } })).toBeUndefined();
    expect(fromResourceToTargetId(callResource('transfer'))).toBe(CANISTER_ID);
    expect(
      fromResourceToTargetId({
        ExternalCanister: {
          Call: { execution_method: { Any: null }, validation_method: { No: null } },
        },
      }),
    ).toBeUndefined();
  });

  it('should map an external canister call resource to the method it targets', () => {
    expect(fromResourceToTargetMethod(callResource('transfer'))).toBe('transfer');
    expect(
      fromResourceToTargetMethod({
        ExternalCanister: {
          Call: { execution_method: { Any: null }, validation_method: { No: null } },
        },
      }),
    ).toBeUndefined();
    expect(
      fromResourceToTargetMethod({
        ExternalCanister: { Fund: { Canister: Principal.fromText(CANISTER_ID) } },
      }),
    ).toBeUndefined();
    expect(fromResourceToTargetMethod({ Account: { Transfer: { Id: '1' } } })).toBeUndefined();
  });
});
