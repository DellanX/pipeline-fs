/* eslint-disable */
import { TypedDocumentNode as DocumentNode } from '@graphql-typed-document-node/core';
/** Internal type. DO NOT USE DIRECTLY. */
type Exact<T extends { [key: string]: unknown }> = { [K in keyof T]: T[K] };
/** Internal type. DO NOT USE DIRECTLY. */
export type Incremental<T> = T | { [P in keyof T]?: P extends ' $fragmentName' | '__typename' ? T[P] : never };
export type ActionConfigInput = {
  actionType?: string | null | undefined;
  enabled: boolean;
  id?: string | null | undefined;
  parameters?: unknown;
  /** Optional run-cause filter. */
  when?: RunWhenInput | null | undefined;
};

export type ConditionConfigInput = {
  conditionType?: string | null | undefined;
  enabled: boolean;
  id?: string | null | undefined;
  parameters?: unknown;
  /** Optional run-cause filter. */
  when?: RunWhenInput | null | undefined;
};

export type MigrationConfigInput = {
  /** Deprecated alias for post_actions. Kept for backward compat with existing clients/configs. */
  actions: Array<ActionConfigInput>;
  conditions: Array<ConditionConfigInput>;
  destination: string;
  id: string;
  /** Actions run after successful transfer. Failure is reported, no rollback. */
  postActions: Array<ActionConfigInput>;
  /** Actions run before transfer (after lock+conditions). Failure aborts transfer. */
  preActions: Array<ActionConfigInput>;
  source: string;
  /** Explicit transfer plan (mode/strategy). Defaults to move+direct. */
  transfer: TransferConfigInput;
  triggers: Array<TriggerConfigInput>;
};

export type MountConfigInput = {
  name: string;
  path: string;
  tags: Array<string>;
};

export type PipelineConfigInput = {
  anchor: MountConfigInput;
  anchorPolicy: PolicyConfigInput;
  edges: Array<MigrationConfigInput>;
  nodes: Array<StageConfigInput>;
  root: MountConfigInput;
  server: ServerConfigInput;
};

export type PolicyConfigInput = {
  conditions: Array<ConditionConfigInput>;
  triggers: Array<TriggerConfigInput>;
};

export type PushTransferConfigInput = {
  /** When this edge is invoked as a downstream "push" offload, run it. */
  enabled: boolean;
  /** When invoked by an upstream push, evaluate this edge's conditions. */
  evaluateConditions: boolean;
  maxDepth: number;
  /** "abort" (default) or "continue" */
  onDownstreamFailure: string;
  timeoutSeconds: number;
  /** Wait for downstream offload to complete before transferring this edge. */
  wait: boolean;
};

/**
 * Optional filter: condition/action applies only when the run cause matches.
 * Empty/missing fields mean "match any".
 */
export type RunWhenInput = {
  kinds: Array<string>;
  triggerIds: Array<string>;
  triggerTypes: Array<string>;
};

export type ServerConfigInput = {
  /**
   * Allowed CORS origins. When unset, [`DEFAULT_CORS_ORIGINS`] is used.
   * An explicitly empty list disables cross-origin requests.
   */
  corsOrigins?: Array<string> | null | undefined;
  /**
   * Timeout (seconds) for per-node migration locks. Owners may extend while
   * running; expired locks are reclaimable. Defaults to 10 minutes.
   */
  migrationLockTimeoutSecs?: number | null | undefined;
  port?: number | null | undefined;
};

export type StageConfigInput = {
  id: string;
  mode: string;
  name: string;
  path: string;
  tags: Array<string>;
};

export type StageData = {
  mode?: string | null | undefined;
  name?: string | null | undefined;
  path?: string | null | undefined;
  tags?: Array<string> | null | undefined;
};

export type TransferConfigInput = {
  /** "move" (default) or "copy" */
  mode: string;
  /** "overwrite" (default). Reserved for future conflict policies. */
  onConflict: string;
  push: PushTransferConfigInput;
  /** "direct" (default) or "push" (cascade-then-transfer) */
  strategy: string;
};

export type TriggerConfigInput = {
  enabled: boolean;
  /** Stable identifier for this trigger (used by run cause / when filters). */
  id?: string | null | undefined;
  parameters?: unknown;
  triggerType?: string | null | undefined;
};

export type CreateMigrationMutationVariables = Exact<{
  input: MigrationConfigInput;
}>;


export type CreateMigrationMutation = { createMigration: { id: string, source: string, destination: string, triggers: Array<{ id: string | null, triggerType: string | null, parameters: unknown, enabled: boolean }>, conditions: Array<{ id: string | null, conditionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }>, transfer: { mode: string, strategy: string, onConflict: string, push: { enabled: boolean, wait: boolean, timeoutSeconds: number, onDownstreamFailure: string, maxDepth: number, evaluateConditions: boolean } }, preActions: Array<{ id: string | null, actionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }>, postActions: Array<{ id: string | null, actionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }>, actions: Array<{ id: string | null, actionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }> } };

export type CreateStageMutationVariables = Exact<{
  input: StageData;
}>;


export type CreateStageMutation = { createStage: { id: string, mode: string, name: string, path: string, tags: Array<string> } };

export type DeleteMigrationMutationVariables = Exact<{
  input: string;
}>;


export type DeleteMigrationMutation = { deleteMigration: { id: string, source: string, destination: string, triggers: Array<{ triggerType: string | null, parameters: unknown }>, conditions: Array<{ conditionType: string | null, parameters: unknown }>, actions: Array<{ actionType: string | null, parameters: unknown }> } | null };

export type DeleteStageMutationVariables = Exact<{
  input: string;
}>;


export type DeleteStageMutation = { deleteStage: { id: string, mode: string, name: string, path: string, tags: Array<string> } | null };

export type RunMigrationMutationVariables = Exact<{
  edgeId: string;
}>;


export type RunMigrationMutation = { runMigration: { edgeId: string, source: string, destination: string, causeKind: string, triggerId: string | null, mode: string, strategy: string, copiedFiles: number, copiedDirs: number, tombstonesCopied: number, tombstonesRemoved: number, sourceEntriesRemoved: number, skippedChanged: number, skippedCondition: boolean, errors: Array<string> } };

export type UpdateAnchorPolicyMutationVariables = Exact<{
  input: PolicyConfigInput;
}>;


export type UpdateAnchorPolicyMutation = { updateAnchorPolicy: { triggers: Array<{ triggerType: string | null, parameters: unknown }>, conditions: Array<{ conditionType: string | null, parameters: unknown }> } };

export type UpdateAnchorMutationVariables = Exact<{
  input: MountConfigInput;
}>;


export type UpdateAnchorMutation = { updateAnchor: { name: string, path: string, tags: Array<string> } };

export type UpdateConfigMutationVariables = Exact<{
  input: PipelineConfigInput;
}>;


export type UpdateConfigMutation = { updateConfig: { server: { port: number | null, corsOrigins: Array<string> | null }, root: { name: string, path: string, tags: Array<string> }, anchor: { name: string, path: string, tags: Array<string> }, anchorPolicy: { triggers: Array<{ triggerType: string | null, parameters: unknown }>, conditions: Array<{ conditionType: string | null, parameters: unknown }> }, nodes: Array<{ id: string, mode: string, name: string, path: string, tags: Array<string> }>, edges: Array<{ id: string, source: string, destination: string, triggers: Array<{ triggerType: string | null, parameters: unknown }>, conditions: Array<{ conditionType: string | null, parameters: unknown }>, actions: Array<{ actionType: string | null, parameters: unknown }> }> } };

export type UpdateMigrationMutationVariables = Exact<{
  input: MigrationConfigInput;
}>;


export type UpdateMigrationMutation = { updateMigration: { id: string, source: string, destination: string, triggers: Array<{ id: string | null, triggerType: string | null, parameters: unknown, enabled: boolean }>, conditions: Array<{ id: string | null, conditionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }>, transfer: { mode: string, strategy: string, onConflict: string, push: { enabled: boolean, wait: boolean, timeoutSeconds: number, onDownstreamFailure: string, maxDepth: number, evaluateConditions: boolean } }, preActions: Array<{ id: string | null, actionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }>, postActions: Array<{ id: string | null, actionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }>, actions: Array<{ id: string | null, actionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }> } | null };

export type UpdateRootMutationVariables = Exact<{
  input: MountConfigInput;
}>;


export type UpdateRootMutation = { updateRoot: { name: string, path: string, tags: Array<string> } };

export type UpdateServerMutationVariables = Exact<{
  input: ServerConfigInput;
}>;


export type UpdateServerMutation = { updateServer: { port: number | null, corsOrigins: Array<string> | null } };

export type UpdateStageMutationVariables = Exact<{
  input: StageConfigInput;
}>;


export type UpdateStageMutation = { updateStage: { id: string, mode: string, name: string, path: string, tags: Array<string> } | null };

export type ConfigQueryVariables = Exact<{ [key: string]: never; }>;


export type ConfigQuery = { config: { server: { port: number | null, corsOrigins: Array<string> | null }, root: { name: string, path: string, tags: Array<string> }, anchor: { name: string, path: string, tags: Array<string> }, anchorPolicy: { triggers: Array<{ id: string | null, triggerType: string | null, parameters: unknown, enabled: boolean }>, conditions: Array<{ id: string | null, conditionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }> }, nodes: Array<{ id: string, mode: string, name: string, path: string, tags: Array<string> }>, edges: Array<{ id: string, source: string, destination: string, triggers: Array<{ id: string | null, triggerType: string | null, parameters: unknown, enabled: boolean }>, conditions: Array<{ id: string | null, conditionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }>, transfer: { mode: string, strategy: string, onConflict: string, push: { enabled: boolean, wait: boolean, timeoutSeconds: number, onDownstreamFailure: string, maxDepth: number, evaluateConditions: boolean } }, preActions: Array<{ id: string | null, actionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }>, postActions: Array<{ id: string | null, actionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }>, actions: Array<{ id: string | null, actionType: string | null, parameters: unknown, enabled: boolean, when: { kinds: Array<string>, triggerIds: Array<string>, triggerTypes: Array<string> } | null }> }> } };

export type FilesDirectoryResolvedQueryVariables = Exact<{
  subpath: string;
}>;


export type FilesDirectoryResolvedQuery = { filesDirectoryResolved: Array<{ path: string, root: string, subpath: string, tombstone: boolean, directory: boolean, size: number, modified: number, checksum: number }> };

export type FilesDirectoryStackQueryVariables = Exact<{
  subpath: string;
}>;


export type FilesDirectoryStackQuery = { filesDirectoryStack: Array<{ path: string, root: string, subpath: string, tombstone: boolean, directory: boolean, size: number, modified: number, checksum: number }> };

export type FilesDirectoryWalkQueryVariables = Exact<{
  subpath: string;
}>;


export type FilesDirectoryWalkQuery = { filesDirectoryWalk: Array<{ path: string, root: string, subpath: string, tombstone: boolean, directory: boolean, size: number, modified: number, checksum: number }> };

export type FilesDirectoryQueryVariables = Exact<{
  subpath: string;
}>;


export type FilesDirectoryQuery = { filesDirectory: Array<{ path: string, root: string, subpath: string, tombstone: boolean, directory: boolean, size: number, modified: number, checksum: number }> };

export type FilesExistQueryVariables = Exact<{
  subpath: string;
}>;


export type FilesExistQuery = { filesExist: boolean };

export type FilesFileQueryVariables = Exact<{
  subpath: string;
}>;


export type FilesFileQuery = { filesFile: { path: string, root: string, subpath: string, tombstone: boolean, directory: boolean, size: number, modified: number, checksum: number } | null };

export type FilesPathQueryVariables = Exact<{
  subpath: string;
}>;


export type FilesPathQuery = { filesPath: string | null };

export type FilesResolveFileQueryVariables = Exact<{
  subpath: string;
}>;


export type FilesResolveFileQuery = { filesResolveFile: string | null };

export type FilesStackQueryVariables = Exact<{
  subpath: string;
}>;


export type FilesStackQuery = { filesStack: Array<string> };

export type FilesystemsQueryVariables = Exact<{ [key: string]: never; }>;


export type FilesystemsQuery = { filesystems: Array<{ id: number, usedBytes: number, freeBytes: number, totalBytes: number, usedPct: number }> };

export type StagesQueryVariables = Exact<{ [key: string]: never; }>;


export type StagesQuery = { config: { root: { path: string, filesystem: number, totalBytes: number, usedBytes: number }, anchor: { path: string, filesystem: number, totalBytes: number, usedBytes: number }, nodes: Array<{ id: string, name: string, path: string, filesystem: number, totalBytes: number, usedBytes: number }> } };

export type VersionQueryVariables = Exact<{ [key: string]: never; }>;


export type VersionQuery = { version: string };


export const CreateMigrationDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateMigration"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"MigrationConfigInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createMigration"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"destination"}},{"kind":"Field","name":{"kind":"Name","value":"triggers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"triggerType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"Field","name":{"kind":"Name","value":"conditions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"conditionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"transfer"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"strategy"}},{"kind":"Field","name":{"kind":"Name","value":"onConflict"}},{"kind":"Field","name":{"kind":"Name","value":"push"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"wait"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"onDownstreamFailure"}},{"kind":"Field","name":{"kind":"Name","value":"maxDepth"}},{"kind":"Field","name":{"kind":"Name","value":"evaluateConditions"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"preActions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"postActions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"actions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}}]}}]}}]} as unknown as DocumentNode<CreateMigrationMutation, CreateMigrationMutationVariables>;
export const CreateStageDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateStage"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"StageData"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createStage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}}]}}]} as unknown as DocumentNode<CreateStageMutation, CreateStageMutationVariables>;
export const DeleteMigrationDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"DeleteMigration"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deleteMigration"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"destination"}},{"kind":"Field","name":{"kind":"Name","value":"triggers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"triggerType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}}]}},{"kind":"Field","name":{"kind":"Name","value":"conditions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"conditionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}}]}},{"kind":"Field","name":{"kind":"Name","value":"actions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}}]}}]}}]}}]} as unknown as DocumentNode<DeleteMigrationMutation, DeleteMigrationMutationVariables>;
export const DeleteStageDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"DeleteStage"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deleteStage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}}]}}]} as unknown as DocumentNode<DeleteStageMutation, DeleteStageMutationVariables>;
export const RunMigrationDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RunMigration"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"edgeId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"runMigration"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"edgeId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"edgeId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edgeId"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"destination"}},{"kind":"Field","name":{"kind":"Name","value":"causeKind"}},{"kind":"Field","name":{"kind":"Name","value":"triggerId"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"strategy"}},{"kind":"Field","name":{"kind":"Name","value":"copiedFiles"}},{"kind":"Field","name":{"kind":"Name","value":"copiedDirs"}},{"kind":"Field","name":{"kind":"Name","value":"tombstonesCopied"}},{"kind":"Field","name":{"kind":"Name","value":"tombstonesRemoved"}},{"kind":"Field","name":{"kind":"Name","value":"sourceEntriesRemoved"}},{"kind":"Field","name":{"kind":"Name","value":"skippedChanged"}},{"kind":"Field","name":{"kind":"Name","value":"skippedCondition"}},{"kind":"Field","name":{"kind":"Name","value":"errors"}}]}}]}}]} as unknown as DocumentNode<RunMigrationMutation, RunMigrationMutationVariables>;
export const UpdateAnchorPolicyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateAnchorPolicy"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"PolicyConfigInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateAnchorPolicy"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"triggers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"triggerType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}}]}},{"kind":"Field","name":{"kind":"Name","value":"conditions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"conditionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}}]}}]}}]}}]} as unknown as DocumentNode<UpdateAnchorPolicyMutation, UpdateAnchorPolicyMutationVariables>;
export const UpdateAnchorDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateAnchor"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"MountConfigInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateAnchor"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}}]}}]} as unknown as DocumentNode<UpdateAnchorMutation, UpdateAnchorMutationVariables>;
export const UpdateConfigDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateConfig"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"PipelineConfigInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateConfig"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"server"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"corsOrigins"}}]}},{"kind":"Field","name":{"kind":"Name","value":"root"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}},{"kind":"Field","name":{"kind":"Name","value":"anchor"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}},{"kind":"Field","name":{"kind":"Name","value":"anchorPolicy"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"triggers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"triggerType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}}]}},{"kind":"Field","name":{"kind":"Name","value":"conditions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"conditionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"destination"}},{"kind":"Field","name":{"kind":"Name","value":"triggers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"triggerType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}}]}},{"kind":"Field","name":{"kind":"Name","value":"conditions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"conditionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}}]}},{"kind":"Field","name":{"kind":"Name","value":"actions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}}]}}]}}]}}]}}]} as unknown as DocumentNode<UpdateConfigMutation, UpdateConfigMutationVariables>;
export const UpdateMigrationDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateMigration"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"MigrationConfigInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateMigration"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"destination"}},{"kind":"Field","name":{"kind":"Name","value":"triggers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"triggerType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"Field","name":{"kind":"Name","value":"conditions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"conditionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"transfer"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"strategy"}},{"kind":"Field","name":{"kind":"Name","value":"onConflict"}},{"kind":"Field","name":{"kind":"Name","value":"push"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"wait"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"onDownstreamFailure"}},{"kind":"Field","name":{"kind":"Name","value":"maxDepth"}},{"kind":"Field","name":{"kind":"Name","value":"evaluateConditions"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"preActions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"postActions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"actions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}}]}}]}}]} as unknown as DocumentNode<UpdateMigrationMutation, UpdateMigrationMutationVariables>;
export const UpdateRootDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateRoot"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"MountConfigInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateRoot"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}}]}}]} as unknown as DocumentNode<UpdateRootMutation, UpdateRootMutationVariables>;
export const UpdateServerDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateServer"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ServerConfigInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateServer"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"corsOrigins"}}]}}]}}]} as unknown as DocumentNode<UpdateServerMutation, UpdateServerMutationVariables>;
export const UpdateStageDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateStage"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"StageConfigInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateStage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}}]}}]} as unknown as DocumentNode<UpdateStageMutation, UpdateStageMutationVariables>;
export const ConfigDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Config"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"config"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"server"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"corsOrigins"}}]}},{"kind":"Field","name":{"kind":"Name","value":"root"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}},{"kind":"Field","name":{"kind":"Name","value":"anchor"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}},{"kind":"Field","name":{"kind":"Name","value":"anchorPolicy"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"triggers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"triggerType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"Field","name":{"kind":"Name","value":"conditions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"conditionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"destination"}},{"kind":"Field","name":{"kind":"Name","value":"triggers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"triggerType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"Field","name":{"kind":"Name","value":"conditions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"conditionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"transfer"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"strategy"}},{"kind":"Field","name":{"kind":"Name","value":"onConflict"}},{"kind":"Field","name":{"kind":"Name","value":"push"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"wait"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"onDownstreamFailure"}},{"kind":"Field","name":{"kind":"Name","value":"maxDepth"}},{"kind":"Field","name":{"kind":"Name","value":"evaluateConditions"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"preActions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"postActions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"actions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionType"}},{"kind":"Field","name":{"kind":"Name","value":"parameters"}},{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"when"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kinds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerIds"}},{"kind":"Field","name":{"kind":"Name","value":"triggerTypes"}}]}}]}}]}}]}}]}}]} as unknown as DocumentNode<ConfigQuery, ConfigQueryVariables>;
export const FilesDirectoryResolvedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"FilesDirectoryResolved"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"filesDirectoryResolved"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"subpath"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"root"}},{"kind":"Field","name":{"kind":"Name","value":"subpath"}},{"kind":"Field","name":{"kind":"Name","value":"tombstone"}},{"kind":"Field","name":{"kind":"Name","value":"directory"}},{"kind":"Field","name":{"kind":"Name","value":"size"}},{"kind":"Field","name":{"kind":"Name","value":"modified"}},{"kind":"Field","name":{"kind":"Name","value":"checksum"}}]}}]}}]} as unknown as DocumentNode<FilesDirectoryResolvedQuery, FilesDirectoryResolvedQueryVariables>;
export const FilesDirectoryStackDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"FilesDirectoryStack"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"filesDirectoryStack"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"subpath"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"root"}},{"kind":"Field","name":{"kind":"Name","value":"subpath"}},{"kind":"Field","name":{"kind":"Name","value":"tombstone"}},{"kind":"Field","name":{"kind":"Name","value":"directory"}},{"kind":"Field","name":{"kind":"Name","value":"size"}},{"kind":"Field","name":{"kind":"Name","value":"modified"}},{"kind":"Field","name":{"kind":"Name","value":"checksum"}}]}}]}}]} as unknown as DocumentNode<FilesDirectoryStackQuery, FilesDirectoryStackQueryVariables>;
export const FilesDirectoryWalkDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"FilesDirectoryWalk"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"filesDirectoryWalk"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"subpath"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"root"}},{"kind":"Field","name":{"kind":"Name","value":"subpath"}},{"kind":"Field","name":{"kind":"Name","value":"tombstone"}},{"kind":"Field","name":{"kind":"Name","value":"directory"}},{"kind":"Field","name":{"kind":"Name","value":"size"}},{"kind":"Field","name":{"kind":"Name","value":"modified"}},{"kind":"Field","name":{"kind":"Name","value":"checksum"}}]}}]}}]} as unknown as DocumentNode<FilesDirectoryWalkQuery, FilesDirectoryWalkQueryVariables>;
export const FilesDirectoryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"FilesDirectory"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"filesDirectory"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"subpath"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"root"}},{"kind":"Field","name":{"kind":"Name","value":"subpath"}},{"kind":"Field","name":{"kind":"Name","value":"tombstone"}},{"kind":"Field","name":{"kind":"Name","value":"directory"}},{"kind":"Field","name":{"kind":"Name","value":"size"}},{"kind":"Field","name":{"kind":"Name","value":"modified"}},{"kind":"Field","name":{"kind":"Name","value":"checksum"}}]}}]}}]} as unknown as DocumentNode<FilesDirectoryQuery, FilesDirectoryQueryVariables>;
export const FilesExistDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"FilesExist"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"filesExist"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"subpath"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}}}]}]}}]} as unknown as DocumentNode<FilesExistQuery, FilesExistQueryVariables>;
export const FilesFileDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"FilesFile"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"filesFile"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"subpath"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"root"}},{"kind":"Field","name":{"kind":"Name","value":"subpath"}},{"kind":"Field","name":{"kind":"Name","value":"tombstone"}},{"kind":"Field","name":{"kind":"Name","value":"directory"}},{"kind":"Field","name":{"kind":"Name","value":"size"}},{"kind":"Field","name":{"kind":"Name","value":"modified"}},{"kind":"Field","name":{"kind":"Name","value":"checksum"}}]}}]}}]} as unknown as DocumentNode<FilesFileQuery, FilesFileQueryVariables>;
export const FilesPathDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"FilesPath"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"filesPath"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"subpath"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}}}]}]}}]} as unknown as DocumentNode<FilesPathQuery, FilesPathQueryVariables>;
export const FilesResolveFileDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"FilesResolveFile"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"filesResolveFile"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"subpath"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}}}]}]}}]} as unknown as DocumentNode<FilesResolveFileQuery, FilesResolveFileQueryVariables>;
export const FilesStackDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"FilesStack"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"filesStack"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"subpath"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subpath"}}}]}]}}]} as unknown as DocumentNode<FilesStackQuery, FilesStackQueryVariables>;
export const FilesystemsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Filesystems"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"filesystems"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"usedBytes"}},{"kind":"Field","name":{"kind":"Name","value":"freeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"totalBytes"}},{"kind":"Field","name":{"kind":"Name","value":"usedPct"}}]}}]}}]} as unknown as DocumentNode<FilesystemsQuery, FilesystemsQueryVariables>;
export const StagesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Stages"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"config"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"root"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"filesystem"}},{"kind":"Field","name":{"kind":"Name","value":"totalBytes"}},{"kind":"Field","name":{"kind":"Name","value":"usedBytes"}}]}},{"kind":"Field","name":{"kind":"Name","value":"anchor"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"filesystem"}},{"kind":"Field","name":{"kind":"Name","value":"totalBytes"}},{"kind":"Field","name":{"kind":"Name","value":"usedBytes"}}]}},{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"filesystem"}},{"kind":"Field","name":{"kind":"Name","value":"totalBytes"}},{"kind":"Field","name":{"kind":"Name","value":"usedBytes"}}]}}]}}]}}]} as unknown as DocumentNode<StagesQuery, StagesQueryVariables>;
export const VersionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Version"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"version"}}]}}]} as unknown as DocumentNode<VersionQuery, VersionQueryVariables>;