<template>
  <FileBrowser
    :bucket="bucket"
    :path="browsePath"
    :base-route="baseRoute"
    :eyebrow="eyebrow"
    :title="title"
    :description="description"
    :root-label="bucket"
  />
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { useRoute } from 'vue-router';
import FileBrowser from '../components/FileBrowser.vue';
import { DEFAULT_BUCKET } from '../composables/useS3';

const route = useRoute();

const bucket = computed(() => {
  const b = route.params.bucket;
  if (typeof b === 'string' && b.trim()) return b;
  return DEFAULT_BUCKET;
});

const browsePath = computed(() => {
  const p = route.params.path;
  if (Array.isArray(p)) return p.map((s) => decodeURIComponent(String(s))).join('/');
  if (typeof p === 'string') return decodeURIComponent(p);
  return '';
});

const baseRoute = computed(() => `/browse/${encodeURIComponent(bucket.value)}`);

const eyebrow = computed(() => (bucket.value === 'default' ? 'Storage' : 'Bucket'));
const title = computed(() => {
  if (bucket.value === 'default') return 'Browse files';
  return `Browse bucket: ${bucket.value}`;
});
const description = computed(() => {
  if (bucket.value === 'default') {
    return 'Default aggregated (collapsed overlay) bucket. Editable — changes are written to root (upper) via the S3 API.';
  }
  if (bucket.value === 'root') {
    return 'Root (upper) bucket. Editable via the S3 API. Changes here affect the default aggregated view.';
  }
  if (bucket.value === 'anchor') {
    return 'Anchor (lower/staging) bucket. Read-only via the S3 API.';
  }
  if (bucket.value.startsWith('stage-')) {
    return `Stage bucket "${bucket.value}". Read-only via the S3 API.`;
  }
  return `Bucket "${bucket.value}" via the S3 API.`;
});
</script>
