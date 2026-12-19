import type { ConfigQuery } from '@/graphql/generated/graphql';

/**
 * Shape of the `config` GraphQL query result.
 *
 * The generated types are the source of truth for the pipeline configuration
 * schema, so these aliases stay in sync with the GraphQL schema automatically.
 */
export type PipelineConfig = ConfigQuery['config'];

export type ServerConfig = PipelineConfig['server'];
export type MountConfig = PipelineConfig['root'];
export type StageConfig = PipelineConfig['nodes'][number];
export type MigrationConfig = PipelineConfig['edges'][number];
export type PolicyConfig = PipelineConfig['anchorPolicy'];
export type TriggerConfig = PolicyConfig['triggers'][number];
export type ConditionConfig = PolicyConfig['conditions'][number];
export type ActionConfig = MigrationConfig['preActions'][number];
export type TransferConfig = MigrationConfig['transfer'];

/** Shape accepted by the `updateConfig` mutation. */
export type { PipelineConfigInput } from '@/graphql/generated/graphql';
