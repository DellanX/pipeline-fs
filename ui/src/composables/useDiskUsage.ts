import { computed } from 'vue';
import { useStages } from '@/composables/useStages';

export function useDiskUsage() {
  const { stageSpaces, stagesLoading, stagesError, formatBytes } = useStages();

  const totalCapacity = computed(() => stageSpaces.value?.totalCapacity);

  const usagePercent = computed(() => {
    const capacity = totalCapacity.value;
    if (!capacity?.totalBytes) return 0;
    return Math.min(100, (capacity.usedBytes / capacity.totalBytes) * 100);
  });

  return {
    stageSpaces,
    stagesLoading,
    stagesError,
    totalCapacity,
    usagePercent,
    formatBytes,
  };
}
