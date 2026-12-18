<template>
  <div class="space-y-6">
    <section class="rounded-2xl border border-gray-200 bg-white p-6 shadow-sm dark:border-gray-800 dark:bg-gray-900">
      <div class="flex flex-wrap items-start justify-between gap-4">
        <div>
          <p class="text-sm font-semibold uppercase tracking-[0.16em] text-indigo-600 dark:text-indigo-400">Pipeline-FS</p>
          <h2 class="mt-1 text-2xl font-semibold">Overview</h2>
          <p class="mt-2 max-w-2xl text-sm text-gray-600 dark:text-gray-400">
            Manage the pipeline configuration and browse files through the S3 API. The <span class="font-mono">default</span> bucket shows the collapsed overlay (editable; writes go to root/upper).
          </p>
        </div>
        <RouterLink
          to="/browse/default"
          class="inline-flex items-center rounded-lg bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 dark:bg-indigo-500 dark:hover:bg-indigo-600 dark:focus-visible:outline-indigo-400"
        >
          Open browser
        </RouterLink>
      </div>
    </section>

    <ConfigCard />
  </div>
</template>

<script setup>
import { RouterLink } from 'vue-router';
import ConfigCard from '../components/ConfigCard.vue';
</script>
