import { defineStore } from 'pinia';
import { useConfigQuery } from '@/data/config-query';
import { useStagesQuery } from '@/data/stages-query';

export const usePipelineStore = defineStore('pipeline', () => {
  const config = useConfigQuery();
  const stages = useStagesQuery();

  return {
    config: config.data,
    configLoading: config.isLoading,
    stages: stages.data,
    stagesLoading: stages.isLoading,
    // saving,
    configError: config.error,
    stagesError: stages.error,
    // saveError,
    loadConfig: config.refetch,
    loadStages: stages.isLoading,
    // saveConfig,
  };
});
