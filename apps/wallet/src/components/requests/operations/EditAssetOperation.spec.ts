import { flushPromises } from '@vue/test-utils';
import { afterEach, describe, expect, it, vi } from 'vitest';
import AssetForm from '~/components/assets/AssetForm.vue';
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

const operationWithChange = (change: ChangeMetadata): EditAssetOperationDTO => ({
  input: {
    asset_id: 'asset-id',
    name: [],
    symbol: [],
    blockchain: [],
    standards: [],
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

const renderPreview = async (metadata: Asset['metadata'], change: ChangeMetadata) => {
  vi.spyOn(services().station, 'getAsset').mockResolvedValueOnce({
    asset: assetWithMetadata(metadata),
    privileges: { id: 'asset-id', can_edit: true, can_delete: true },
  });

  const operation = operationWithChange(change);
  const wrapper = mount(EditAssetOperation, {
    props: { request: requestWith(operation), operation, mode: 'detail' },
  });
  await flushPromises();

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
});
