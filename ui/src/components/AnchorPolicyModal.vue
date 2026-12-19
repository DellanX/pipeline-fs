<template>
  <dialog
    ref="dialog"
    class="m-auto max-h-[90vh] w-[min(48rem,calc(100%-2rem))] overflow-y-auto rounded-2xl border border-gray-200 bg-white p-0 text-gray-900 shadow-2xl backdrop:bg-gray-950/60 dark:border-gray-700 dark:bg-gray-900 dark:text-gray-100"
    aria-labelledby="anchor-policy-title"
    @click="closeOnBackdrop"
    @close="emit('close')"
  >
    <form @submit.prevent="submit">
      <div class="flex items-start justify-between gap-4 border-b border-gray-200 p-5 dark:border-gray-800 sm:p-6">
        <div>
          <p class="text-xs font-semibold uppercase tracking-[0.16em] text-indigo-600 dark:text-indigo-400">Fixed ingress edge</p>
          <h2 id="anchor-policy-title" class="mt-1 text-xl font-semibold">Root → Anchor policy</h2>
          <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">
            Configure triggers and conditions for the fixed edge between root and anchor.
          </p>
        </div>
        <button
          type="button"
          @click="close"
          class="rounded-lg border border-gray-300 px-2.5 py-1.5 text-sm font-medium hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:border-gray-700 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
          aria-label="Close anchor policy editor"
        >
          Close
        </button>
      </div>

      <div class="space-y-5 p-5 sm:p-6">
        <p
          v-if="store.saveError || store.mutationError"
          class="rounded-lg border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-900 dark:bg-red-950 dark:text-red-200"
          role="alert"
        >
          Failed to save anchor policy: {{ store.saveError || store.mutationError }}
        </p>

        <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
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
        </div>

        <p class="text-xs text-gray-400 dark:text-gray-500">
          The root→anchor edge is fixed. Only its triggers and conditions can be customized.
        </p>
      </div>

      <div class="flex justify-end gap-3 border-t border-gray-200 p-5 dark:border-gray-800 sm:px-6">
        <button
          type="button"
          @click="close"
          class="rounded-lg border border-gray-300 px-4 py-2 text-sm font-medium hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:border-gray-700 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
        >
          Cancel
        </button>
        <button
          type="submit"
          :disabled="store.saving || store.mutating"
          class="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
        >
          {{ (store.saving || store.mutating) ? 'Saving…' : 'Save policy' }}
        </button>
      </div>
    </form>
  </dialog>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref } from 'vue';
import PolicyListEditor from '@/components/PolicyListEditor.vue';
import { usePipelineStore } from '@/stores/pipeline';
import type { PolicyConfig } from '@/types/PipelineConfig';

const props = defineProps<{
  policy: PolicyConfig;
}>();

const emit = defineEmits<{
  close: [];
}>();

const store = usePipelineStore();
const dialog = ref<HTMLDialogElement | null>(null);
const draft = reactive<PolicyConfig>(clone(props.policy));

onMounted(() => {
  store.mutationError = null;
  dialog.value?.showModal();
});

onBeforeUnmount(() => {
  if (dialog.value?.open) dialog.value.close();
});

async function submit() {
  // Persist via the dedicated anchor-policy mutation.
  // We use the store's saveConfig path is overkill; call mutation directly through store helper.
  const ok = await store.updateAnchorPolicy(clone(draft));
  if (ok) close();
}

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function close() {
  if (dialog.value?.open) dialog.value.close();
}

function closeOnBackdrop(event: MouseEvent) {
  if (event.target === dialog.value) close();
}
</script>
