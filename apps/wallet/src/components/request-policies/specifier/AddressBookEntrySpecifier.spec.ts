import { flushPromises } from '@vue/test-utils';
import { describe, expect, it, vi } from 'vitest';
import { AddressBookEntry } from '~/generated/station/station.did';
import { StationService } from '~/services/station.service';
import { mount } from '~/test.utils';
import AddressBookEntrySpecifier from './AddressBookEntrySpecifier.vue';

vi.mock('~/services/station.service', () => {
  const mock: Partial<StationService> = {
    withStationId: vi.fn().mockReturnThis(),
    listAddressBook: vi.fn().mockImplementation(() =>
      Promise.resolve({
        address_book_entries: [{ id: '1', address_owner: 'Alice' } as AddressBookEntry],
        next_offset: [],
        total: BigInt(1),
        privileges: [],
      }),
    ),
  };

  return {
    StationService: vi.fn(() => mock),
  };
});

describe('AddressBookEntrySpecifier', () => {
  it('keeps the ids of entries that are not returned by the station', async () => {
    const wrapper = mount(AddressBookEntrySpecifier, {
      props: {
        modelValue: { Ids: ['1', '2'] },
      },
    });

    await flushPromises();

    const autocomplete = wrapper.findComponent({ name: 'AddressBookAutocomplete' });
    const entries = autocomplete.props('modelValue') as AddressBookEntry[];
    expect(entries.map(entry => entry.id)).toEqual(['1', '2']);
    expect(entries[1].address_owner).toEqual('2');

    const updates = wrapper.emitted('update:modelValue') ?? [];
    expect(updates.length).toBeGreaterThan(0);
    for (const [update] of updates) {
      expect(update).toEqual({ Ids: ['1', '2'] });
    }
  });
});
