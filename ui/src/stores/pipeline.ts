import { ref } from 'vue';
import { defineStore } from 'pinia';
import { useQueryCache } from '@pinia/colada';
import {
  CreateStageDocument,
  DeleteMigrationDocument,
  DeleteStageDocument,
  RunMigrationDocument,
  UpdateConfigDocument,
  UpdateMigrationDocument,
  UpdateStageDocument,
} from '@/graphql/generated/graphql';
import type { MigrationConfigInput, StageConfigInput, StageData } from '@/graphql/generated/graphql';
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
  const mutating = ref(false);
  const mutationError = ref<string | null>(null);

  const loadConfig = () => config.refetch();
  const loadStages = (_force?: boolean) => stages.refetch();

  /**
   * Runs a targeted pipeline mutation and refreshes the cached configuration.
   * A failed refresh is ignored: the mutation already succeeded, and the query
   * state surfaces any refresh error on its own.
   */
  const runMutation = async (
    request: () => Promise<unknown>,
  ): Promise<boolean> => {
    mutating.value = true;
    mutationError.value = null;

    try {
      await request();
      await queryCache
        .invalidateQueries({ key: ['config'] })
        .catch(() => undefined);
      return true;
    } catch (error) {
      mutationError.value = errorMessage(error);
      return false;
    } finally {
      mutating.value = false;
    }
  };

  const createNode = (input: StageData) =>
    runMutation(() => graphqlClient.request(CreateStageDocument, { input }));

  const updateNode = (input: StageConfigInput) =>
    runMutation(() => graphqlClient.request(UpdateStageDocument, { input }));

  const deleteNode = (id: string) =>
    runMutation(() => graphqlClient.request(DeleteStageDocument, { input: id }));

  const updateEdge = (input: MigrationConfigInput) =>
    runMutation(() => graphqlClient.request(UpdateMigrationDocument, { input }));

  const deleteEdge = (id: string) =>
    runMutation(() => graphqlClient.request(DeleteMigrationDocument, { input: id }));

  const runMigration = async (edgeId: string) => {
    mutating.value = true;
    mutationError.value = null;
    try {
      const result = await graphqlClient.request(RunMigrationDocument, { edgeId });
      await queryCache.invalidateQueries({ key: ['config'] }).catch(() => undefined);
      await queryCache.invalidateQueries({ key: ['stages'] }).catch(() => undefined);
      return result.runMigration;
    } catch (error) {
      mutationError.value = errorMessage(error);
      return null;
    } finally {
      mutating.value = false;
    }
  };

  /**
   * Updates only the anchor policy (root->anchor fixed edge) by saving the
   * full config with the new policy. Uses saveConfig so no extra GraphQL doc
   * is required.
   */
  const updateAnchorPolicy = async (anchorPolicy: PipelineConfig['anchorPolicy']): Promise<boolean> => {
    const current = config.data.value;
    if (!current) return false;
    const result = await saveConfig({ ...(JSON.parse(JSON.stringify(current)) as PipelineConfigInput), anchorPolicy: JSON.parse(JSON.stringify(anchorPolicy)) });
    return result != null;
  };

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
    stageSpaces: stages.data,
    stagesLoading: stages.isLoading,
    configError: config.error,
    stagesError: stages.error,
    saving,
    saveError,
    mutating,
    mutationError,
    loadConfig,
    loadStages,
    saveConfig,
    createNode,
    updateNode,
    deleteNode,
    updateEdge,
    deleteEdge,
    runMigration,
    updateAnchorPolicy,
  };
});
