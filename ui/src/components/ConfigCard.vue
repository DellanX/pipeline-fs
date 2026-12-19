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
                Reconfigure the root→anchor ingress policy, add/insert/remove nodes, and manage migration edges.
              </p>
            </div>
            <div class="flex flex-wrap items-center gap-2 text-xs">
              <span class="rounded-full border border-indigo-200 bg-white px-3 py-1 font-semibold text-indigo-700 dark:border-indigo-900 dark:bg-gray-900 dark:text-indigo-300">
                {{ config.nodes.length }} {{ config.nodes.length === 1 ? 'node' : 'nodes' }}
              </span>
              <span class="rounded-full border border-indigo-200 bg-white px-3 py-1 font-semibold text-indigo-700 dark:border-indigo-900 dark:bg-gray-900 dark:text-indigo-300">
                {{ config.edges.length }} {{ config.edges.length === 1 ? 'edge' : 'edges' }}
              </span>
              <button
                type="button"
                class="rounded-lg bg-indigo-600 px-3 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
                :disabled="store.mutating || saving"
                @click="addNodeAtEnd"
              >
                + Add node at end
              </button>
            </div>
          </div>

          <p
            v-if="mutationError"
            class="mb-4 rounded-lg border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-900 dark:bg-red-950 dark:text-red-200"
            role="alert"
          >
            {{ formatError(mutationError) }}
          </p>
          <p
            v-if="migrationMessage"
            class="mb-4 rounded-lg border border-emerald-300 bg-emerald-50 px-4 py-3 text-sm text-emerald-900 dark:border-emerald-900 dark:bg-emerald-950 dark:text-emerald-200"
            role="status"
          >
            {{ migrationMessage }}
          </p>

          <div class="space-y-3">
            <!-- Root -->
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

            <!-- Fixed root -> anchor edge (anchor policy) -->
            <div class="rounded-xl border border-dashed border-indigo-300 bg-white/80 p-3 dark:border-indigo-800 dark:bg-gray-900/70">
              <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <div class="flex min-w-0 items-center gap-3">
                  <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-indigo-100 text-indigo-700 dark:bg-indigo-950 dark:text-indigo-300" aria-hidden="true">
                    <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8"><path stroke-linecap="round" stroke-linejoin="round" d="M12 5v14m-5-5 5 5 5-5" /></svg>
                  </span>
                  <div class="min-w-0">
                    <p class="text-xs font-semibold uppercase tracking-wide text-indigo-700 dark:text-indigo-300">Fixed ingress edge (root → anchor)</p>
                    <p class="mt-0.5 text-xs text-gray-500 dark:text-gray-400">
                      {{ config.anchorPolicy.triggers.length }} triggers · {{ config.anchorPolicy.conditions.length }} conditions
                    </p>
                    <p class="mt-1 text-[11px] text-gray-400 dark:text-gray-500">
                      Triggers: {{ summarizePolicyItems(config.anchorPolicy.triggers, 'triggerType') }} · Conditions: {{ summarizePolicyItems(config.anchorPolicy.conditions, 'conditionType') }}
                    </p>
                  </div>
                </div>
                <div class="flex shrink-0 items-center gap-2">
                  <button
                    type="button"
                    class="rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-500 disabled:opacity-50 dark:bg-emerald-500 dark:hover:bg-emerald-600 dark:focus-visible:outline-emerald-400"
                    :disabled="store.mutating || saving"
                    @click="runEdgeMigration('root->anchor', 'Root', config.anchor.name || 'Anchor')"
                    :title="'Copy contents from Root to Anchor, then empty Root (skips files changed during copy)'"
                  >
                    Run now
                  </button>
                  <button
                    type="button"
                    class="rounded-lg border border-gray-300 px-3 py-1.5 text-xs font-semibold text-gray-700 hover:border-indigo-400 hover:bg-indigo-50 hover:text-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:border-gray-700 dark:text-gray-300 dark:hover:border-indigo-700 dark:hover:bg-indigo-950 dark:hover:text-indigo-300 dark:focus-visible:outline-indigo-400"
                    :disabled="store.mutating || saving"
                    @click="showAnchorPolicyEditor = true"
                  >
                    Reconfigure
                  </button>
                </div>
              </div>
            </div>

            <!-- Anchor -->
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

            <!-- Chain after anchor -->
            <template v-for="(segment, idx) in chainSegments" :key="segment.node.id">
              <div class="rounded-xl border border-dashed border-gray-300 bg-white/80 p-3 dark:border-gray-700 dark:bg-gray-900/70">
                <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                  <div class="flex min-w-0 items-center gap-3">
                    <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-gray-100 text-gray-600 dark:bg-gray-800 dark:text-gray-300" aria-hidden="true">
                      <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8"><path stroke-linecap="round" stroke-linejoin="round" d="M12 5v14m-5-5 5 5 5-5" /></svg>
                    </span>
                    <div class="min-w-0">
                      <p class="text-xs font-semibold uppercase tracking-wide text-gray-700 dark:text-gray-300">
                        {{ segment.edge ? 'Migration edge' : 'Missing edge' }}
                      </p>
                      <p class="truncate text-sm text-gray-600 dark:text-gray-300">
                        {{ segment.sourceLabel }} <span class="px-1 text-gray-400" aria-hidden="true">→</span> {{ segment.node.name || segment.node.id }}
                      </p>
                      <p class="mt-0.5 text-xs text-gray-500 dark:text-gray-400">
                        <template v-if="segment.edge">
                          {{ segment.edge.triggers.length }} triggers · {{ segment.edge.conditions.length }} conditions · {{ (segment.edge.preActions?.length||0) + (segment.edge.postActions?.length||segment.edge.actions?.length||0) }} actions · {{ segment.edge.transfer?.mode || 'move' }}/{{ segment.edge.transfer?.strategy || 'direct' }}
                        </template>
                        <template v-else>
                          No edge found for this link. You can create one by reconfiguring.
                        </template>
                      </p>
                    </div>
                  </div>
                  <div class="flex shrink-0 flex-wrap items-center gap-2">
                    <button
                      v-if="segment.edge"
                      type="button"
                      class="rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-500 disabled:opacity-50 dark:bg-emerald-500 dark:hover:bg-emerald-600 dark:focus-visible:outline-emerald-400"
                      :disabled="store.mutating || saving"
                      @click="runEdgeMigration(segment.edge.id, segment.sourceLabel, segment.node.name || segment.node.id)"
                      :title="`Copy contents from ${segment.sourceLabel} to ${segment.node.name || segment.node.id}, verify, then empty source`"
                    >
                      Run now
                    </button>
                    <button
                      v-if="segment.edge"
                      type="button"
                      class="rounded-lg border border-gray-300 px-3 py-1.5 text-xs font-semibold text-gray-700 hover:border-indigo-400 hover:bg-indigo-50 hover:text-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:border-gray-700 dark:text-gray-300 dark:hover:border-indigo-700 dark:hover:bg-indigo-950 dark:hover:text-indigo-300 dark:focus-visible:outline-indigo-400"
                      :disabled="store.mutating || saving"
                      @click="editingEdge = segment.edge"
                    >
                      Reconfigure
                    </button>
                    <button
                      v-else
                      type="button"
                      class="rounded-lg border border-amber-300 px-3 py-1.5 text-xs font-semibold text-amber-800 hover:bg-amber-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-500 disabled:opacity-50 dark:border-amber-800 dark:text-amber-300 dark:hover:bg-amber-950 dark:focus-visible:outline-amber-400"
                      :disabled="store.mutating || saving"
                      @click="createEdgeForSegment(segment)"
                    >
                      Create edge
                    </button>
                    <button
                      type="button"
                      class="rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
                      :disabled="store.mutating || saving"
                      @click="insertNodeBefore(segment.node.id)"
                    >
                      + Insert node
                    </button>
                  </div>
                </div>
              </div>

              <article class="rounded-xl border border-gray-200 bg-white p-4 shadow-sm dark:border-gray-800 dark:bg-gray-900">
                <div class="flex flex-wrap items-start justify-between gap-3">
                  <div class="min-w-0">
                    <div class="flex flex-wrap items-center gap-2">
                      <h4 class="font-semibold text-gray-900 dark:text-gray-100">{{ segment.node.name || segment.node.id }}</h4>
                      <span class="rounded-full bg-indigo-50 px-2 py-0.5 text-[11px] font-semibold uppercase tracking-wide text-indigo-700 dark:bg-indigo-950 dark:text-indigo-300">
                        {{ segment.node.mode || 'node' }}
                      </span>
                      <span class="rounded-full bg-gray-100 px-2 py-0.5 text-[11px] font-medium text-gray-600 dark:bg-gray-800 dark:text-gray-300">
                        #{{ idx + 1 }} in chain
                      </span>
                    </div>
                    <p class="mt-1 font-mono text-xs text-gray-400 dark:text-gray-500">{{ segment.node.id }}</p>
                    <p class="mt-2 break-all rounded-lg bg-gray-50 px-3 py-2 font-mono text-xs text-gray-600 dark:bg-gray-950 dark:text-gray-300">
                      {{ segment.node.path }}
                    </p>
                    <div class="mt-2 flex flex-wrap gap-1.5">
                      <span
                        v-for="tag in segment.node.tags"
                        :key="`${segment.node.id}-${tag}`"
                        class="rounded-full bg-gray-100 px-2 py-0.5 text-[11px] text-gray-700 dark:bg-gray-800 dark:text-gray-300"
                      >
                        {{ tag }}
                      </span>
                      <span v-if="!segment.node.tags.length" class="text-xs text-gray-400 dark:text-gray-500">No tags</span>
                    </div>
                  </div>
                  <div class="flex shrink-0 items-center gap-2">
                    <button
                      type="button"
                      class="rounded-lg border border-gray-300 px-3 py-1.5 text-xs font-semibold text-gray-700 hover:border-indigo-400 hover:bg-indigo-50 hover:text-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:border-gray-700 dark:text-gray-300 dark:hover:border-indigo-700 dark:hover:bg-indigo-950 dark:hover:text-indigo-300 dark:focus-visible:outline-indigo-400"
                      :disabled="store.mutating || saving"
                      @click="editingNode = segment.node"
                    >
                      Reconfigure
                    </button>
                    <button
                      type="button"
                      class="rounded-lg border border-red-200 px-3 py-1.5 text-xs font-semibold text-red-700 hover:border-red-300 hover:bg-red-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-500 disabled:opacity-50 dark:border-red-900 dark:text-red-300 dark:hover:bg-red-950 dark:focus-visible:outline-red-400"
                      :disabled="store.mutating || saving"
                      @click="removeNodeFromChain(segment.node)"
                      :title="`Remove ${segment.node.name || segment.node.id}. Nodes with contents cannot be deleted until offloaded.`"
                    >
                      Remove
                    </button>
                  </div>
                </div>
                <p class="mt-3 text-[11px] text-gray-400 dark:text-gray-500">
                  Note: nodes with contents can't be deleted until the content has been offloaded.
                </p>
              </article>
            </template>

            <div v-if="!config.nodes.length" class="rounded-xl border border-dashed border-gray-300 bg-gray-50 px-4 py-8 text-center text-sm text-gray-500 dark:border-gray-700 dark:bg-gray-950/30 dark:text-gray-400">
              No additional nodes configured. Add a node at the end to start a migration chain from anchor.
            </div>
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

        <AnchorPolicyModal
          v-if="showAnchorPolicyEditor"
          :policy="config.anchorPolicy"
          @close="showAnchorPolicyEditor = false"
        />
        <NodeEditorModal
          v-if="nodeModalOpen"
          :node="editingNode"
          @close="closeNodeModal"
        />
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
import AnchorPolicyModal from '@/components/AnchorPolicyModal.vue';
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
  StageConfig,
} from '@/types/PipelineConfig';

const props = withDefaults(
  defineProps<{
    /** Keep the editable form open instead of requiring an Edit click. */
    alwaysEditing?: boolean;
  }>(),
  { alwaysEditing: false },
);

const store = usePipelineStore();
const { config, configLoading, configError, stagesError, saving, saveError, mutating, mutationError } = storeToRefs(store);

const editing = ref(false);
const isEditing = computed(() => props.alwaysEditing || editing.value);
const draft = ref<PipelineConfig | null>(null);
const showAnchorPolicyEditor = ref(false);
const showNodeEditor = ref(false);
const editingNode = ref<StageConfig | null>(null);
const editingEdge = ref<MigrationConfig | null>(null);
const migrationMessage = ref<string | null>(null);

const nodeModalOpen = computed(() => showNodeEditor.value || !!editingNode.value);
function closeNodeModal() { showNodeEditor.value = false; editingNode.value = null; }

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

type ChainSegment = {
  node: StageConfig;
  sourceId: string;
  sourceLabel: string;
  edge: MigrationConfig | null;
};

/**
 * Build the linear chain stemming from anchor by following edges.
 * This is the "overlay composition" order the user manages graphically.
 * Nodes not reachable from anchor are appended at the end so they remain visible.
 */
const chainSegments = computed<ChainSegment[]>(() => {
  const cfg = config.value;
  if (!cfg) return [];

  const byId = new Map(cfg.nodes.map((n) => [n.id, n]));
  const edgesFrom = new Map<string, MigrationConfig[]>();
  for (const e of cfg.edges) {
    const list = edgesFrom.get(e.source) ?? [];
    list.push(e);
    edgesFrom.set(e.source, list);
  }

  const segments: ChainSegment[] = [];
  const visited = new Set<string>();
  let currentId = 'anchor';
  let currentLabel = cfg.anchor.name || 'anchor';

  // Walk forward following the first outgoing edge to a known node.
  for (let i = 0; i < cfg.nodes.length + 5; i++) {
    const outgoing = (edgesFrom.get(currentId) ?? []).filter((e) => byId.has(e.destination) && !visited.has(e.destination));
    const edge = outgoing[0] ?? null;
    if (!edge) break;
    const node = byId.get(edge.destination);
    if (!node) break;
    visited.add(node.id);
    segments.push({ node, sourceId: currentId, sourceLabel: currentLabel, edge });
    currentId = node.id;
    currentLabel = node.name || node.id;
  }

  // Append unreachable nodes so they are still manageable.
  for (const node of cfg.nodes) {
    if (visited.has(node.id)) continue;
    const incoming = cfg.edges.find((e) => e.destination === node.id) ?? null;
    const sourceId = incoming?.source ?? 'anchor';
    const sourceLabel = sourceId === 'anchor'
      ? (cfg.anchor.name || 'anchor')
      : sourceId === 'root'
        ? (cfg.root.name || 'root')
        : (byId.get(sourceId)?.name || sourceId);
    segments.push({ node, sourceId, sourceLabel, edge: incoming });
  }

  return segments;
});

function summarizePolicyItems(items: Array<Record<string, unknown>>, key: string): string {
  if (!items.length) return 'none';
  const names = items.map((it) => {
    const v = it[key];
    return typeof v === 'string' && v ? v : 'unspecified';
  });
  return names.join(', ');
}

function makeId(prefix: string): string {
  if (typeof crypto !== 'undefined' && 'randomUUID' in crypto) return `${prefix}-${crypto.randomUUID().slice(0, 8)}`;
  return `${prefix}-${Date.now()}`;
}

async function persistStructuralChange(mutator: (cfg: PipelineConfig) => void): Promise<boolean> {
  if (!config.value) return false;
  store.mutationError = null;
  const next = cloneConfig(config.value);
  mutator(next);
  const saved = await store.saveConfig(toInput(next));
  return saved != null;
}

async function addNodeAtEnd() {
  const cfg = config.value;
  if (!cfg) return;
  const last = chainSegments.value.length ? chainSegments.value[chainSegments.value.length - 1].node : null;
  const sourceId = last ? last.id : 'anchor';
  const id = makeId('stage');
  const name = `Stage ${cfg.nodes.length + 1}`;
  const path = `/opt/pipelinefs/${id}`;
  const edgeId = makeId('migration');

  await persistStructuralChange((next) => {
    next.nodes.push({ id, mode: 'stage', name, path, tags: [] });
    next.edges.push({
      id: edgeId,
      source: sourceId,
      destination: id,
      triggers: [],
      conditions: [],
      transfer: { mode: 'move', strategy: 'direct', onConflict: 'overwrite', push: { enabled: true, wait: true, timeoutSeconds: 600, onDownstreamFailure: 'abort', maxDepth: 8, evaluateConditions: true } },
      preActions: [],
      postActions: [],
      actions: [],
    });
  });
}

async function insertNodeBefore(targetNodeId: string) {
  const cfg = config.value;
  if (!cfg) return;
  const segment = chainSegments.value.find((s) => s.node.id === targetNodeId);
  if (!segment) return;
  const sourceId = segment.sourceId || 'anchor';
  const newId = makeId('stage');
  const newName = `Stage ${cfg.nodes.length + 1}`;
  const newPath = `/opt/pipelinefs/${newId}`;

  await persistStructuralChange((next) => {
    const targetIdx = next.nodes.findIndex((n) => n.id === targetNodeId);
    const newNode: StageConfig = { id: newId, mode: 'stage', name: newName, path: newPath, tags: [] };
    if (targetIdx >= 0) next.nodes.splice(targetIdx, 0, newNode);
    else next.nodes.push(newNode);

    // Rewire incoming edge (source -> target) to (source -> new), then add (new -> target).
    const incoming = next.edges.find((e) => e.source === sourceId && e.destination === targetNodeId);
    if (incoming) {
      incoming.destination = newId;
    } else {
      next.edges.push({
        id: makeId('migration'),
        source: sourceId,
        destination: newId,
        triggers: [],
        conditions: [],
        transfer: { mode: 'move', strategy: 'direct', onConflict: 'overwrite', push: { enabled: true, wait: true, timeoutSeconds: 600, onDownstreamFailure: 'abort', maxDepth: 8, evaluateConditions: true } },
      preActions: [],
      postActions: [],
      actions: [],
      });
    }

    next.edges.push({
      id: makeId('migration'),
      source: newId,
      destination: targetNodeId,
      triggers: [],
      conditions: [],
      transfer: { mode: 'move', strategy: 'direct', onConflict: 'overwrite', push: { enabled: true, wait: true, timeoutSeconds: 600, onDownstreamFailure: 'abort', maxDepth: 8, evaluateConditions: true } },
      preActions: [],
      postActions: [],
      actions: [],
    });
  });
}

async function createEdgeForSegment(segment: ChainSegment) {
  await persistStructuralChange((next) => {
    const exists = next.edges.some((e) => e.source === segment.sourceId && e.destination === segment.node.id);
    if (exists) return;
    next.edges.push({
      id: makeId('migration'),
      source: segment.sourceId,
      destination: segment.node.id,
      triggers: [],
      conditions: [],
      transfer: { mode: 'move', strategy: 'direct', onConflict: 'overwrite', push: { enabled: true, wait: true, timeoutSeconds: 600, onDownstreamFailure: 'abort', maxDepth: 8, evaluateConditions: true } },
      preActions: [],
      postActions: [],
      actions: [],
    });
  });
}

async function removeNodeFromChain(node: StageConfig) {
  const cfg = config.value;
  if (!cfg) return;
  const label = node.name || node.id;
  const confirmed = window.confirm(
    `Remove node "${label}"?\n\nThis will also remove/relink edges around it. Nodes with contents can't be deleted until the content has been offloaded. If the node still has content, the server may reject this operation.`
  );
  if (!confirmed) return;

  await persistStructuralChange((next) => {
    const incoming = next.edges.filter((e) => e.destination === node.id);
    const outgoing = next.edges.filter((e) => e.source === node.id);

    // Remove edges touching the node.
    next.edges = next.edges.filter((e) => e.source !== node.id && e.destination !== node.id);

    // Relink: connect each incoming source to each outgoing destination if missing.
    for (const ie of incoming) {
      for (const oe of outgoing) {
        if (ie.source === oe.destination) continue;
        const exists = next.edges.some((e) => e.source === ie.source && e.destination === oe.destination);
        if (!exists) {
          next.edges.push({
            id: makeId('migration'),
            source: ie.source,
            destination: oe.destination,
            triggers: oe.triggers ?? [],
            conditions: oe.conditions ?? [],
            transfer: oe.transfer ?? { mode: 'move', strategy: 'direct', onConflict: 'overwrite', push: { enabled: true, wait: true, timeoutSeconds: 600, onDownstreamFailure: 'abort', maxDepth: 8, evaluateConditions: true } },
            preActions: oe.preActions ?? [],
            postActions: oe.postActions ?? (oe.actions ?? []),
            actions: oe.actions ?? (oe.postActions ?? []),
          });
        }
      }
    }

    // Remove the node itself.
    next.nodes = next.nodes.filter((n) => n.id !== node.id);
  });
}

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

async function runEdgeMigration(edgeId: string, sourceLabel: string, destLabel: string) {
  migrationMessage.value = null;
  const ok = window.confirm(
    `Run migration now for ${sourceLabel} → ${destLabel}?\n\nThis will copy contents from source to destination, verify, then empty the source (root files changed during copy are skipped). Triggers/rules are bypassed.`
  );
  if (!ok) return;
  const result = await store.runMigration(edgeId);
  if (result) {
    migrationMessage.value = `Migration ${result.source} → ${result.destination}: copied ${result.copiedFiles} files, ${result.copiedDirs} dirs, ${result.tombstonesCopied} tombstones copied, ${result.tombstonesRemoved} tombstones removed, ${result.sourceEntriesRemoved} source entries removed, ${result.skippedChanged} changed files skipped.${result.errors?.length ? ` Errors: ${result.errors.join('; ')}` : ''}`;
  }
}

async function loadAll() {
  await Promise.allSettled([store.loadConfig(), store.loadStages()]);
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