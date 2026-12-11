import { flushPromises } from '@vue/test-utils';
import { Principal } from '@dfinity/principal';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  EditPermissionOperation as EditPermissionOperationDTO,
  Request,
  Resource,
} from '~/generated/station/station.did';
import { services } from '~/plugins/services.plugin';
import { mount } from '~/test.utils';
import EditPermissionOperation from './EditPermissionOperation.vue';

const CANISTER_ID = 'ryjl3-tyaaa-aaaaa-aaaba-cai';

const operationFor = (resource: Resource): EditPermissionOperationDTO => ({
  input: {
    resource,
    auth_scope: [],
    users: [['user-id']],
    user_groups: [],
  },
});

const requestWith = (operation: EditPermissionOperationDTO): Request => ({
  id: 'request-id',
  title: 'Edit permission',
  summary: [],
  status: { Created: null },
  approvals: [],
  created_at: '',
  execution_plan: { Immediate: null },
  expiration_dt: '',
  requested_by: 'requester-id',
  tags: [],
  deduplication_key: [],
  operation: { EditPermission: operation },
});

const render = async (resource: Resource, mode: 'list' | 'detail') => {
  vi.spyOn(services().station, 'getPermission').mockResolvedValue({
    permission: {
      resource,
      allow: { auth_scope: { Restricted: null }, users: [], user_groups: [] },
    },
    privileges: { resource, can_edit: true },
  });

  const operation = operationFor(resource);
  const wrapper = mount(EditPermissionOperation, {
    props: { request: requestWith(operation), operation, mode },
  });
  await flushPromises();

  return wrapper;
};

const text = (wrapper: Awaited<ReturnType<typeof render>>, testId: string) => {
  const element = wrapper.find(`[data-test-id="${testId}"]`);
  return element.exists() ? element.text() : undefined;
};

describe('EditPermissionOperation', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it.each(['list', 'detail'] as const)('shows the targeted account in %s mode', async mode => {
    const wrapper = await render({ Account: { Transfer: { Id: 'account-id' } } }, mode);

    expect(text(wrapper, 'edit-permission-target')).toBe('account-id');
    expect(text(wrapper, 'edit-permission-method')).toBeUndefined();
    expect(text(wrapper, 'edit-permission-validation-method')).toBeUndefined();
  });

  it.each(['list', 'detail'] as const)('shows no target for any account in %s mode', async mode => {
    const wrapper = await render({ Account: { Transfer: { Any: null } } }, mode);

    expect(text(wrapper, 'edit-permission-target')).toBeUndefined();
  });

  it.each(['list', 'detail'] as const)(
    'shows the targeted canister and method of a call in %s mode',
    async mode => {
      const wrapper = await render(
        {
          ExternalCanister: {
            Call: {
              execution_method: {
                ExecutionMethod: {
                  canister_id: Principal.fromText(CANISTER_ID),
                  method_name: 'transfer',
                },
              },
              validation_method: { No: null },
            },
          },
        },
        mode,
      );

      expect(text(wrapper, 'edit-permission-target')).toBe(CANISTER_ID);
      expect(text(wrapper, 'edit-permission-method')).toBe('"transfer"');
      expect(text(wrapper, 'edit-permission-validation-method')).toBe('No validation');
    },
  );

  it.each(['list', 'detail'] as const)(
    'shows the validation method on the targeted canister by name in %s mode',
    async mode => {
      const wrapper = await render(
        {
          ExternalCanister: {
            Call: {
              execution_method: {
                ExecutionMethod: {
                  canister_id: Principal.fromText(CANISTER_ID),
                  method_name: 'transfer',
                },
              },
              validation_method: {
                ValidationMethod: {
                  canister_id: Principal.fromText(CANISTER_ID),
                  method_name: 'validate_transfer',
                },
              },
            },
          },
        },
        mode,
      );

      expect(text(wrapper, 'edit-permission-validation-method')).toBe('"validate_transfer"');
    },
  );

  it.each(['list', 'detail'] as const)(
    'shows the validation method and its canister for a call to any canister in %s mode',
    async mode => {
      const wrapper = await render(
        {
          ExternalCanister: {
            Call: {
              execution_method: { Any: null },
              validation_method: {
                ValidationMethod: {
                  canister_id: Principal.fromText(CANISTER_ID),
                  method_name: 'validate_transfer',
                },
              },
            },
          },
        },
        mode,
      );

      expect(text(wrapper, 'edit-permission-target')).toBeUndefined();
      expect(text(wrapper, 'edit-permission-validation-method')).toBe(
        `"validate_transfer" on canister "${CANISTER_ID}"`,
      );
    },
  );

  it.each(['list', 'detail'] as const)(
    'keeps empty and label-like method names visible and distinct in %s mode',
    async mode => {
      const wrapper = await render(
        {
          ExternalCanister: {
            Call: {
              execution_method: {
                ExecutionMethod: {
                  canister_id: Principal.fromText(CANISTER_ID),
                  method_name: '',
                },
              },
              validation_method: {
                ValidationMethod: {
                  canister_id: Principal.fromText(CANISTER_ID),
                  method_name: 'No validation',
                },
              },
            },
          },
        },
        mode,
      );

      expect(text(wrapper, 'edit-permission-method')).toBe('""');
      expect(text(wrapper, 'edit-permission-validation-method')).toBe('"No validation"');
    },
  );

  it.each(['list', 'detail'] as const)(
    'shows the wildcard execution method as any method in %s mode',
    async mode => {
      const wrapper = await render(
        {
          ExternalCanister: {
            Call: {
              execution_method: {
                ExecutionMethod: {
                  canister_id: Principal.fromText(CANISTER_ID),
                  method_name: '*',
                },
              },
              validation_method: { No: null },
            },
          },
        },
        mode,
      );

      expect(text(wrapper, 'edit-permission-target')).toBe(CANISTER_ID);
      expect(text(wrapper, 'edit-permission-method')).toBe('Any');
    },
  );
});
