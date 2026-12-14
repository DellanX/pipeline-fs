import { computed } from 'vue';
import { useStages } from '@/composables/useStages';

export function useServiceStorage() {
  const { stageSpaces, stagesLoading, stagesError, formatBytes } = useStages();

  const stageCapacity = computed(() => stageSpaces.value?.stageCapacity);

  const usagePercent = computed(() => {
    const capacity = stageCapacity.value;
    if (!capacity?.totalBytes) return 0;
    return Math.min(100, (capacity.usedBytes / capacity.totalBytes) * 100);
  });

  return {
    stageSpaces,
    stagesLoading,
    stagesError,
    stageCapacity,
    usagePercent,
    formatBytes,
  };
}
