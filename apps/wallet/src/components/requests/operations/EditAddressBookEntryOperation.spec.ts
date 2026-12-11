import { flushPromises } from '@vue/test-utils';
import { afterEach, describe, expect, it, vi } from 'vitest';
import AddressBookForm from '~/components/address-book/AddressBookForm.vue';
import {
  AddressBookEntry,
  ChangeAddressBookMetadata,
  EditAddressBookEntryOperation as EditAddressBookEntryOperationDTO,
  Request,
} from '~/generated/station/station.did';
import { services } from '~/plugins/services.plugin';
import { mount } from '~/test.utils';
import EditAddressBookEntryOperation from './EditAddressBookEntryOperation.vue';

const entryWithMetadata = (metadata: AddressBookEntry['metadata']): AddressBookEntry => ({
  id: 'entry-id',
  address_owner: 'Owner',
  address: 'address',
  address_format: 'icp_account_identifier',
  blockchain: 'icp',
  labels: [],
  metadata,
  last_modification_timestamp: '',
});

const operationWithChange = (
  change: ChangeAddressBookMetadata,
): EditAddressBookEntryOperationDTO => ({
  input: {
    address_book_entry_id: 'entry-id',
    address_owner: [],
    labels: [],
    change_metadata: [change],
  },
});

const requestWith = (operation: EditAddressBookEntryOperationDTO): Request => ({
  id: 'request-id',
  title: 'Edit address book entry',
  summary: [],
  status: { Created: null },
  approvals: [],
  created_at: '',
  execution_plan: { Immediate: null },
  expiration_dt: '',
  requested_by: 'requester-id',
  tags: [],
  deduplication_key: [],
  operation: { EditAddressBookEntry: operation },
});

const renderPreview = async (
  metadata: AddressBookEntry['metadata'],
  change: ChangeAddressBookMetadata,
) => {
  vi.spyOn(services().station, 'getAddressBookEntry').mockResolvedValueOnce({
    address_book_entry: entryWithMetadata(metadata),
    privileges: { id: 'entry-id', can_edit: true, can_delete: true },
  });

  const operation = operationWithChange(change);
  const wrapper = mount(EditAddressBookEntryOperation, {
    props: { request: requestWith(operation), operation, mode: 'detail' },
  });
  await flushPromises();

  const form = wrapper.findComponent(AddressBookForm);

  return {
    before: form.props('currentEntry')?.metadata,
    after: form.props('modelValue').metadata,
  };
};

describe('EditAddressBookEntryOperation', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('shows an overridden value next to the current one', async () => {
    const { before, after } = await renderPreview([{ key: 'tier', value: 'basic' }], {
      OverrideSpecifiedBy: [{ key: 'tier', value: 'premium' }],
    });

    expect(before).toEqual([{ key: 'tier', value: 'basic' }]);
    expect(after).toEqual([{ key: 'tier', value: 'premium' }]);
  });

  it('shows keys that the override adds', async () => {
    const { before, after } = await renderPreview([{ key: 'tier', value: 'basic' }], {
      OverrideSpecifiedBy: [{ key: 'region', value: 'eu' }],
    });

    expect(before).toEqual([{ key: 'tier', value: 'basic' }]);
    expect(after).toEqual([
      { key: 'tier', value: 'basic' },
      { key: 'region', value: 'eu' },
    ]);
  });

  it('shows removed keys in the current metadata only', async () => {
    const { before, after } = await renderPreview(
      [
        { key: 'tier', value: 'basic' },
        { key: 'region', value: 'eu' },
      ],
      { RemoveKeys: ['tier'] },
    );

    expect(before).toEqual([
      { key: 'tier', value: 'basic' },
      { key: 'region', value: 'eu' },
    ]);
    expect(after).toEqual([{ key: 'region', value: 'eu' }]);
  });

  it('shows the replacement metadata', async () => {
    const { before, after } = await renderPreview([{ key: 'tier', value: 'basic' }], {
      ReplaceAllBy: [{ key: 'region', value: 'eu' }],
    });

    expect(before).toEqual([{ key: 'tier', value: 'basic' }]);
    expect(after).toEqual([{ key: 'region', value: 'eu' }]);
  });
});
