<template>
  <section class="overflow-hidden rounded-2xl border border-gray-200 bg-white shadow-sm dark:border-gray-800 dark:bg-gray-900">
    <header class="border-b border-gray-200 px-6 py-5 dark:border-gray-800">
      <div class="flex flex-wrap items-start justify-between gap-4">
        <div>
          <p class="text-sm font-semibold uppercase tracking-[0.16em] text-indigo-600 dark:text-indigo-400">Storage</p>
          <h2 class="mt-1 text-2xl font-semibold">Buckets</h2>
          <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">Browse S3 buckets exposed by Pipeline-FS. <span class="font-mono">default</span> is the aggregated overlay; <span class="font-mono">root</span> is the upper stage.</p>
        </div>
        <button
          type="button"
          @click="loadBuckets"
          :disabled="loading"
          class="inline-flex items-center gap-2 rounded-lg border border-gray-300 px-3 py-2 text-sm font-medium hover:bg-gray-50 disabled:opacity-50 dark:border-gray-700 dark:hover:bg-gray-800"
        >
          <span aria-hidden="true">⟳</span>
          <span>{{ loading ? 'Refreshing…' : 'Refresh' }}</span>
        </button>
      </div>
    </header>

    <div class="p-6">
      <div v-if="error" class="mb-4 rounded-lg border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-900 dark:bg-red-950 dark:text-red-200" role="alert">
        {{ error }}
      </div>

      <div v-if="loading && !buckets.length" class="py-10 text-center text-gray-500 dark:text-gray-400">Loading buckets…</div>

      <div v-else class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
        <RouterLink
          v-for="b in buckets"
          :key="b.name"
          :to="`/browse/${encodeURIComponent(b.name)}`"
          class="group rounded-xl border border-gray-200 bg-gray-50 p-4 transition hover:border-indigo-300 hover:bg-white hover:shadow-sm dark:border-gray-800 dark:bg-gray-950/40 dark:hover:border-indigo-700 dark:hover:bg-gray-900"
        >
          <div class="flex items-start justify-between gap-3">
            <div class="min-w-0">
              <div class="flex flex-wrap items-center gap-2">
                <h3 class="font-semibold text-gray-900 group-hover:text-indigo-700 dark:text-gray-100 dark:group-hover:text-indigo-300">{{ b.name }}</h3>
                <span
                  class="rounded-full px-2 py-0.5 text-[11px] font-semibold uppercase tracking-wide"
                  :class="isEditable(b.name)
                    ? 'bg-emerald-50 text-emerald-700 ring-1 ring-inset ring-emerald-200 dark:bg-emerald-950 dark:text-emerald-300 dark:ring-emerald-900'
                    : 'bg-amber-50 text-amber-800 ring-1 ring-inset ring-amber-200 dark:bg-amber-950 dark:text-amber-200 dark:ring-amber-900'"
                >
                  {{ isEditable(b.name) ? 'editable' : 'read-only' }}
                </span>
              </div>
              <p class="mt-2 text-sm text-gray-600 dark:text-gray-400">{{ bucketDescription(b.name) }}</p>
            </div>
            <span class="text-gray-400 transition group-hover:text-indigo-500" aria-hidden="true">→</span>
          </div>
        </RouterLink>
      </div>

      <p v-if="!loading && !buckets.length && !error" class="py-10 text-center text-sm text-gray-500 dark:text-gray-400">No buckets found.</p>
    </div>
  </section>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { RouterLink } from 'vue-router';

type BucketItem = { name: string };

const buckets = ref<BucketItem[]>([]);
const loading = ref(false);
const error = ref<string | null>(null);

function isEditable(name: string): boolean {
  return name === 'default' || name === 'root';
}

function bucketDescription(name: string): string {
  if (name === 'default') return 'Aggregated (collapsed overlay) filesystem view. Edits apply to root (upper).';
  if (name === 'root') return 'Root (upper) stage. Direct contents; editable.';
  if (name === 'anchor') return 'Anchor (staging/lower) stage. Direct contents; read-only.';
  if (name.startsWith('stage-')) return 'Node/stage bucket. Direct contents; read-only.';
  return 'S3 bucket.';
}

async function loadBuckets() {
  loading.value = true;
  error.value = null;
  try {
    const base = (import.meta.env.VITE_API_URL ?? '').replace(/\/+$/, '');
    const res = await fetch(`${base}/s3/`);
    if (!res.ok) {
      const text = await res.text().catch(() => '');
      throw new Error(`Failed to list buckets (${res.status})${text ? `: ${text.slice(0, 200)}` : ''}`);
    }
    const xml = await new DOMParser().parseFromString(await res.text(), 'application/xml');
    const nameNodes = Array.from(xml.getElementsByTagNameNS('*', 'Name'));
    const fallback = nameNodes.length ? nameNodes : Array.from(xml.getElementsByTagName('Name'));
    const names = fallback.map((n) => (n.textContent || '').trim()).filter(Boolean);
    // de-dupe and keep in server order
    const seen = new Set<string>();
    buckets.value = names.filter((n) => (seen.has(n) ? false : (seen.add(n), true))).map((name) => ({ name }));
  } catch (e: any) {
    error.value = e?.message ?? String(e);
    buckets.value = [];
  } finally {
    loading.value = false;
  }
}

onMounted(() => { void loadBuckets(); });
</script>
