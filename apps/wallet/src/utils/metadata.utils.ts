import { ChangeAddressBookMetadata, ChangeMetadata } from '~/generated/station/station.did';
import { unreachable, variantIs } from '~/utils/helper.utils';

export interface MetadataEntry {
  key: string;
  value: string;
}

/**
 * Returns the metadata that results from applying the change, following the station's rules:
 *
 * - `ReplaceAllBy` replaces every entry,
 * - `OverrideSpecifiedBy` sets the value of each given key, adding the keys that are not present,
 * - `RemoveKeys` removes the given keys.
 *
 * Keys are unique, the last value given for a key wins. The input metadata is left unchanged.
 */
export const applyMetadataChange = (
  metadata: MetadataEntry[],
  change: ChangeAddressBookMetadata | ChangeMetadata,
): MetadataEntry[] => {
  const entries = new Map(metadata.map(({ key, value }) => [key, value]));

  if (variantIs(change, 'ReplaceAllBy')) {
    entries.clear();
    change.ReplaceAllBy.forEach(({ key, value }) => entries.set(key, value));
  } else if (variantIs(change, 'OverrideSpecifiedBy')) {
    change.OverrideSpecifiedBy.forEach(({ key, value }) => entries.set(key, value));
  } else if (variantIs(change, 'RemoveKeys')) {
    change.RemoveKeys.forEach(key => entries.delete(key));
  } else {
    return unreachable(change);
  }

  return Array.from(entries, ([key, value]) => ({ key, value }));
};
