<template>
  <DiffView :before-value="diffBefore(currentLedgerId)" :after-value="ledgerId ?? null">
    <template #default="{ value, diffMode }">
      <VTextField
        :model-value="value"
        :name="
          diffMode === 'before'
            ? 'metadata_ledger_canister_id-before'
            : 'metadata_ledger_canister_id'
        "
        :label="$t('pages.assets.forms.ledger_canister_id')"
        :placeholder="value === null && props.readonly ? $t('terms.none') : undefined"
        :persistent-placeholder="value === null && props.readonly"
        :variant="props.readonly || isLedgerIdLocked ? 'plain' : 'filled'"
        density="comfortable"
        :readonly="props.readonly || isLedgerIdLocked || diffMode === 'before'"
        :prepend-icon="mdiDatabase"
        :hint="
          isLedgerIdLocked && !props.readonly
            ? $t('pages.assets.forms.ledger_canister_id_immutable')
            : undefined
        "
        :persistent-hint="isLedgerIdLocked && !props.readonly"
        :rules="diffMode === 'before' ? [] : [requiredRule, validCanisterId]"
        @update:model-value="val => diffMode === 'after' && (ledgerId = val)"
      />
    </template>
  </DiffView>
  <DiffView :before-value="diffBefore(currentIndexId)" :after-value="indexId ?? null">
    <template #default="{ value, diffMode }">
      <VTextField
        :model-value="value"
        :name="
          diffMode === 'before' ? 'metadata_index_canister_id-before' : 'metadata_index_canister_id'
        "
        :label="$t('pages.assets.forms.index_canister_id')"
        :placeholder="value === null && props.readonly ? $t('terms.none') : undefined"
        :persistent-placeholder="value === null && props.readonly"
        :variant="props.readonly ? 'plain' : 'filled'"
        density="comfortable"
        :readonly="props.readonly || diffMode === 'before'"
        :prepend-icon="mdiDatabase"
        :rules="diffMode === 'before' ? [] : [requiredRule, validCanisterId]"
        @update:model-value="val => diffMode === 'after' && (indexId = val)"
      />
    </template>
  </DiffView>
</template>
<script lang="ts" setup>
import { mdiDatabase } from '@mdi/js';
import { computed } from 'vue';
import { VTextField } from 'vuetify/components';
import DiffView from '~/components/requests/DiffView.vue';
import { AssetMetadata } from '~/generated/station/station.did';
import { requiredRule, validCanisterId } from '~/utils/form.utils';

const props = withDefaults(
  defineProps<{
    modelValue: AssetMetadata[];
    currentMetadata?: AssetMetadata[];
    readonly: boolean;
    lockLedgerCanisterId?: boolean;
  }>(),
  { currentMetadata: undefined, lockLedgerCanisterId: false },
);

const emit = defineEmits<{
  'update:modelValue': [AssetMetadata[]];
}>();

const ledgerId = computed<string | undefined>({
  get: () => props.modelValue.find(m => m.key === 'ledger_canister_id')?.value,
  set: (value: string | undefined) => {
    const newValue = props.modelValue.filter(m => m.key !== 'ledger_canister_id');
    if (value) {
      newValue.push({ key: 'ledger_canister_id', value });
    }
    emit('update:modelValue', newValue);
  },
});

const indexId = computed<string | undefined>({
  get: () => props.modelValue.find(m => m.key === 'index_canister_id')?.value,
  set: (value: string | undefined) => {
    const newValue = props.modelValue.filter(m => m.key !== 'index_canister_id');
    if (value) {
      newValue.push({ key: 'index_canister_id', value });
    }
    emit('update:modelValue', newValue);
  },
});

const currentLedgerId = computed<string | undefined>(
  () => props.currentMetadata?.find(m => m.key === 'ledger_canister_id')?.value,
);
const currentIndexId = computed<string | undefined>(
  () => props.currentMetadata?.find(m => m.key === 'index_canister_id')?.value,
);

// An absent id is `null`, distinct from an empty value, so adding or removing the key shows as a
// change.
const diffBefore = (value: string | undefined): string | null | undefined =>
  props.currentMetadata ? (value ?? null) : undefined;

// The station rejects an edit that repoints or drops a ledger canister id that is already set, so
// the field is only writable while the asset does not have one yet. The flag has to come from a
// snapshot taken when the asset was loaded: deriving it from the editable model would lock the
// field on the first character typed into an asset that has no ledger yet.
const isLedgerIdLocked = computed(
  () => props.lockLedgerCanisterId || currentLedgerId.value !== undefined,
);
</script>
