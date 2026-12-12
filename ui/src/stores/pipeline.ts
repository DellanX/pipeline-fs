import { ref } from 'vue';
import { defineStore } from 'pinia';
import { useQueryCache } from '@pinia/colada';
import { UpdateConfigDocument } from '@/graphql/generated/graphql';
import { graphqlClient } from '@/graphql/client';
import type { PipelineConfig, PipelineConfigInput } from '@/types/PipelineConfig';
import { useConfigQuery } from '@/data/config-query';
import { useStagesQuery } from '@/data/stages-query';

function errorMessage(error: unknown): string {
  if (error instanceof Error) return error.message;
  if (typeof error === 'string') return error;
  try {
    return JSON.stringify(error);
  } catch {
    return 'Unknown error';
  }
}

export const usePipelineStore = defineStore('pipeline', () => {
  const queryCache = useQueryCache();
  const config = useConfigQuery();
  const stages = useStagesQuery();

  const saving = ref(false);
  const saveError = ref<string | null>(null);

  const loadConfig = () => config.refetch();
  const loadStages = (_force?: boolean) => stages.refetch();

  /**
   * Persists the complete pipeline configuration through the `updateConfig`
   * GraphQL mutation. Refetches the config/stages queries so every consumer
   * sees the server's canonical response.
   */
  const saveConfig = async (input: PipelineConfigInput): Promise<PipelineConfig | null> => {
    saving.value = true;
    saveError.value = null;

    try {
      const result = await graphqlClient.request(UpdateConfigDocument, { input });
      // The mutation already succeeded, so a failed refresh should not be
      // reported as a failed save. Query state surfaces the refresh error.
      await queryCache
        .invalidateQueries({ key: ['config'] })
        .catch(() => undefined);
      return result.updateConfig;
    } catch (error) {
      saveError.value = errorMessage(error);
      return null;
    } finally {
      saving.value = false;
    }
  };

  return {
    config: config.data,
    configLoading: config.isLoading,
    stages: stages.data,
    stagesLoading: stages.isLoading,
    configError: config.error,
    stagesError: stages.error,
    saving,
    saveError,
    loadConfig,
    loadStages,
    saveConfig,
  };
});
