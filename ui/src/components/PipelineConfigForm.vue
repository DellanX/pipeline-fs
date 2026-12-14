<template>
  <div class="space-y-6">
    <div class="grid grid-cols-1 gap-4 xl:grid-cols-3">
      <section class="rounded-xl border border-gray-200 bg-gray-50 p-4 dark:border-gray-800 dark:bg-gray-950/40">
        <p class="text-xs font-semibold uppercase tracking-[0.14em] text-gray-500 dark:text-gray-400">Server</p>
        <label class="mt-3 block text-sm">
          <span class="text-gray-500 dark:text-gray-400">Port</span>
          <input
            :value="config.server.port ?? ''"
            type="number"
            min="1"
            max="65535"
            placeholder="default"
            class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 font-mono text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-900"
            @input="setPort($event)"
          />
        </label>
        <label class="mt-3 block text-sm">
          <span class="text-gray-500 dark:text-gray-400">CORS origins (comma separated)</span>
          <input
            :value="(config.server.corsOrigins ?? []).join(', ')"
            type="text"
            placeholder="http://localhost:3000"
            class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 font-mono text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-900"
            @input="setCorsOrigins($event)"
          />
          <span class="mt-1 block text-xs text-gray-400 dark:text-gray-500">
            Leave empty to use the built-in local development origins. Changes apply after restart.
          </span>
        </label>
      </section>

      <section class="rounded-xl border border-gray-200 bg-gray-50 p-4 dark:border-gray-800 dark:bg-gray-950/40">
        <p class="text-xs font-semibold uppercase tracking-[0.14em] text-gray-500 dark:text-gray-400">Root mount</p>
        <div class="mt-3 space-y-3">
          <label class="block text-sm">
            <span class="text-gray-500 dark:text-gray-400">Name</span>
            <input
              v-model="config.root.name"
              type="text"
              class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-900"
            />
          </label>
          <label class="block text-sm">
            <span class="text-gray-500 dark:text-gray-400">Path</span>
            <input
              v-model="config.root.path"
              type="text"
              class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 font-mono text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-900"
            />
          </label>
          <label class="block text-sm">
            <span class="text-gray-500 dark:text-gray-400">Tags (comma separated)</span>
            <input
              :value="config.root.tags.join(', ')"
              type="text"
              class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-900"
              @input="setTags(config.root, $event)"
            />
          </label>
        </div>
      </section>

      <section class="rounded-xl border border-gray-200 bg-gray-50 p-4 dark:border-gray-800 dark:bg-gray-950/40">
        <p class="text-xs font-semibold uppercase tracking-[0.14em] text-gray-500 dark:text-gray-400">Anchor mount</p>
        <div class="mt-3 space-y-3">
          <label class="block text-sm">
            <span class="text-gray-500 dark:text-gray-400">Name</span>
            <input
              v-model="config.anchor.name"
              type="text"
              class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-900"
            />
          </label>
          <label class="block text-sm">
            <span class="text-gray-500 dark:text-gray-400">Path</span>
            <input
              v-model="config.anchor.path"
              type="text"
              class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 font-mono text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-900"
            />
          </label>
          <label class="block text-sm">
            <span class="text-gray-500 dark:text-gray-400">Tags (comma separated)</span>
            <input
              :value="config.anchor.tags.join(', ')"
              type="text"
              class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-900"
              @input="setTags(config.anchor, $event)"
            />
          </label>
        </div>
      </section>
    </div>

    <section class="rounded-xl border border-gray-200 bg-white p-4 dark:border-gray-800 dark:bg-gray-900">
      <div class="mb-3">
        <h4 class="text-sm font-semibold text-gray-900 dark:text-gray-100">Anchor policy</h4>
        <p class="text-xs text-gray-500 dark:text-gray-400">
          Ingress policy between the root and anchor mounts.
        </p>
      </div>
      <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <PolicyListEditor
          label="Triggers"
          type-label="Trigger type"
          type-key="triggerType"
          :items="config.anchorPolicy.triggers"
        />
        <PolicyListEditor
          label="Conditions"
          type-label="Condition type"
          type-key="conditionType"
          :items="config.anchorPolicy.conditions"
        />
      </div>
    </section>

    <section>
      <div class="mb-3 flex flex-wrap items-center justify-between gap-3">
        <div>
          <h3 class="text-lg font-semibold">Nodes</h3>
          <p class="text-sm text-gray-500 dark:text-gray-400">Configured stage mounts.</p>
        </div>
        <button
          type="button"
          class="rounded-lg bg-indigo-600 px-3 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
          @click="addNode"
        >
          + Add node
        </button>
      </div>

      <div v-if="!config.nodes.length" class="rounded-xl border border-dashed border-gray-300 bg-gray-50 px-4 py-8 text-center text-sm text-gray-500 dark:border-gray-700 dark:bg-gray-950/30 dark:text-gray-400">
        No additional nodes configured.
      </div>

      <div v-else class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <article
          v-for="(node, index) in config.nodes"
          :key="node.id || index"
          class="rounded-xl border border-gray-200 bg-white p-4 shadow-sm dark:border-gray-800 dark:bg-gray-900"
        >
          <div class="mb-3 flex items-center justify-between gap-2">
            <p class="text-sm font-semibold text-gray-900 dark:text-gray-100">Node {{ index + 1 }}</p>
            <button
              type="button"
              class="rounded-lg border border-red-200 px-2.5 py-1.5 text-[11px] font-semibold text-red-700 hover:border-red-300 hover:bg-red-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-500 dark:border-red-900 dark:text-red-300 dark:hover:bg-red-950 dark:focus-visible:outline-red-400"
              @click="removeNode(index)"
            >
              Remove
            </button>
          </div>

          <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <label class="block text-sm">
              <span class="text-gray-500 dark:text-gray-400">ID</span>
              <input
                v-model="node.id"
                type="text"
                class="mt-1 w-full rounded-lg border border-gray-300 bg-gray-50 px-3 py-2 font-mono text-xs focus:border-indigo-500 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950 dark:focus:bg-gray-900"
              />
            </label>
            <label class="block text-sm">
              <span class="text-gray-500 dark:text-gray-400">Mode</span>
              <input
                v-model="node.mode"
                type="text"
                class="mt-1 w-full rounded-lg border border-gray-300 bg-gray-50 px-3 py-2 text-sm focus:border-indigo-500 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950 dark:focus:bg-gray-900"
              />
            </label>
            <label class="block text-sm">
              <span class="text-gray-500 dark:text-gray-400">Name</span>
              <input
                v-model="node.name"
                type="text"
                class="mt-1 w-full rounded-lg border border-gray-300 bg-gray-50 px-3 py-2 text-sm focus:border-indigo-500 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950 dark:focus:bg-gray-900"
              />
            </label>
            <label class="block text-sm">
              <span class="text-gray-500 dark:text-gray-400">Path</span>
              <input
                v-model="node.path"
                type="text"
                class="mt-1 w-full rounded-lg border border-gray-300 bg-gray-50 px-3 py-2 font-mono text-xs focus:border-indigo-500 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950 dark:focus:bg-gray-900"
              />
            </label>
            <label class="block text-sm sm:col-span-2">
              <span class="text-gray-500 dark:text-gray-400">Tags (comma separated)</span>
              <input
                :value="node.tags.join(', ')"
                type="text"
                class="mt-1 w-full rounded-lg border border-gray-300 bg-gray-50 px-3 py-2 text-sm focus:border-indigo-500 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950 dark:focus:bg-gray-900"
                @input="setTags(node, $event)"
              />
            </label>
          </div>
        </article>
      </div>
    </section>

    <section>
      <div class="mb-3 flex flex-wrap items-center justify-between gap-3">
        <div>
          <h3 class="text-lg font-semibold">Migrations / edges</h3>
          <p class="text-sm text-gray-500 dark:text-gray-400">Policies connecting pipeline nodes.</p>
        </div>
        <button
          type="button"
          class="rounded-lg bg-indigo-600 px-3 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
          @click="addEdge"
        >
          + Add edge
        </button>
      </div>

      <div v-if="!config.edges.length" class="rounded-xl border border-dashed border-gray-300 bg-gray-50 px-4 py-8 text-center text-sm text-gray-500 dark:border-gray-700 dark:bg-gray-950/30 dark:text-gray-400">
        No migration edges configured.
      </div>

      <div v-else class="space-y-4">
        <article
          v-for="(edge, index) in config.edges"
          :key="edge.id || index"
          class="rounded-xl border border-gray-200 bg-white p-4 shadow-sm dark:border-gray-800 dark:bg-gray-900"
        >
          <div class="mb-3 flex items-center justify-between gap-2">
            <p class="text-sm font-semibold text-gray-900 dark:text-gray-100">Edge {{ index + 1 }}</p>
            <button
              type="button"
              class="rounded-lg border border-red-200 px-2.5 py-1.5 text-[11px] font-semibold text-red-700 hover:border-red-300 hover:bg-red-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-500 dark:border-red-900 dark:text-red-300 dark:hover:bg-red-950 dark:focus-visible:outline-red-400"
              @click="removeEdge(index)"
            >
              Remove
            </button>
          </div>

          <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
            <label class="block text-sm">
              <span class="text-gray-500 dark:text-gray-400">ID</span>
              <input
                v-model="edge.id"
                type="text"
                class="mt-1 w-full rounded-lg border border-gray-300 bg-gray-50 px-3 py-2 font-mono text-xs focus:border-indigo-500 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950 dark:focus:bg-gray-900"
              />
            </label>
            <label class="block text-sm">
              <span class="text-gray-500 dark:text-gray-400">Source</span>
              <select
                v-model="edge.source"
                class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950 dark:focus:bg-gray-900"
              >
                <option v-for="stage in stageOptionsForEdge(edge)" :key="`source-${stage.value}`" :value="stage.value">
                  {{ stage.label }}
                </option>
              </select>
            </label>
            <label class="block text-sm">
              <span class="text-gray-500 dark:text-gray-400">Destination</span>
              <select
                v-model="edge.destination"
                required
                class="mt-1 w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 dark:border-gray-700 dark:bg-gray-950 dark:focus:bg-gray-900"
              >
                <option v-for="stage in stageOptionsForEdge(edge)" :key="`destination-${stage.value}`" :value="stage.value">
                  {{ stage.label }}
                </option>
              </select>
            </label>
          </div>

          <div class="mt-4 grid grid-cols-1 gap-4 lg:grid-cols-3">
            <PolicyListEditor
              label="Triggers"
              type-label="Trigger type"
              type-key="triggerType"
              :items="edge.triggers"
            />
            <PolicyListEditor
              label="Conditions"
              type-label="Condition type"
              type-key="conditionType"
              :items="edge.conditions"
            />
            <PolicyListEditor
              label="Actions"
              type-label="Action type"
              type-key="actionType"
              :items="edge.actions"
            />
          </div>
        </article>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import PolicyListEditor from '@/components/PolicyListEditor.vue';
import type { MigrationConfig, MountConfig, PipelineConfig } from '@/types/PipelineConfig';

const config = defineModel<PipelineConfig>({ required: true });

const baseStageOptions = computed(() => {
  const options = [
    { value: 'root', label: `${config.value.root.name || 'root'} (root)` },
    { value: 'anchor', label: `${config.value.anchor.name || 'anchor'} (anchor)` },
  ];

  for (const node of config.value.nodes) {
    if (node.id) {
      options.push({
        value: node.id,
        label: `${node.name || node.id} (${node.id})`,
      });
    }
  }

  return options;
});

function stageOptionsForEdge(edge: MigrationConfig) {
  const options = [...baseStageOptions.value];
  const values = new Set(options.map((opt) => opt.value));

  if (edge.source && !values.has(edge.source)) {
    options.push({ value: edge.source, label: `${edge.source} (current source)` });
    values.add(edge.source);
  }

  if (edge.destination && !values.has(edge.destination)) {
    options.push({ value: edge.destination, label: `${edge.destination} (current destination)` });
    values.add(edge.destination);
  }

  return options;
}

function setPort(event: Event) {
  const raw = (event.target as HTMLInputElement).value.trim();
  if (raw === '') {
    config.value.server.port = null;
    return;
  }

  const port = Number(raw);
  config.value.server.port = Number.isFinite(port) ? port : null;
}

function setCorsOrigins(event: Event) {
  const origins = (event.target as HTMLInputElement).value
    .split(',')
    .map((origin) => origin.trim())
    .filter(Boolean);

  // An empty list falls back to the server's built-in development origins.
  config.value.server.corsOrigins = origins.length > 0 ? origins : null;
}

function setTags(target: MountConfig, event: Event) {
  target.tags = (event.target as HTMLInputElement).value
    .split(',')
    .map((tag) => tag.trim())
    .filter(Boolean);
}

function addNode() {
  const id = createId('stage');
  config.value.nodes.push({
    id,
    mode: 'stage',
    name: id,
    path: `/opt/pipelinefs/${id}`,
    tags: [],
  });
}

function removeNode(index: number) {
  config.value.nodes.splice(index, 1);
}

function addEdge() {
  const id = createId('migration');
  config.value.edges.push({
    id,
    source: 'root',
    destination: 'anchor',
    triggers: [],
    conditions: [],
    actions: [],
  });
}

function removeEdge(index: number) {
  config.value.edges.splice(index, 1);
}

function createId(prefix: string): string {
  if (typeof crypto !== 'undefined' && 'randomUUID' in crypto) {
    return `${prefix}-${crypto.randomUUID()}`;
  }
  return `${prefix}-${Date.now()}`;
}
</script>
