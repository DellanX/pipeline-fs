<template>
  <section class="overflow-hidden rounded-2xl border border-gray-200 bg-white shadow-sm dark:border-gray-800 dark:bg-gray-900">
    <header class="border-b border-gray-200 px-6 py-5 dark:border-gray-800">
      <div class="flex flex-wrap items-start justify-between gap-4">
        <div>
          <p class="text-sm font-semibold uppercase tracking-[0.16em] text-indigo-600 dark:text-indigo-400">Pipeline</p>
          <h2 class="mt-1 text-2xl font-semibold">Configuration</h2>
          <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">
            View and edit the pipeline configuration reported by the service.
          </p>
        </div>
        <div class="flex flex-wrap gap-2">
          <button
            type="button"
            @click="loadAll()"
            :disabled="configLoading || saving || (isEditing && !alwaysEditing)"
            class="rounded-lg border border-gray-300 px-3 py-2 text-sm font-medium hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:border-gray-700 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
          >
            {{ configLoading ? 'Refreshing…' : 'Reload' }}
          </button>

          <template v-if="isEditing">
            <button
              type="button"
              @click="discardChanges"
              :disabled="saving"
              class="rounded-lg border border-gray-300 px-3 py-2 text-sm font-medium hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:border-gray-700 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
            >
              {{ alwaysEditing ? 'Reset' : 'Discard' }}
            </button>
            <button
              type="button"
              @click="saveConfiguration"
              :disabled="saving || !isModified"
              class="rounded-lg bg-indigo-600 px-3 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
            >
              {{ saving ? 'Saving…' : 'Save configuration' }}
            </button>
          </template>
          <button
            v-else
            type="button"
            @click="startEditing"
            :disabled="!config"
            class="rounded-lg bg-indigo-600 px-3 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
          >
            Edit configuration
          </button>
        </div>
      </div>
    </header>

    <div class="p-6">
      <div v-if="configLoading && !config" class="py-10 text-center text-gray-500 dark:text-gray-400">
        Loading configuration…
      </div>

      <div
        v-else-if="configError"
        class="rounded-lg border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-900 dark:bg-red-950 dark:text-red-200"
        role="alert"
      >
        Failed to load configuration: {{ formatError(configError) }}
      </div>

      <template v-else-if="config">
        <div
          v-if="saveError"
          class="mb-5 rounded-lg border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-900 dark:bg-red-950 dark:text-red-200"
          role="alert"
        >
          Failed to save configuration: {{ formatError(saveError) }}
        </div>

        <PipelineConfigForm v-if="isEditing && draft" v-model="draft" />

        <template v-else>
        <div class="mb-5 grid grid-cols-1 gap-4 lg:grid-cols-2">
          <DiskUsageCard />
          <ServiceStorageCard />
        </div>

        <IODirectoryCard :config="config" />

        <p
          v-if="stagesError"
          class="mt-3 rounded-lg border border-amber-300 bg-amber-50 px-4 py-3 text-sm text-amber-900 dark:border-amber-900 dark:bg-amber-950 dark:text-amber-200"
          role="status"
        >
          Could not refresh storage details: {{ formatError(stagesError) }}
        </p>

        <div class="mt-6 grid grid-cols-1 gap-4 xl:grid-cols-3">
          <section class="rounded-xl border border-gray-200 bg-gray-50 p-4 dark:border-gray-800 dark:bg-gray-950/40">
            <p class="text-xs font-semibold uppercase tracking-[0.14em] text-gray-500 dark:text-gray-400">Server</p>
            <dl class="mt-3 space-y-2 text-sm">
              <div class="flex items-center justify-between gap-3">
                <dt class="text-gray-500 dark:text-gray-400">Port</dt>
                <dd class="font-mono text-gray-900 dark:text-gray-100">{{ config.server.port ?? 'default' }}</dd>
              </div>
            </dl>
          </section>

          <section class="rounded-xl border border-gray-200 bg-gray-50 p-4 dark:border-gray-800 dark:bg-gray-950/40">
            <p class="text-xs font-semibold uppercase tracking-[0.14em] text-gray-500 dark:text-gray-400">Root mount</p>
            <div class="mt-3 space-y-1">
              <p class="font-medium text-gray-900 dark:text-gray-100">{{ config.root.name || 'root' }}</p>
              <p class="break-all font-mono text-xs text-gray-500 dark:text-gray-400">{{ config.root.path }}</p>
              <div class="mt-2 flex flex-wrap gap-1.5">
                <span
                  v-for="tag in config.root.tags"
                  :key="`root-${tag}`"
                  class="rounded-full bg-gray-200 px-2 py-0.5 text-[11px] text-gray-700 dark:bg-gray-800 dark:text-gray-300"
                >
                  {{ tag }}
                </span>
                <span v-if="!config.root.tags.length" class="text-xs text-gray-400 dark:text-gray-500">No tags</span>
              </div>
            </div>
          </section>

          <section class="rounded-xl border border-gray-200 bg-gray-50 p-4 dark:border-gray-800 dark:bg-gray-950/40">
            <p class="text-xs font-semibold uppercase tracking-[0.14em] text-gray-500 dark:text-gray-400">Anchor mount</p>
            <div class="mt-3 space-y-1">
              <p class="font-medium text-gray-900 dark:text-gray-100">{{ config.anchor.name || 'anchor' }}</p>
              <p class="break-all font-mono text-xs text-gray-500 dark:text-gray-400">{{ config.anchor.path }}</p>
              <div class="mt-2 flex flex-wrap gap-1.5">
                <span
                  v-for="tag in config.anchor.tags"
                  :key="`anchor-${tag}`"
                  class="rounded-full bg-gray-200 px-2 py-0.5 text-[11px] text-gray-700 dark:bg-gray-800 dark:text-gray-300"
                >
                  {{ tag }}
                </span>
                <span v-if="!config.anchor.tags.length" class="text-xs text-gray-400 dark:text-gray-500">No tags</span>
              </div>
            </div>
          </section>
        </div>

        <section class="mt-6 rounded-2xl border border-indigo-100 bg-gradient-to-b from-indigo-50/70 to-white p-4 sm:p-6 dark:border-indigo-950 dark:from-indigo-950/30 dark:to-gray-900">
          <div class="mb-4 flex flex-wrap items-center justify-between gap-3">
            <div>
              <p class="text-xs font-semibold uppercase tracking-[0.16em] text-indigo-600 dark:text-indigo-400">Pipeline flow</p>
              <h3 class="mt-1 text-lg font-semibold">Nodes & migrations</h3>
              <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">
                Core mounts are always present. Nodes and edges below reflect the configured pipeline.
              </p>
            </div>
            <div class="flex flex-wrap gap-2 text-xs">
              <span class="rounded-full border border-indigo-200 bg-white px-3 py-1 font-semibold text-indigo-700 dark:border-indigo-900 dark:bg-gray-900 dark:text-indigo-300">
                {{ config.nodes.length }} {{ config.nodes.length === 1 ? 'node' : 'nodes' }}
              </span>
              <span class="rounded-full border border-indigo-200 bg-white px-3 py-1 font-semibold text-indigo-700 dark:border-indigo-900 dark:bg-gray-900 dark:text-indigo-300">
                {{ config.edges.length }} {{ config.edges.length === 1 ? 'edge' : 'edges' }}
              </span>
            </div>
          </div>

          <div class="grid grid-cols-1 gap-3 lg:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] lg:items-center">
            <article class="rounded-xl border border-emerald-200 bg-white p-4 shadow-sm dark:border-emerald-900 dark:bg-gray-900">
              <div class="flex items-start gap-3">
                <span class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-emerald-100 font-semibold text-emerald-700 dark:bg-emerald-950 dark:text-emerald-300">R</span>
                <div class="min-w-0">
                  <div class="flex flex-wrap items-center gap-2">
                    <h4 class="font-semibold text-gray-900 dark:text-gray-100">{{ config.root.name || 'Root' }}</h4>
                    <span class="rounded-full bg-emerald-50 px-2 py-0.5 text-[11px] font-semibold uppercase tracking-wide text-emerald-700 dark:bg-emerald-950 dark:text-emerald-300">root</span>
                  </div>
                  <p class="mt-1 break-all font-mono text-xs text-gray-500 dark:text-gray-400">{{ config.root.path }}</p>
                </div>
              </div>
            </article>

            <div class="hidden justify-center lg:flex" aria-hidden="true">
              <div class="flex items-center gap-2 text-indigo-400 dark:text-indigo-500">
                <span class="h-px w-8 bg-current"></span>
                <span class="text-lg">→</span>
                <span class="h-px w-8 bg-current"></span>
              </div>
            </div>
            <div class="flex justify-center text-indigo-400 dark:text-indigo-500 lg:hidden" aria-hidden="true">↓</div>

            <article class="rounded-xl border border-sky-200 bg-white p-4 shadow-sm dark:border-sky-900 dark:bg-gray-900">
              <div class="flex items-start gap-3">
                <span class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-sky-100 font-semibold text-sky-700 dark:bg-sky-950 dark:text-sky-300">A</span>
                <div class="min-w-0">
                  <div class="flex flex-wrap items-center gap-2">
                    <h4 class="font-semibold text-gray-900 dark:text-gray-100">{{ config.anchor.name || 'Anchor' }}</h4>
                    <span class="rounded-full bg-sky-50 px-2 py-0.5 text-[11px] font-semibold uppercase tracking-wide text-sky-700 dark:bg-sky-950 dark:text-sky-300">anchor</span>
                  </div>
                  <p class="mt-1 break-all font-mono text-xs text-gray-500 dark:text-gray-400">{{ config.anchor.path }}</p>
                </div>
              </div>
            </article>
          </div>

          <div class="mt-4 rounded-xl border border-gray-200 bg-white/80 p-4 dark:border-gray-800 dark:bg-gray-900/70">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <h4 class="text-sm font-semibold text-gray-900 dark:text-gray-100">Anchor policy</h4>
              <span class="text-xs text-gray-500 dark:text-gray-400">
                {{ config.anchorPolicy.triggers.length }} triggers · {{ config.anchorPolicy.conditions.length }} conditions
              </span>
            </div>
            <div class="mt-3 grid grid-cols-1 gap-3 md:grid-cols-2">
              <div>
                <p class="mb-2 text-xs font-medium uppercase tracking-wide text-gray-500 dark:text-gray-400">Triggers</p>
                <ul v-if="config.anchorPolicy.triggers.length" class="space-y-2">
                  <li
                    v-for="(trigger, index) in config.anchorPolicy.triggers"
                    :key="`trigger-${index}`"
                    class="rounded-lg border border-gray-200 bg-gray-50 px-3 py-2 dark:border-gray-800 dark:bg-gray-950"
                  >
                    <p class="font-mono text-xs text-gray-800 dark:text-gray-200">{{ trigger.triggerType || 'unspecified' }}</p>
                    <p class="mt-1 break-all font-mono text-[11px] text-gray-500 dark:text-gray-400">{{ formatParams(trigger.parameters) }}</p>
                  </li>
                </ul>
                <p v-else class="text-sm text-gray-500 dark:text-gray-400">No triggers configured.</p>
              </div>
              <div>
                <p class="mb-2 text-xs font-medium uppercase tracking-wide text-gray-500 dark:text-gray-400">Conditions</p>
                <ul v-if="config.anchorPolicy.conditions.length" class="space-y-2">
                  <li
                    v-for="(condition, index) in config.anchorPolicy.conditions"
                    :key="`condition-${index}`"
                    class="rounded-lg border border-gray-200 bg-gray-50 px-3 py-2 dark:border-gray-800 dark:bg-gray-950"
                  >
                    <p class="font-mono text-xs text-gray-800 dark:text-gray-200">{{ condition.conditionType || 'unspecified' }}</p>
                    <p class="mt-1 break-all font-mono text-[11px] text-gray-500 dark:text-gray-400">{{ formatParams(condition.parameters) }}</p>
                  </li>
                </ul>
                <p v-else class="text-sm text-gray-500 dark:text-gray-400">No conditions configured.</p>
              </div>
            </div>
          </div>
        </section>

        <section class="mt-6">
          <div class="mb-3 flex flex-wrap items-center justify-between gap-3">
            <div>
              <h3 class="text-lg font-semibold">Nodes</h3>
              <span class="text-sm text-gray-500 dark:text-gray-400">Additional configured mounts</span>
            </div>
            <button
              type="button"
              class="rounded-lg bg-indigo-600 px-3 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
              :disabled="store.mutating"
              @click="showNodeEditor = true"
            >
              + Add node
            </button>
          </div>

          <div v-if="!config.nodes.length" class="rounded-xl border border-dashed border-gray-300 bg-gray-50 px-4 py-8 text-center text-sm text-gray-500 dark:border-gray-700 dark:bg-gray-950/30 dark:text-gray-400">
            No additional nodes configured.
          </div>

          <div v-else class="grid grid-cols-1 gap-4 md:grid-cols-2">
            <article
              v-for="node in config.nodes"
              :key="node.id"
              class="rounded-xl border border-gray-200 bg-white p-4 shadow-sm dark:border-gray-800 dark:bg-gray-900"
            >
              <div class="flex items-start justify-between gap-3">
                <div class="min-w-0">
                  <div class="flex flex-wrap items-center gap-2">
                    <h4 class="font-semibold text-gray-900 dark:text-gray-100">{{ node.name || node.id }}</h4>
                    <span class="rounded-full bg-indigo-50 px-2 py-0.5 text-[11px] font-semibold uppercase tracking-wide text-indigo-700 dark:bg-indigo-950 dark:text-indigo-300">
                      {{ node.mode || 'node' }}
                    </span>
                  </div>
                  <p class="mt-1 font-mono text-xs text-gray-400 dark:text-gray-500">{{ node.id }}</p>
                </div>
              </div>

              <p class="mt-3 break-all rounded-lg bg-gray-50 px-3 py-2 font-mono text-xs text-gray-600 dark:bg-gray-950 dark:text-gray-300">
                {{ node.path }}
              </p>

              <div class="mt-3 flex flex-wrap gap-1.5">
                <span
                  v-for="tag in node.tags"
                  :key="`${node.id}-${tag}`"
                  class="rounded-full bg-gray-100 px-2 py-0.5 text-[11px] text-gray-700 dark:bg-gray-800 dark:text-gray-300"
                >
                  {{ tag }}
                </span>
                <span v-if="!node.tags.length" class="text-xs text-gray-400 dark:text-gray-500">No tags</span>
              </div>
            </article>
          </div>
        </section>

        <section class="mt-6">
          <div class="mb-3 flex items-center justify-between gap-3">
            <h3 class="text-lg font-semibold">Migrations / edges</h3>
            <span class="text-sm text-gray-500 dark:text-gray-400">Configured policy edges</span>
          </div>

          <div v-if="!config.edges.length" class="rounded-xl border border-dashed border-gray-300 bg-gray-50 px-4 py-8 text-center text-sm text-gray-500 dark:border-gray-700 dark:bg-gray-950/30 dark:text-gray-400">
            No migration edges configured.
          </div>

          <div v-else class="space-y-4">
            <article
              v-for="edge in config.edges"
              :key="edge.id"
              class="rounded-xl border border-gray-200 bg-white p-4 shadow-sm dark:border-gray-800 dark:bg-gray-900"
            >
              <div class="flex flex-wrap items-start justify-between gap-3">
                <div>
                  <div class="flex flex-wrap items-center gap-2">
                    <h4 class="font-semibold text-gray-900 dark:text-gray-100">{{ edge.id }}</h4>
                    <span class="rounded-full bg-gray-100 px-2 py-0.5 text-[11px] font-medium text-gray-700 dark:bg-gray-800 dark:text-gray-300">
                      {{ edge.source }}
                    </span>
                    <span class="text-gray-400" aria-hidden="true">→</span>
                    <span class="rounded-full bg-indigo-50 px-2 py-0.5 text-[11px] font-medium text-indigo-700 dark:bg-indigo-950 dark:text-indigo-300">
                      {{ edge.destination || 'no destination' }}
                    </span>
                  </div>
                  <p class="mt-1 text-xs text-gray-500 dark:text-gray-400">
                    {{ edge.triggers.length }} triggers · {{ edge.conditions.length }} conditions · {{ edge.actions.length }} actions
                  </p>
                </div>
                <button
                  type="button"
                  class="rounded-lg border border-gray-300 px-3 py-1.5 text-xs font-semibold text-gray-700 hover:border-indigo-400 hover:bg-indigo-50 hover:text-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:border-gray-700 dark:text-gray-300 dark:hover:border-indigo-700 dark:hover:bg-indigo-950 dark:hover:text-indigo-300 dark:focus-visible:outline-indigo-400"
                  :disabled="store.mutating"
                  @click="editingEdge = edge"
                >
                  Reconfigure
                </button>
              </div>

              <div class="mt-4 grid grid-cols-1 gap-3 lg:grid-cols-3">
                <div>
                  <p class="mb-2 text-xs font-medium uppercase tracking-wide text-gray-500 dark:text-gray-400">Triggers</p>
                  <ul v-if="edge.triggers.length" class="space-y-2">
                    <li v-for="(trigger, index) in edge.triggers" :key="`${edge.id}-t-${index}`" class="rounded-lg border border-gray-200 bg-gray-50 px-3 py-2 dark:border-gray-800 dark:bg-gray-950">
                      <p class="font-mono text-xs text-gray-800 dark:text-gray-200">{{ trigger.triggerType || 'unspecified' }}</p>
                      <p class="mt-1 break-all font-mono text-[11px] text-gray-500 dark:text-gray-400">{{ formatParams(trigger.parameters) }}</p>
                    </li>
                  </ul>
                  <p v-else class="text-sm text-gray-500 dark:text-gray-400">None</p>
                </div>

                <div>
                  <p class="mb-2 text-xs font-medium uppercase tracking-wide text-gray-500 dark:text-gray-400">Conditions</p>
                  <ul v-if="edge.conditions.length" class="space-y-2">
                    <li v-for="(condition, index) in edge.conditions" :key="`${edge.id}-c-${index}`" class="rounded-lg border border-gray-200 bg-gray-50 px-3 py-2 dark:border-gray-800 dark:bg-gray-950">
                      <p class="font-mono text-xs text-gray-800 dark:text-gray-200">{{ condition.conditionType || 'unspecified' }}</p>
                      <p class="mt-1 break-all font-mono text-[11px] text-gray-500 dark:text-gray-400">{{ formatParams(condition.parameters) }}</p>
                    </li>
                  </ul>
                  <p v-else class="text-sm text-gray-500 dark:text-gray-400">None</p>
                </div>

                <div>
                  <p class="mb-2 text-xs font-medium uppercase tracking-wide text-gray-500 dark:text-gray-400">Actions</p>
                  <ul v-if="edge.actions.length" class="space-y-2">
                    <li v-for="(action, index) in edge.actions" :key="`${edge.id}-a-${index}`" class="rounded-lg border border-gray-200 bg-gray-50 px-3 py-2 dark:border-gray-800 dark:bg-gray-950">
                      <p class="font-mono text-xs text-gray-800 dark:text-gray-200">{{ action.actionType || 'unspecified' }}</p>
                      <p class="mt-1 break-all font-mono text-[11px] text-gray-500 dark:text-gray-400">{{ formatParams(action.parameters) }}</p>
                    </li>
                  </ul>
                  <p v-else class="text-sm text-gray-500 dark:text-gray-400">None</p>
                </div>
              </div>
            </article>
          </div>
        </section>

        <details class="mt-6 rounded-xl border border-gray-200 dark:border-gray-800">
          <summary class="cursor-pointer list-none rounded-xl px-4 py-3 text-sm font-medium text-gray-700 hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:text-gray-200 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400">
            Raw configuration (JSON)
          </summary>
          <div class="border-t border-gray-200 p-4 dark:border-gray-800">
            <pre class="overflow-x-auto rounded-lg bg-gray-950 p-4 text-xs leading-relaxed text-gray-100">{{ JSON.stringify(config, null, 2) }}</pre>
          </div>
        </details>

        <NodeEditorModal v-if="showNodeEditor" @close="showNodeEditor = false" />
        <EdgeEditorModal
          v-if="editingEdge"
          :edge="editingEdge"
          :stages="stageOptions"
          @close="editingEdge = null"
        />
        </template>
      </template>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { storeToRefs } from 'pinia';
import DiskUsageCard from '@/components/DiskUsageCard.vue';
import EdgeEditorModal from '@/components/EdgeEditorModal.vue';
import IODirectoryCard from '@/components/IODirectoryCard.vue';
import NodeEditorModal from '@/components/NodeEditorModal.vue';
import PipelineConfigForm from '@/components/PipelineConfigForm.vue';
import ServiceStorageCard from '@/components/ServiceStorageCard.vue';
import { usePipelineStore } from '@/stores/pipeline';
import type {
  MigrationConfig,
  PipelineConfig,
  PipelineConfigInput,
} from '@/types/PipelineConfig';

const props = withDefaults(
  defineProps<{
    /** Keep the editable form open instead of requiring an Edit click. */
    alwaysEditing?: boolean;
  }>(),
  { alwaysEditing: false },
);

const store = usePipelineStore();
const { config, configLoading, configError, stagesError, saving, saveError } = storeToRefs(store);

const editing = ref(false);
const isEditing = computed(() => props.alwaysEditing || editing.value);
const draft = ref<PipelineConfig | null>(null);
const showNodeEditor = ref(false);
const editingEdge = ref<MigrationConfig | null>(null);

/** Stages an edge can connect: root, anchor, and every configured node. */
const stageOptions = computed(() => {
  if (!config.value) return [];

  const { root, anchor, nodes } = config.value;

  return [
    { value: 'root', label: `${root.name || 'root'} (root)` },
    { value: 'anchor', label: `${anchor.name || 'anchor'} (anchor)` },
    ...nodes.map((node) => ({
      value: node.id,
      label: `${node.name || node.id} (${node.mode || 'node'})`,
    })),
  ];
});

/** True when the draft differs from the last loaded server configuration. */
const isModified = computed(() => {
  if (!draft.value || !config.value) return false;
  return JSON.stringify(draft.value) !== JSON.stringify(config.value);
});

// In always-editing mode the form is populated as soon as config arrives.
// A background refetch only replaces the draft when it has no unsaved edits.
watch(
  config,
  (value) => {
    if (!props.alwaysEditing || !value) return;
    if (!draft.value || !isModified.value) {
      draft.value = cloneConfig(value);
    }
  },
  { immediate: true },
);

function formatParams(value: unknown): string {
  if (value == null) return 'no parameters';
  if (typeof value === 'string') return value;
  try {
    const json = JSON.stringify(value);
    return json ?? String(value);
  } catch {
    return String(value);
  }
}

function formatError(error: unknown): string {
  if (error instanceof Error) return error.message;
  if (typeof error === 'string') return error;
  try {
    return JSON.stringify(error);
  } catch {
    return 'Unknown error';
  }
}

async function loadAll() {
  await Promise.allSettled([store.loadConfig(), store.loadStages()]);

  // Reloading is user-initiated, so it is safe to replace the always-open
  // draft with the freshly loaded configuration.
  if (props.alwaysEditing && config.value) {
    saveError.value = null;
    draft.value = cloneConfig(config.value);
  }
}

function startEditing() {
  if (!config.value) return;
  saveError.value = null;
  draft.value = cloneConfig(config.value);
  editing.value = true;
}

function discardChanges() {
  saveError.value = null;

  if (props.alwaysEditing) {
    draft.value = config.value ? cloneConfig(config.value) : null;
    return;
  }

  draft.value = null;
  editing.value = false;
}

async function saveConfiguration() {
  if (!draft.value) return;

  const saved = await store.saveConfig(toInput(draft.value));
  if (!saved) return;

  if (props.alwaysEditing) {
    draft.value = cloneConfig(saved);
  } else {
    editing.value = false;
    draft.value = null;
  }
}

/** Deep-clone the config so edits never mutate the cached query data. */
function cloneConfig(value: PipelineConfig): PipelineConfig {
  return JSON.parse(JSON.stringify(value)) as PipelineConfig;
}

/**
 * The draft is a reactive clone; serialize it so the mutation receives a plain
 * `PipelineConfigInput` and no Vue proxies leak into the GraphQL request.
 */
function toInput(value: PipelineConfig): PipelineConfigInput {
  return cloneConfig(value) as PipelineConfigInput;
}

onMounted(() => {
  void loadAll();
});
</script>
