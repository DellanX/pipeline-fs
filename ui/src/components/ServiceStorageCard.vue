<template>
  <section class="rounded-xl border border-indigo-200 bg-indigo-50 p-4 dark:border-indigo-900 dark:bg-indigo-950/50">
    <h3 class="font-semibold">Service storage</h3>
    <p class="mt-1 text-sm text-gray-600 dark:text-gray-300">
      Space used on the filesystems backing the stage directories (IO view excluded)
    </p>
    <template v-if="stageSpaces && stageCapacity">
      <p class="mt-3 text-sm">
        <strong>{{ formatBytes(stageCapacity.usedBytes) }}</strong> used on stage filesystems
      </p>
      <div
        class="mt-2 h-2.5 overflow-hidden rounded-full bg-gray-200 dark:bg-gray-700"
        role="img"
        :aria-label="`Stage storage usage: ${Math.round(usagePercent)}% used`"
      >
        <div class="h-full rounded-full bg-emerald-600 dark:bg-emerald-400" :style="{ width: `${usagePercent}%` }"></div>
      </div>
      <p class="mt-2 text-xs text-gray-600 dark:text-gray-300">
        {{ formatBytes(stageCapacity.availableBytes) }} available
        <span class="px-1 text-gray-400">·</span>
        {{ stageSpaces.stages.length }}
        {{ stageSpaces.stages.length === 1 ? 'stage directory' : 'stage directories' }} across
        {{ stageCapacity.filesystemCount }}
        {{ stageCapacity.filesystemCount === 1 ? 'filesystem' : 'filesystems' }}
      </p>
    </template>
    <p v-else-if="stagesError" class="mt-3 text-sm text-red-700 dark:text-red-300" role="alert">
      Failed to load storage data: {{ stagesError }}
    </p>
    <p v-else class="mt-3 text-sm text-gray-500 dark:text-gray-400">
      {{ stagesLoading ? 'Calculating storage…' : 'Storage information unavailable.' }}
    </p>
  </section>
</template>

<script setup lang="ts">
import { useServiceStorage } from '@/composables/useServiceStorage';

const {
  stageSpaces,
  stagesLoading,
  stagesError,
  stageCapacity,
  usagePercent,
  formatBytes,
} = useServiceStorage();
</script>
