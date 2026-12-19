<template>
  <div>
    <div class="mb-2 flex items-center justify-between gap-2">
      <p class="text-xs font-medium uppercase tracking-wide text-gray-500 dark:text-gray-400">{{ label }}</p>
      <button
        type="button"
        class="rounded-lg border border-gray-300 px-2 py-1 text-[11px] font-semibold text-gray-700 hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:border-gray-700 dark:text-gray-300 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
        @click="add"
      >
        + Add
      </button>
    </div>

    <ul v-if="items.length" class="space-y-2">
      <li
        v-for="(item, index) in items"
        :key="index"
        class="rounded-lg border border-gray-200 bg-white p-3 dark:border-gray-800 dark:bg-gray-900"
      >
        <div class="flex items-start gap-2">
          <label class="min-w-0 flex-1">
            <span class="sr-only">{{ typeLabel }}</span>
            <input
              :value="item[typeKey] ?? ''"
              :placeholder="typeLabel"
              class="w-full rounded-lg border border-gray-300 bg-gray-50 px-2.5 py-1.5 font-mono text-xs text-gray-800 focus:border-indigo-500 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950 dark:text-gray-200 dark:focus:bg-gray-900"
              @input="setType(item, $event)"
            />
          </label>
          <button
            type="button"
            class="rounded-lg border border-red-200 px-2.5 py-1.5 text-[11px] font-semibold text-red-700 hover:border-red-300 hover:bg-red-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-500 dark:border-red-900 dark:text-red-300 dark:hover:bg-red-950 dark:focus-visible:outline-red-400"
            :aria-label="`Remove ${label.toLowerCase()} item ${index + 1}`"
            @click="remove(index)"
          >
            Remove
          </button>
        </div>

        <div class="mt-2 grid grid-cols-2 gap-2">
          <label class="block">
            <span class="mb-1 block text-[11px] font-medium uppercase tracking-wide text-gray-400 dark:text-gray-500">Id (optional)</span>
            <input :value="item.id ?? ''" placeholder="e.g. nightly" class="w-full rounded-lg border border-gray-300 bg-gray-50 px-2.5 py-1.5 font-mono text-xs text-gray-800 dark:border-gray-700 dark:bg-gray-950 dark:text-gray-200" @input="setId(item, $event)" />
          </label>
          <label class="flex items-center gap-2 pt-5 text-xs text-gray-600 dark:text-gray-300">
            <input type="checkbox" :checked="item.enabled !== false" @change="setEnabled(item, $event)" />
            Enabled
          </label>
        </div>

        <div class="mt-2">
          <p class="mb-1 text-[11px] font-medium uppercase tracking-wide text-gray-400 dark:text-gray-500">Parameters (JSON)</p>
          <JsonValueField
            :model-value="item.parameters"
            :rows="3"
            @update:model-value="setParameters(item, $event)"
          />
        </div>

        <details class="mt-2">
          <summary class="cursor-pointer text-[11px] font-medium uppercase tracking-wide text-gray-400 dark:text-gray-500">Run-cause filter (when)</summary>
          <p class="mt-1 text-[11px] text-gray-500 dark:text-gray-400">Optional. Limit this item to specific causes (manual/scheduled/push/startup/api) or trigger ids/types.</p>
          <div class="mt-2">
            <JsonValueField :model-value="item.when ?? null" :rows="3" @update:model-value="setWhen(item, $event)" />
          </div>
        </details>
      </li>
    </ul>

    <p v-else class="text-sm text-gray-500 dark:text-gray-400">None</p>
  </div>
</template>

<script setup lang="ts">
import JsonValueField from '@/components/JsonValueField.vue';

type PolicyItem = {
  id?: string | null;
  triggerType?: string | null;
  conditionType?: string | null;
  actionType?: string | null;
  parameters?: unknown;
  enabled?: boolean | null;
  when?: unknown;
};

const props = defineProps<{
  label: string;
  typeLabel: string;
  typeKey: 'triggerType' | 'conditionType' | 'actionType';
  items: PolicyItem[];
}>();

function setType(item: PolicyItem, event: Event) {
  item[props.typeKey] = (event.target as HTMLInputElement).value || null;
}

function setParameters(item: PolicyItem, value: unknown) {
  item.parameters = value;
}

function setId(item: PolicyItem, event: Event) {
  item.id = (event.target as HTMLInputElement).value || null;
}
function setEnabled(item: PolicyItem, event: Event) {
  item.enabled = (event.target as HTMLInputElement).checked;
}
function setWhen(item: PolicyItem, value: unknown) {
  item.when = value;
}
function add() {
  props.items.push({ [props.typeKey]: '', parameters: null, enabled: true, id: null, when: null });
}

function remove(index: number) {
  props.items.splice(index, 1);
}
</script>
