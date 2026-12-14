<template>
  <button
    type="button"
    class="flex items-center rounded-full p-1 cursor-pointer focus:outline-none focus-visible:ring-2 focus-visible:ring-indigo-300"
    :title="statusText"
    :aria-label="statusText"
    :aria-busy="isChecking"
    @click="refreshStatus"
  >
    <span class="relative flex h-3 w-3">
      <span
        v-if="isChecking"
        :class="statusClass"
        class="absolute inline-flex h-full w-full animate-ping rounded-full opacity-60"
      ></span>
      <span
        :class="statusClass"
        class="relative inline-flex h-3 w-3 rounded-full transition-colors duration-200"
      ></span>
    </span>
  </button>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { useHealth } from '@/composables/useHealth.js';

const { status, refreshStatus, isChecking } = useHealth();

const statusClass = computed(() => {
  if (status.value.isDegraded) {
    return 'bg-yellow-400';
  } else if (status.value.isHealthy) {
    return 'bg-green-500';
  }
  return 'bg-red-500';
});

const statusLabel = computed(() => {
  if (status.value.isDegraded) {
    return 'Service is degraded';
  } else if (status.value.isHealthy) {
    return 'Service is healthy';
  } else if (status.value.connected) {
    return 'Service is unhealthy';
  }
  return 'Service is unreachable';
});

const statusText = computed(() => {
  const lastChecked = status.value.lastChecked
    ? ` Last checked at ${status.value.lastChecked.toLocaleTimeString()}.`
    : '';
  const action = isChecking.value ? ' Checking again…' : ' Click to re-check.';
  return `${statusLabel.value}.${lastChecked}${action}`;
});
</script>