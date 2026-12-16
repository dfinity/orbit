import { flushPromises } from '@vue/test-utils';
import { afterEach, describe, expect, it, vi } from 'vitest';
import AssetForm from '~/components/assets/AssetForm.vue';
import MetadataField from '~/components/inputs/MetadataField.vue';
import {
  Asset,
  ChangeMetadata,
  EditAssetOperation as EditAssetOperationDTO,
  Request,
} from '~/generated/station/station.did';
import { services } from '~/plugins/services.plugin';
import { mount } from '~/test.utils';
import EditAssetOperation from './EditAssetOperation.vue';

const assetWithMetadata = (metadata: Asset['metadata']): Asset => ({
  id: 'asset-id',
  name: 'Internet Computer',
  symbol: 'ICP',
  decimals: 8,
  blockchain: 'icp',
  standards: ['icp_native'],
  metadata,
});

const operationWithChange = (
  change: ChangeMetadata,
  standards: EditAssetOperationDTO['input']['standards'] = [],
): EditAssetOperationDTO => ({
  input: {
    asset_id: 'asset-id',
    name: [],
    symbol: [],
    blockchain: [],
    standards,
    change_metadata: [change],
  },
});

const requestWith = (operation: EditAssetOperationDTO): Request => ({
  id: 'request-id',
  title: 'Edit asset',
  summary: [],
  status: { Created: null },
  approvals: [],
  created_at: '',
  execution_plan: { Immediate: null },
  expiration_dt: '',
  requested_by: 'requester-id',
  tags: [],
  deduplication_key: [],
  operation: { EditAsset: operation },
});

const mountPreview = async (
  metadata: Asset['metadata'],
  change: ChangeMetadata,
  standards: EditAssetOperationDTO['input']['standards'] = [],
) => {
  vi.spyOn(services().station, 'getAsset').mockResolvedValueOnce({
    asset: assetWithMetadata(metadata),
    privileges: { id: 'asset-id', can_edit: true, can_delete: true },
  });

  const operation = operationWithChange(change, standards);
  const wrapper = mount(EditAssetOperation, {
    props: { request: requestWith(operation), operation, mode: 'detail' },
  });
  await flushPromises();

  return wrapper;
};

const inputValue = (wrapper: Awaited<ReturnType<typeof mountPreview>>, name: string) =>
  (wrapper.find(`input[name="${name}"]`).element as HTMLInputElement).value;

const renderPreview = async (metadata: Asset['metadata'], change: ChangeMetadata) => {
  const wrapper = await mountPreview(metadata, change);
  const form = wrapper.findComponent(AssetForm);

  return {
    before: form.props('currentAsset')?.metadata,
    after: form.props('modelValue').metadata,
  };
};

describe('EditAssetOperation', () => {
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

  it('shows a removed index canister id next to the empty proposed one', async () => {
    const wrapper = await mountPreview(
      [
        { key: 'ledger_canister_id', value: 'ryjl3-tyaaa-aaaaa-aaaba-cai' },
        { key: 'index_canister_id', value: 'qhbym-qaaaa-aaaaa-aaafq-cai' },
      ],
      { RemoveKeys: ['index_canister_id'] },
    );

    expect(inputValue(wrapper, 'metadata_index_canister_id-before')).toBe(
      'qhbym-qaaaa-aaaaa-aaafq-cai',
    );
    expect(inputValue(wrapper, 'metadata_index_canister_id')).toBe('');
  });

  it('shows an added index canister id next to the empty current one', async () => {
    const wrapper = await mountPreview(
      [{ key: 'ledger_canister_id', value: 'ryjl3-tyaaa-aaaaa-aaaba-cai' }],
      { OverrideSpecifiedBy: [{ key: 'index_canister_id', value: 'qhbym-qaaaa-aaaaa-aaafq-cai' }] },
    );

    expect(inputValue(wrapper, 'metadata_index_canister_id-before')).toBe('');
    expect(inputValue(wrapper, 'metadata_index_canister_id')).toBe('qhbym-qaaaa-aaaaa-aaafq-cai');
  });

  it('shows the metadata change when the edit clears the standards', async () => {
    const wrapper = await mountPreview(
      [{ key: 'tier', value: 'basic' }],
      { OverrideSpecifiedBy: [{ key: 'tier', value: 'premium' }] },
      [[]],
    );

    const fields = wrapper.findAllComponents(MetadataField);

    expect(fields.map(field => field.props('modelValue'))).toEqual([
      [{ key: 'tier', value: 'basic' }],
      [{ key: 'tier', value: 'premium' }],
    ]);
  });

  it('shows a removed index canister id with an empty value as a change', async () => {
    const wrapper = await mountPreview(
      [
        { key: 'ledger_canister_id', value: 'ryjl3-tyaaa-aaaaa-aaaba-cai' },
        { key: 'index_canister_id', value: '' },
      ],
      { RemoveKeys: ['index_canister_id'] },
    );

    expect(wrapper.find('input[name="metadata_index_canister_id-before"]').exists()).toBe(true);
    expect(wrapper.find('input[name="metadata_index_canister_id"]').attributes('placeholder')).toBe(
      'None',
    );
  });

  it('shows no asset fields when the asset cannot be loaded', async () => {
    vi.spyOn(services().station, 'getAsset').mockRejectedValueOnce(new Error('unavailable'));

    const operation = operationWithChange({ RemoveKeys: ['tier'] });
    const wrapper = mount(EditAssetOperation, {
      props: { request: requestWith(operation), operation, mode: 'detail' },
    });
    await flushPromises();

    expect(wrapper.find('input[name="name"]').exists()).toBe(false);
    expect(wrapper.findAllComponents(MetadataField)).toHaveLength(0);
  });
});
