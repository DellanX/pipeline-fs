<template>
  <dialog
    ref="dialog"
    class="m-auto max-h-[90vh] w-[min(52rem,calc(100%-2rem))] overflow-y-auto rounded-2xl border border-gray-200 bg-white p-0 text-gray-900 shadow-2xl backdrop:bg-gray-950/60 dark:border-gray-700 dark:bg-gray-900 dark:text-gray-100"
    aria-labelledby="edge-editor-title"
    @click="closeOnBackdrop"
    @close="emit('close')"
  >
    <form @submit.prevent="submit">
      <div class="flex items-start justify-between gap-4 border-b border-gray-200 p-5 dark:border-gray-800 sm:p-6">
        <div>
          <p class="text-xs font-semibold uppercase tracking-[0.16em] text-indigo-600 dark:text-indigo-400">Migration edge</p>
          <h2 id="edge-editor-title" class="mt-1 text-xl font-semibold">Reconfigure edge</h2>
          <p class="mt-1 break-all font-mono text-xs text-gray-500 dark:text-gray-400">{{ edge.id }}</p>
        </div>
        <button
          type="button"
          @click="close"
          class="rounded-lg border border-gray-300 px-2.5 py-1.5 text-sm font-medium hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:border-gray-700 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
          aria-label="Close edge editor"
        >
          Close
        </button>
      </div>

      <div class="space-y-5 p-5 sm:p-6">
        <p
          v-if="store.mutationError"
          class="rounded-lg border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-900 dark:bg-red-950 dark:text-red-200"
          role="alert"
        >
          Failed to save edge: {{ store.mutationError }}
        </p>

        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <label class="block text-sm">
            <span class="text-gray-500 dark:text-gray-400">Source stage</span>
            <select
              v-model="draft.source"
              class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950"
            >
              <option v-for="stage in stageOptions" :key="stage.value" :value="stage.value">
                {{ stage.label }}
              </option>
            </select>
          </label>

          <label class="block text-sm">
            <span class="text-gray-500 dark:text-gray-400">Destination stage</span>
            <select
              v-model="draft.destination"
              required
              class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950"
            >
              <option v-for="stage in stageOptions" :key="stage.value" :value="stage.value">
                {{ stage.label }}
              </option>
            </select>
          </label>
        </div>
        <p class="text-xs text-gray-400 dark:text-gray-500">
          Each edge has one destination. Branching and merging are handled by the nodes outside this pipeline.
        </p>

        <div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
          <PolicyListEditor
            label="Triggers"
            type-label="Trigger type"
            type-key="triggerType"
            :items="draft.triggers"
          />
          <PolicyListEditor
            label="Conditions"
            type-label="Condition type"
            type-key="conditionType"
            :items="draft.conditions"
          />
          <PolicyListEditor
            label="Actions"
            type-label="Action type"
            type-key="actionType"
            :items="draft.actions"
          />
        </div>
      </div>

      <div class="flex flex-wrap items-center justify-between gap-3 border-t border-gray-200 p-5 dark:border-gray-800 sm:px-6">
        <button
          type="button"
          :disabled="store.mutating"
          @click="remove"
          class="rounded-lg border border-red-200 px-3 py-2 text-sm font-semibold text-red-700 hover:border-red-300 hover:bg-red-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-500 disabled:opacity-50 dark:border-red-900 dark:text-red-300 dark:hover:bg-red-950 dark:focus-visible:outline-red-400"
        >
          Delete edge
        </button>
        <div class="flex gap-3">
          <button
            type="button"
            @click="close"
            class="rounded-lg border border-gray-300 px-4 py-2 text-sm font-medium hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:border-gray-700 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
          >
            Cancel
          </button>
          <button
            type="submit"
            :disabled="store.mutating"
            class="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
          >
            {{ store.mutating ? 'Saving…' : 'Save edge' }}
          </button>
        </div>
      </div>
    </form>
  </dialog>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue';
import PolicyListEditor from '@/components/PolicyListEditor.vue';
import { usePipelineStore } from '@/stores/pipeline';
import type { MigrationConfig } from '@/types/PipelineConfig';
import type { MigrationConfigInput } from '@/graphql/generated/graphql';

const props = defineProps<{
  edge: MigrationConfig;
  stages: Array<{ value: string; label: string }>;
}>();

const emit = defineEmits<{
  close: [];
}>();

const store = usePipelineStore();
const dialog = ref<HTMLDialogElement | null>(null);
const draft = reactive<MigrationConfig>(clone(props.edge));

const stageOptions = computed(() => {
  const options = [...props.stages];
  const values = new Set(options.map((stage) => stage.value));

  if (!values.has(draft.source)) {
    options.push({ value: draft.source, label: `${draft.source} (current source)` });
    values.add(draft.source);
  }

  if (!values.has(draft.destination)) {
    options.push({
      value: draft.destination,
      label: draft.destination
        ? `${draft.destination} (current destination)`
        : 'Select a destination…',
    });
  }

  return options;
});

onMounted(() => {
  store.mutationError = null;
  dialog.value?.showModal();
});

onBeforeUnmount(() => {
  if (dialog.value?.open) dialog.value.close();
});

async function submit() {
  const saved = await store.updateEdge(toInput());
  if (saved) close();
}

async function remove() {
  if (!window.confirm(`Delete edge “${props.edge.id}”?`)) return;

  const deleted = await store.deleteEdge(props.edge.id);
  if (deleted) close();
}

function toInput(): MigrationConfigInput {
  return JSON.parse(JSON.stringify(draft)) as MigrationConfigInput;
}

function clone(edge: MigrationConfig): MigrationConfig {
  return JSON.parse(JSON.stringify(edge)) as MigrationConfig;
}

function close() {
  if (dialog.value?.open) dialog.value.close();
}

function closeOnBackdrop(event: MouseEvent) {
  if (event.target === dialog.value) close();
}
</script>
