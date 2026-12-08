import { defineStore } from 'pinia';
import { useConfigQuery } from '@/data/config-query';
import { useStagesQuery } from '@/data/stages-query';

export const usePipelineStore = defineStore('pipeline', () => {
  const config = useConfigQuery();
  const stages = useStagesQuery();

  const loadConfig = () => config.refetch();
  const loadStages = (_force?: boolean) => stages.refetch();

  return {
    config: config.data,
    configLoading: config.isLoading,
    stages: stages.data,
    stagesLoading: stages.isLoading,
    configError: config.error,
    stagesError: stages.error,
    loadConfig,
    loadStages,
  };
});
