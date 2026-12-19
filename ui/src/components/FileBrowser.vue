<template>
  <section class="overflow-hidden rounded-2xl border border-gray-200 bg-white shadow-sm dark:border-gray-800 dark:bg-gray-900">
    <header class="border-b border-gray-200 px-6 py-5 dark:border-gray-800">
      <div class="flex flex-wrap items-start justify-between gap-4">
        <div>
          <p class="text-sm font-semibold uppercase tracking-[0.16em] text-indigo-600 dark:text-indigo-400">{{ eyebrow }}</p>
          <h2 class="mt-1 text-2xl font-semibold">{{ title }}</h2>
          <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">{{ description }}</p>
          <p class="mt-2 text-xs text-gray-500 dark:text-gray-400">
            Bucket: <span class="font-mono rounded bg-gray-100 px-1.5 py-0.5 dark:bg-gray-800">{{ bucket }}</span>
            <span v-if="isReadOnly" class="ml-2 inline-flex items-center rounded-full bg-amber-50 px-2 py-0.5 font-medium text-amber-800 ring-1 ring-inset ring-amber-200 dark:bg-amber-950/40 dark:text-amber-200 dark:ring-amber-900">Read-only</span>
            <span v-else class="ml-2 inline-flex items-center rounded-full bg-emerald-50 px-2 py-0.5 font-medium text-emerald-800 ring-1 ring-inset ring-emerald-200 dark:bg-emerald-950/40 dark:text-emerald-200 dark:ring-emerald-900">Editable</span>
          </p>
        </div>
        <div class="flex flex-wrap gap-2">
          <button
            type="button"
            @click="refresh"
            :disabled="loading"
            class="inline-flex items-center gap-2 rounded-lg border border-gray-300 px-3 py-2 text-sm font-medium hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 disabled:opacity-50 dark:border-gray-700 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
            title="Reload the current folder listing"
          >
            <span aria-hidden="true">⟳</span>
            <span>{{ loading ? 'Refreshing…' : 'Refresh' }}</span>
          </button>
          <template v-if="!isReadOnly">
            <button
              type="button"
              @click="promptNewFolder"
              class="inline-flex items-center gap-2 rounded-lg border border-gray-300 px-3 py-2 text-sm font-medium hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:border-gray-700 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
              title="Create a new folder in the current location"
            >
              <span aria-hidden="true">📁</span>
              <span>New folder</span>
            </button>
            <button
              type="button"
              @click="promptNewFile"
              class="inline-flex items-center gap-2 rounded-lg border border-gray-300 px-3 py-2 text-sm font-medium hover:bg-gray-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:border-gray-700 dark:hover:bg-gray-800 dark:focus-visible:outline-indigo-400"
              title="Create a new empty file in the current location"
            >
              <span aria-hidden="true">📄</span>
              <span>New file</span>
            </button>
            <label
              class="inline-flex cursor-pointer items-center rounded-lg bg-indigo-600 px-3 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
              :class="{ 'opacity-50 pointer-events-none': uploading }"
            >
              <input
                ref="fileInput"
                type="file"
                multiple
                class="hidden"
                :disabled="uploading"
                @change="onFileSelected"
              />
              {{ uploading ? `Uploading… (${uploadProgress.done}/${uploadProgress.total})` : 'Upload files' }}
            </label>
          </template>
        </div>
      </div>

      <!-- Breadcrumbs -->
      <nav class="mt-4 flex flex-wrap items-center gap-1 text-sm" aria-label="Breadcrumb">
        <RouterLink
          to="/buckets"
          class="rounded px-2 py-1 font-medium text-gray-500 hover:bg-gray-100 hover:text-gray-700 dark:text-gray-400 dark:hover:bg-gray-800 dark:hover:text-gray-200"
          title="All buckets"
        >
          buckets
        </RouterLink>
        <span class="text-gray-400 dark:text-gray-500">/</span>
        <button
          type="button"
          class="rounded px-2 py-1 font-medium text-indigo-700 hover:bg-indigo-50 dark:text-indigo-300 dark:hover:bg-indigo-950"
          @click="navigateTo('')"
        >
          {{ rootLabel }}
        </button>
        <template v-for="(crumb, idx) in breadcrumbs" :key="crumb.path">
          <span class="text-gray-400 dark:text-gray-500">/</span>
          <button
            type="button"
            class="rounded px-2 py-1 font-medium hover:bg-gray-100 dark:hover:bg-gray-800"
            :class="idx === breadcrumbs.length - 1 ? 'text-gray-900 dark:text-gray-100' : 'text-indigo-700 dark:text-indigo-300 hover:bg-indigo-50 dark:hover:bg-indigo-950'"
            @click="navigateTo(crumb.path)"
          >
            {{ crumb.name }}
          </button>
        </template>
      </nav>
    </header>

    <div class="p-6">
      <div v-if="error" class="mb-4 rounded-lg border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-900 dark:bg-red-950 dark:text-red-200" role="alert">
        {{ error }}
      </div>
      <div v-if="actionError" class="mb-4 rounded-lg border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-900 dark:bg-red-950 dark:text-red-200" role="alert">
        {{ actionError }}
      </div>
      <div v-if="actionSuccess" class="mb-4 rounded-lg border border-emerald-300 bg-emerald-50 px-4 py-3 text-sm text-emerald-800 dark:border-emerald-900 dark:bg-emerald-950 dark:text-emerald-200" role="status">
        {{ actionSuccess }}
      </div>

      <div
        v-if="!isReadOnly"
        class="mb-4 rounded-xl border-2 border-dashed px-4 py-6 text-center text-sm transition-colors"
        :class="dragOver
          ? 'border-indigo-400 bg-indigo-50 text-indigo-700 dark:border-indigo-500 dark:bg-indigo-950/40 dark:text-indigo-200'
          : 'border-gray-300 text-gray-500 dark:border-gray-700 dark:text-gray-400'"
        @dragenter.prevent="dragOver = true"
        @dragover.prevent="dragOver = true"
        @dragleave.prevent="onDragLeave"
        @drop.prevent="onDrop"
      >
        <p class="font-medium">Drop files here to upload{{ currentPrefix ? ` to /${currentPrefix}` : ` to ${rootLabel}` }}</p>
        <p class="mt-1 text-xs">or use the “Upload files” button above.</p>
      </div>

      <div v-if="loading && !entries.length" class="py-10 text-center text-gray-500 dark:text-gray-400">
        Loading files…
      </div>

      <div
        v-else-if="!loading && !entries.length"
        class="rounded-xl border border-dashed border-gray-300 bg-gray-50 px-4 py-10 text-center text-sm text-gray-500 dark:border-gray-700 dark:bg-gray-950/30 dark:text-gray-400"
      >
        <p class="font-medium text-gray-700 dark:text-gray-300">This folder is empty</p>
        <p class="mt-1">{{ isReadOnly ? 'No files or folders found at this location.' : 'Upload a file or create a folder to get started.' }}</p>
      </div>

      <div v-else class="overflow-x-auto rounded-xl border border-gray-200 dark:border-gray-800">
        <table class="min-w-full divide-y divide-gray-200 text-sm dark:divide-gray-800">
          <thead class="bg-gray-50 text-left text-xs font-semibold uppercase tracking-wide text-gray-500 dark:bg-gray-950/50 dark:text-gray-400">
            <tr>
              <th class="px-4 py-3">Name</th>
              <th class="px-4 py-3 w-32">Size</th>
              <th class="px-4 py-3 w-56">Last modified</th>
              <th class="px-4 py-3 w-40 text-right">Actions</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-gray-100 bg-white dark:divide-gray-800 dark:bg-gray-900">
            <tr
              v-if="currentPrefix"
              class="hover:bg-gray-50 dark:hover:bg-gray-800/60"
              :class="dropTarget === '__parent__' ? 'bg-indigo-50 dark:bg-indigo-950/30' : ''"
              @dragenter.prevent="onRowDragEnter('__parent__', $event)"
              @dragover.prevent="onRowDragEnter('__parent__', $event)"
              @dragleave="onRowDragLeave"
              @drop.prevent="onDropToParent($event)"
            >
              <td class="px-4 py-2" colspan="4">
                <button
                  type="button"
                  class="inline-flex items-center gap-2 font-medium text-indigo-700 hover:underline dark:text-indigo-300"
                  @click="navigateUp"
                >
                  <span aria-hidden="true">📁</span>
                  <span>..</span>
                  <span class="text-xs font-normal text-gray-500 dark:text-gray-400">(parent folder)</span>
                </button>
              </td>
            </tr>
            <tr
              v-for="entry in entries"
              :key="entry.kind + ':' + entry.key"
              class="hover:bg-gray-50 dark:hover:bg-gray-800/60"
              :class="[
                dropTarget === entry.key ? 'bg-indigo-50 dark:bg-indigo-950/30' : '',
                draggingKey === entry.key ? 'opacity-50' : '',
              ]"
              :draggable="!isReadOnly"
              @dragstart="onDragStart(entry, $event)"
              @dragend="onDragEnd"
              @dragenter.prevent="onRowDragEnter(entry.key, $event, entry)"
              @dragover.prevent="onRowDragEnter(entry.key, $event, entry)"
              @dragleave="onRowDragLeave"
              @drop.prevent="onDropOnEntry(entry, $event)"
            >
              <td class="px-4 py-2">
                <button
                  v-if="entry.kind === 'directory'"
                  type="button"
                  class="inline-flex items-center gap-2 font-medium text-indigo-700 hover:underline dark:text-indigo-300"
                  @click="navigateTo(entry.key)"
                >
                  <span aria-hidden="true">📁</span>
                  <span class="break-all">{{ entry.name }}</span>
                  <span v-if="!isReadOnly" class="ml-1 text-[10px] text-gray-400 dark:text-gray-500" title="Drag to move; drop items into this folder">(drop here)</span>
                </button>
                <div v-else class="flex items-center gap-2 text-gray-800 dark:text-gray-100">
                  <span aria-hidden="true">📄</span>
                  <span class="break-all">{{ entry.name }}</span>
                  <span v-if="!isReadOnly" class="ml-1 text-[10px] text-gray-400 dark:text-gray-500" title="Drag to move">drag</span>
                </div>
              </td>
              <td class="px-4 py-2 text-gray-600 dark:text-gray-400">
                <span v-if="entry.kind === 'file'">{{ formatBytes(entry.size) }}</span>
                <span v-else class="text-gray-400 dark:text-gray-500">—</span>
              </td>
              <td class="px-4 py-2 text-gray-600 dark:text-gray-400">
                <span v-if="entry.lastModified">{{ formatDate(entry.lastModified) }}</span>
                <span v-else class="text-gray-400 dark:text-gray-500">—</span>
              </td>
              <td class="px-4 py-2">
                <div class="flex items-center justify-end gap-2">
                  <a
                    v-if="entry.kind === 'file'"
                    :href="downloadUrl(entry)"
                    class="rounded-md border border-gray-300 px-2.5 py-1.5 text-xs font-medium text-gray-700 hover:bg-gray-50 dark:border-gray-700 dark:text-gray-200 dark:hover:bg-gray-800"
                    title="Open file in a new tab"
                    target="_blank"
                    rel="noopener"
                  >
                    Open
                  </a>
                  <button
                    v-if="entry.kind === 'file'"
                    type="button"
                    class="rounded-md border border-gray-300 px-2.5 py-1.5 text-xs font-medium text-gray-700 hover:bg-gray-50 dark:border-gray-700 dark:text-gray-200 dark:hover:bg-gray-800"
                    title="Download file"
                    @click="downloadFile(entry)"
                  >
                    Download
                  </button>
                  <button
                    v-if="entry.kind === 'directory'"
                    type="button"
                    class="rounded-md border border-gray-300 px-2.5 py-1.5 text-xs font-medium text-gray-700 hover:bg-gray-50 dark:border-gray-700 dark:text-gray-200 dark:hover:bg-gray-800"
                    :disabled="downloadingKey === entry.key"
                    :title="downloadingKey === entry.key ? 'Zipping folder…' : 'Download folder as zip'"
                    @click="downloadFolder(entry)"
                  >
                    {{ downloadingKey === entry.key ? 'Zipping…' : 'Zip' }}
                  </button>
                  <button
                    v-if="!isReadOnly"
                    type="button"
                    class="rounded-md border border-red-200 px-2.5 py-1.5 text-xs font-medium text-red-700 hover:bg-red-50 dark:border-red-900 dark:text-red-300 dark:hover:bg-red-950"
                    :disabled="deletingKey === entry.key"
                    @click="confirmDelete(entry)"
                    :title="entry.kind === 'directory' ? 'Delete folder' : 'Delete file'"
                  >
                    {{ deletingKey === entry.key ? 'Deleting…' : 'Delete' }}
                  </button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <p class="mt-3 text-xs text-gray-500 dark:text-gray-400">
        Showing {{ entries.length }} item{{ entries.length === 1 ? '' : 's' }}{{ currentPrefix ? ` in /${currentPrefix}` : ` at ${rootLabel}` }}.
        <span class="ml-2 text-gray-400 dark:text-gray-500">S3: <span class="font-mono">/s3/{{ bucket }}/{{ currentPrefix }}</span></span>
      </p>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { RouterLink, useRouter } from 'vue-router';
import { createFileS3, createFolderS3, deleteS3, downloadS3Url, formatBytes, getS3Object, listS3, putS3Object, uploadS3, type S3Entry } from '../composables/useS3';
import { makeZip } from '../composables/zip';

const props = withDefaults(defineProps<{
  bucket: string;
  path: string;          // current path (no leading slash)
  baseRoute: string;     // e.g. /browse or /bucket/<name>
  title: string;
  eyebrow?: string;
  description?: string;
  rootLabel?: string;
  readOnly?: boolean;
}>(), {
  eyebrow: 'Storage',
  description: '',
  rootLabel: 'root',
  readOnly: undefined,
});

const router = useRouter();

const entries = ref<S3Entry[]>([]);
const loading = ref(false);
const error = ref<string | null>(null);
const actionError = ref<string | null>(null);
const actionSuccess = ref<string | null>(null);
const uploading = ref(false);
const uploadProgress = ref({ done: 0, total: 0 });
const deletingKey = ref<string | null>(null);
const downloadingKey = ref<string | null>(null);
const dragOver = ref(false);
const dropTarget = ref<string | null>(null);
const draggingKey = ref<string | null>(null);
const draggingKind = ref<'file' | 'directory' | null>(null);
const fileInput = ref<HTMLInputElement | null>(null);

const currentPrefix = computed(() => (props.path || '').replace(/^\/+|\/+$/g, ''));

// Default editability by bucket model: only default and root are editable.
// Can be overridden by prop.
const isReadOnly = computed(() => {
  if (typeof props.readOnly === 'boolean') return props.readOnly;
  return !(props.bucket === 'default' || props.bucket === 'root');
});

const breadcrumbs = computed(() => {
  const prefix = currentPrefix.value;
  if (!prefix) return [];
  const parts = prefix.split('/').filter(Boolean);
  const out: { name: string; path: string }[] = [];
  let acc = '';
  for (const part of parts) {
    acc = acc ? `${acc}/${part}` : part;
    out.push({ name: part, path: acc });
  }
  return out;
});

function formatDate(iso?: string): string {
  if (!iso) return '';
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  return d.toLocaleString();
}

async function refresh() {
  loading.value = true;
  error.value = null;
  try {
    entries.value = await listS3(currentPrefix.value, props.bucket);
  } catch (e: any) {
    error.value = e?.message ?? String(e);
    entries.value = [];
  } finally {
    loading.value = false;
  }
}

function navigateTo(prefix: string) {
  const clean = prefix.replace(/^\/+|\/+$/g, '');
  const base = props.baseRoute.replace(/\/+$/, '');
  const target = clean ? `${base}/${clean.split('/').map(encodeURIComponent).join('/')}` : base;
  router.push(target);
}

function navigateUp() {
  const parts = currentPrefix.value.split('/').filter(Boolean);
  parts.pop();
  navigateTo(parts.join('/'));
}

function downloadUrl(entry: S3Entry): string {
  return downloadS3Url(entry.key, props.bucket);
}

async function downloadFile(entry: S3Entry) {
  actionError.value = null;
  try {
    const res = await fetch(downloadUrl(entry));
    if (!res.ok) {
      const text = await res.text().catch(() => '');
      throw new Error(`Download failed (${res.status})${text ? `: ${text.slice(0, 200)}` : ''}`);
    }
    const blob = await res.blob();
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = entry.name || 'download';
    document.body.appendChild(a);
    a.click();
    a.remove();
    URL.revokeObjectURL(url);
  } catch (e: any) {
    actionError.value = e?.message ?? String(e);
  }
}

async function downloadFolder(entry: S3Entry) {
  if (entry.kind !== 'directory') return;
  actionError.value = null;
  actionSuccess.value = null;
  downloadingKey.value = entry.key;
  try {
    // Recursive list (no delimiter) to get all files under this prefix.
    const items = await listS3(entry.key, props.bucket, { recursive: true });
    const files = items.filter((i) => i.kind === 'file');
    if (!files.length) {
      // Include an empty folder marker so the zip isn't empty.
      const zip = makeZip([{ name: `${entry.name}/`, data: new Uint8Array(), lastModified: new Date() }]);
      triggerDownload(zip, `${entry.name}.zip`);
      return;
    }

    const zipEntries = [] as { name: string; data: Uint8Array; lastModified?: Date }[];
    const base = entry.key.replace(/\/+$/, '');
    for (const f of files) {
      const blob = await getS3Object(f.key, props.bucket);
      const buf = new Uint8Array(await blob.arrayBuffer());
      // Keep folder structure relative to the selected folder name.
      const rel = f.key.startsWith(base + '/') ? f.key.slice(base.length + 1) : f.name;
      zipEntries.push({
        name: `${entry.name}/${rel}`,
        data: buf,
        lastModified: f.lastModified ? new Date(f.lastModified) : undefined,
      });
    }

    const zip = makeZip(zipEntries);
    triggerDownload(zip, `${entry.name}.zip`);
  } catch (e: any) {
    actionError.value = e?.message ?? String(e);
  } finally {
    downloadingKey.value = null;
  }
}

function triggerDownload(blob: Blob, filename: string) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

async function uploadFiles(files: FileList | File[], destPrefix: string = currentPrefix.value) {
  if (isReadOnly.value) return;
  const list = Array.from(files);
  if (!list.length) return;
  uploading.value = true;
  actionError.value = null;
  actionSuccess.value = null;
  uploadProgress.value = { done: 0, total: list.length };
  const failures: string[] = [];
  for (const file of list) {
    try {
      await uploadS3(file, destPrefix, props.bucket);
      uploadProgress.value.done += 1;
    } catch (e: any) {
      failures.push(`${file.name}: ${e?.message ?? String(e)}`);
    }
  }
  uploading.value = false;
  if (failures.length) {
    actionError.value = `Some uploads failed: ${failures.join('; ')}`;
  } else {
    actionSuccess.value = `${list.length} file${list.length === 1 ? '' : 's'} uploaded successfully.`;
    setTimeout(() => { if (actionSuccess.value?.includes('uploaded successfully')) actionSuccess.value = null; }, 4000);
  }
  await refresh();
}

function onFileSelected(event: Event) {
  const input = event.target as HTMLInputElement;
  if (input.files && input.files.length) {
    void uploadFiles(input.files);
    input.value = '';
  }
}

function onDragLeave(event: DragEvent) {
  const target = event.currentTarget as HTMLElement | null;
  const related = event.relatedTarget as Node | null;
  if (target && related && target.contains(related)) return;
  dragOver.value = false;
}

function hasInternalDrag(event: DragEvent): boolean {
  const types = Array.from(event.dataTransfer?.types || []);
  return types.includes('application/x-pipelinefs-entry');
}

function onRowDragEnter(key: string, event: DragEvent, entry?: S3Entry) {
  if (isReadOnly.value) return;
  if (!hasInternalDrag(event)) return;
  if (entry && entry.kind !== 'directory') return;
  if (draggingKey.value && key === draggingKey.value) return;
  dropTarget.value = key;
}

function onRowDragLeave(event: DragEvent) {
  const target = event.currentTarget as HTMLElement | null;
  const related = event.relatedTarget as Node | null;
  if (target && related && target.contains(related)) return;
  dropTarget.value = null;
}

function onDragStart(entry: S3Entry, event: DragEvent) {
  if (isReadOnly.value) return;
  draggingKey.value = entry.key;
  draggingKind.value = entry.kind;
  event.dataTransfer?.setData('application/x-pipelinefs-entry', JSON.stringify({ key: entry.key, name: entry.name, kind: entry.kind }));
  event.dataTransfer?.setData('text/plain', entry.key);
  if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move';
}

function onDragEnd() {
  draggingKey.value = null;
  draggingKind.value = null;
  dropTarget.value = null;
}

async function moveEntry(sourceKey: string, sourceKind: 'file' | 'directory', destDirPrefix: string) {
  const cleanDest = destDirPrefix.replace(/^[/]+|[/]+$/g, '');
  const baseName = sourceKey.split('/').filter(Boolean).pop() || sourceKey;
  const destPrefix = cleanDest ? `${cleanDest}/` : '';
  const destKey = `${destPrefix}${baseName}`;

  // No-op / invalid moves
  const sourceNorm = sourceKey.replace(/^[/]+|[/]+$/g, '');
  const destNorm = destKey.replace(/^[/]+|[/]+$/g, '');
  if (sourceNorm === destNorm) return;
  if (sourceKind === 'directory' && (destNorm === sourceNorm || destNorm.startsWith(sourceNorm + '/'))) {
    throw new Error('Cannot move a folder into itself.');
  }
  // If dropping into same parent, no-op.
  const sourceParent = sourceNorm.includes('/') ? sourceNorm.slice(0, sourceNorm.lastIndexOf('/')) : '';
  if (sourceParent === cleanDest) return;

  if (sourceKind === 'file') {
    const blob = await getS3Object(sourceNorm, props.bucket);
    await putS3Object(destNorm, blob, props.bucket);
    await deleteS3(sourceNorm, props.bucket);
    return;
  }

  // Directory move: copy all files recursively then delete source folder.
  const items = await listS3(sourceNorm, props.bucket, { recursive: true });
  const files = items.filter((i) => i.kind === 'file');

  // Ensure destination folder exists (nice for empty folders).
  await createFolderS3(baseName, cleanDest, props.bucket);

  for (const f of files) {
    const rel = f.key.startsWith(sourceNorm + '/') ? f.key.slice(sourceNorm.length + 1) : f.name;
    const blob = await getS3Object(f.key, props.bucket);
    await putS3Object(`${destNorm}/${rel}`, blob, props.bucket);
  }

  // Delete original folder (backend handles aggregated tombstone semantics).
  await deleteS3(sourceNorm, props.bucket);
}

async function handleInternalDrop(destDirPrefix: string, event: DragEvent) {
  if (isReadOnly.value) return;
  const raw = event.dataTransfer?.getData('application/x-pipelinefs-entry');
  if (!raw) return;
  let payload: { key: string; name: string; kind: 'file' | 'directory' } | null = null;
  try { payload = JSON.parse(raw); } catch { payload = null; }
  if (!payload?.key || !payload?.kind) return;

  actionError.value = null;
  actionSuccess.value = null;
  try {
    await moveEntry(payload.key, payload.kind, destDirPrefix);
    actionSuccess.value = `Moved "${payload.name}"${destDirPrefix ? ` to /${destDirPrefix}` : ` to /${rootLabel}`}.`;
    await refresh();
  } catch (e: any) {
    actionError.value = e?.message ?? String(e);
  } finally {
    onDragEnd();
  }
}

async function onDropOnEntry(entry: S3Entry, event: DragEvent) {
  if (isReadOnly.value) return;
  dropTarget.value = null;
  if (hasInternalDrag(event)) {
    if (entry.kind !== 'directory') return;
    await handleInternalDrop(entry.key, event);
    return;
  }
  // External file drop onto a folder uploads into that folder.
  if (entry.kind === 'directory') {
    const files = event.dataTransfer?.files;
    if (files && files.length) {
      await uploadFiles(files, entry.key);
    }
  }
}

async function onDropToParent(event: DragEvent) {
  if (isReadOnly.value) return;
  dropTarget.value = null;
  if (!hasInternalDrag(event)) return;
  const parts = currentPrefix.value.split('/').filter(Boolean);
  parts.pop();
  await handleInternalDrop(parts.join('/'), event);
}

function onDrop(event: DragEvent) {
  if (isReadOnly.value) return;
  dragOver.value = false;
  if (hasInternalDrag(event)) {
    // Dropping on background moves to current folder (no-op) unless coming from elsewhere; ignore.
    return;
  }
  const files = event.dataTransfer?.files;
  if (files && files.length) {
    void uploadFiles(files);
  }
}

async function promptNewFolder() {
  if (isReadOnly.value) return;
  const name = window.prompt('New folder name:');
  if (name === null) return;
  actionError.value = null;
  actionSuccess.value = null;
  try {
    await createFolderS3(name, currentPrefix.value, props.bucket);
    actionSuccess.value = `Folder "${name.trim()}" created.`;
    await refresh();
  } catch (e: any) {
    actionError.value = e?.message ?? String(e);
  }
}

async function promptNewFile() {
  if (isReadOnly.value) return;
  const name = window.prompt('New file name (e.g. notes.txt):');
  if (name === null) return;
  actionError.value = null;
  actionSuccess.value = null;
  try {
    await createFileS3(name, currentPrefix.value, '', props.bucket);
    actionSuccess.value = `File "${name.trim()}" created.`;
    await refresh();
  } catch (e: any) {
    actionError.value = e?.message ?? String(e);
  }
}

async function confirmDelete(entry: S3Entry) {
  if (isReadOnly.value) return;
  const label = entry.kind === 'directory' ? 'folder' : 'file';
  const extra = entry.kind === 'directory' ? ' This will delete its contents from this bucket view.' : '';
  const ok = window.confirm(`Delete ${label} "${entry.name}"?${extra} This cannot be undone.`);
  if (!ok) return;
  deletingKey.value = entry.key;
  actionError.value = null;
  actionSuccess.value = null;
  try {
    await deleteS3(entry.key, props.bucket);
    actionSuccess.value = `Deleted "${entry.name}".`;
    setTimeout(() => { if (actionSuccess.value === `Deleted "${entry.name}".`) actionSuccess.value = null; }, 3000);
    await refresh();
  } catch (e: any) {
    actionError.value = e?.message ?? String(e);
  } finally {
    deletingKey.value = null;
  }
}

watch(() => [props.bucket, props.path], () => {
  void refresh();
}, { immediate: true });
</script>
