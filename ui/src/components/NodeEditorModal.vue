<template>
  <dialog
    ref="dialog"
    class="m-auto max-h-[90vh] w-[min(38rem,calc(100%-2rem))] overflow-y-auto rounded-2xl border border-gray-200 bg-white p-0 text-gray-900 shadow-2xl backdrop:bg-gray-950/60 dark:border-gray-700 dark:bg-gray-900 dark:text-gray-100"
    aria-labelledby="node-editor-title"
    @click="closeOnBackdrop"
    @close="emit('close')"
  >
    <form @submit.prevent="submit">
      <div class="flex items-start justify-between gap-4 border-b border-gray-200 p-5 dark:border-gray-800 sm:p-6">
        <div>
          <p class="text-xs font-semibold uppercase tracking-[0.16em] text-indigo-600 dark:text-indigo-400">Pipeline node</p>
          <h2 id="node-editor-title" class="mt-1 text-xl font-semibold">{{ isEdit ? 'Reconfigure node' : 'Add a node' }}</h2>
          <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">
            {{ isEdit ? 'Update the node name, path, mode, or tags.' : 'Nodes extend the pipeline beyond the root and anchor mounts.' }}
          </p>
        </div>
        <button
          type="button"
          @click="close"
          class="rounded-lg border border-gray-300 px-2.5 py-1.5 text-sm font-medium hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:border-gray-700 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
          :aria-label="isEdit ? 'Close node editor' : 'Close add node'"
        >
          Close
        </button>
      </div>

      <div class="space-y-4 p-5 sm:p-6">
        <p
          v-if="store.mutationError"
          class="rounded-lg border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-900 dark:bg-red-950 dark:text-red-200"
          role="alert"
        >
          {{ isEdit ? 'Failed to save node:' : 'Failed to add node:' }} {{ store.mutationError }}
        </p>

        <label v-if="isEdit" class="block text-sm">
          <span class="text-gray-500 dark:text-gray-400">ID</span>
          <input
            :value="props.node?.id"
            type="text"
            disabled
            class="mt-1 w-full rounded-lg border border-gray-200 bg-gray-100 px-3 py-2 font-mono text-sm text-gray-500 dark:border-gray-800 dark:bg-gray-950 dark:text-gray-400"
          />
        </label>

        <label class="block text-sm">
          <span class="text-gray-500 dark:text-gray-400">Mode</span>
          <select
            v-model="form.mode"
            class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950"
          >
            <option value="stage">stage</option>
            <option value="input-variant">input-variant</option>
            <option value="output-variant">output-variant</option>
          </select>
        </label>

        <label class="block text-sm">
          <span class="text-gray-500 dark:text-gray-400">Name</span>
          <input
            v-model="form.name"
            type="text"
            required
            placeholder="Stage 1 (Warm Tier)"
            class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950"
          />
        </label>

        <label class="block text-sm">
          <span class="text-gray-500 dark:text-gray-400">Path</span>
          <input
            v-model="form.path"
            type="text"
            :placeholder="suggestedPath || '/opt/pipelinefs/…'"
            class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 font-mono text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950"
          />
          <span class="mt-1 block text-xs text-gray-400 dark:text-gray-500">
            {{ isEdit ? 'The filesystem path for this node.' : 'Leave empty to place the node under the suggested path.' }}
          </span>
        </label>

        <label class="block text-sm">
          <span class="text-gray-500 dark:text-gray-400">Tags (comma separated)</span>
          <input
            v-model="form.tags"
            type="text"
            placeholder="warm, tier-1"
            class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950"
          />
        </label>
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
          :disabled="store.mutating"
          class="rounded-lg bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
        >
          {{ store.mutating ? 'Saving…' : (isEdit ? 'Save node' : 'Add node') }}
        </button>
      </div>
    </form>
  </dialog>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref } from 'vue';
import { usePipelineStore } from '@/stores/pipeline';
import type { StageConfig } from '@/types/PipelineConfig';

const props = defineProps<{
  node?: StageConfig | null;
}>();

const emit = defineEmits<{
  close: [];
}>();

const store = usePipelineStore();
const dialog = ref<HTMLDialogElement | null>(null);
const isEdit = computed(() => !!props.node);

const form = reactive({
  mode: props.node?.mode ?? 'stage',
  name: props.node?.name ?? '',
  path: props.node?.path ?? '',
  tags: (props.node?.tags ?? []).join(', '),
});

const suggestedPath = computed(() => {
  const slug = slugify(form.name);
  return slug ? `/opt/pipelinefs/${slug}` : '';
});

onMounted(() => {
  store.mutationError = null;
  dialog.value?.showModal();
});

onBeforeUnmount(() => {
  if (dialog.value?.open) dialog.value.close();
});

async function submit() {
  if (!form.name.trim()) return;

  const tags = form.tags
    .split(',')
    .map((tag) => tag.trim())
    .filter(Boolean);

  if (props.node) {
    const saved = await store.updateNode({
      id: props.node.id,
      mode: form.mode.trim() || 'stage',
      name: form.name.trim(),
      path: form.path.trim() || props.node.path,
      tags,
    });
    if (saved) close();
    return;
  }

  const created = await store.createNode({
    mode: form.mode,
    name: form.name.trim(),
    path: form.path.trim() || suggestedPath.value || null,
    tags,
  });

  if (created) close();
}

function slugify(value: string): string {
  return value
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
}

function close() {
  if (dialog.value?.open) dialog.value.close();
}

function closeOnBackdrop(event: MouseEvent) {
  if (event.target === dialog.value) close();
}
</script>
