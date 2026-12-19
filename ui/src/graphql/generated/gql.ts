/* eslint-disable */
import * as types from './graphql';
import { TypedDocumentNode as DocumentNode } from '@graphql-typed-document-node/core';

/**
 * Map of all GraphQL operations in the project.
 *
 * This map has several performance disadvantages:
 * 1. It is not tree-shakeable, so it will include all operations in the project.
 * 2. It is not minifiable, so the string of a GraphQL query will be multiple times inside the bundle.
 * 3. It does not support dead code elimination, so it will add unused operations.
 *
 * Therefore it is highly recommended to use the babel or swc plugin for production.
 * Learn more about it here: https://the-guild.dev/graphql/codegen/plugins/presets/preset-client#reducing-bundle-size
 */
type Documents = {
    "mutation CreateMigration($input: MigrationConfigInput!) {\n  createMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}": typeof types.CreateMigrationDocument,
    "mutation CreateStage($input: StageData!) {\n  createStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}": typeof types.CreateStageDocument,
    "mutation DeleteMigration($input: String!) {\n  deleteMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}": typeof types.DeleteMigrationDocument,
    "mutation RunMigration($edgeId: String!) {\n  runMigration(edgeId: $edgeId) {\n    edgeId\n    source\n    destination\n    copiedFiles\n    copiedDirs\n    tombstonesCopied\n    tombstonesRemoved\n    sourceEntriesRemoved\n    skippedChanged\n    errors\n  }\n}": typeof types.RunMigrationDocument,
    "mutation DeleteStage($input: String!) {\n  deleteStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}": typeof types.DeleteStageDocument,
    "mutation UpdateAnchorPolicy($input: PolicyConfigInput!) {\n  updateAnchorPolicy(input: $input) {\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n  }\n}": typeof types.UpdateAnchorPolicyDocument,
    "mutation UpdateAnchor($input: MountConfigInput!) {\n  updateAnchor(input: $input) {\n    name\n    path\n    tags\n  }\n}": typeof types.UpdateAnchorDocument,
    "mutation UpdateConfig($input: PipelineConfigInput!) {\n  updateConfig(input: $input) {\n    server {\n      port\n      corsOrigins\n    }\n    root {\n      name\n      path\n      tags\n    }\n    anchor {\n      name\n      path\n      tags\n    }\n    anchorPolicy {\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n    }\n    nodes {\n      id\n      mode\n      name\n      path\n      tags\n    }\n    edges {\n      id\n      source\n      destination\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n      actions {\n        actionType\n        parameters\n      }\n    }\n  }\n}": typeof types.UpdateConfigDocument,
    "mutation UpdateMigration($input: MigrationConfigInput!) {\n  updateMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}": typeof types.UpdateMigrationDocument,
    "mutation UpdateRoot($input: MountConfigInput!) {\n  updateRoot(input: $input) {\n    name\n    path\n    tags\n  }\n}": typeof types.UpdateRootDocument,
    "mutation UpdateServer($input: ServerConfigInput!) {\n  updateServer(input: $input) {\n    port\n    corsOrigins\n  }\n}": typeof types.UpdateServerDocument,
    "mutation UpdateStage($input: StageConfigInput!) {\n  updateStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}": typeof types.UpdateStageDocument,
    "query Config {\n  config {\n    server {\n      port\n      corsOrigins\n    }\n    root {\n      name\n      path\n      tags\n    }\n    anchor {\n      name\n      path\n      tags\n    }\n    anchorPolicy {\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n    }\n    nodes {\n      id\n      mode\n      name\n      path\n      tags\n    }\n    edges {\n      id\n      source\n      destination\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n      actions {\n        actionType\n        parameters\n      }\n    }\n  }\n}": typeof types.ConfigDocument,
    "query FilesDirectoryResolved($subpath: String!) {\n  filesDirectoryResolved(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}": typeof types.FilesDirectoryResolvedDocument,
    "query FilesDirectoryStack($subpath: String!) {\n  filesDirectoryStack(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}": typeof types.FilesDirectoryStackDocument,
    "query FilesDirectoryWalk($subpath: String!) {\n  filesDirectoryWalk(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}": typeof types.FilesDirectoryWalkDocument,
    "query FilesDirectory($subpath: String!) {\n  filesDirectory(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}": typeof types.FilesDirectoryDocument,
    "query FilesExist($subpath: String!) {\n  filesExist(subpath: $subpath)\n}": typeof types.FilesExistDocument,
    "query FilesFile($subpath: String!) {\n  filesFile(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}": typeof types.FilesFileDocument,
    "query FilesPath($subpath: String!) {\n  filesPath(subpath: $subpath)\n}": typeof types.FilesPathDocument,
    "query FilesResolveFile($subpath: String!) {\n  filesResolveFile(subpath: $subpath)\n}": typeof types.FilesResolveFileDocument,
    "query FilesStack($subpath: String!) {\n  filesStack(subpath: $subpath)\n}": typeof types.FilesStackDocument,
    "query Filesystems {\n  filesystems {\n    id\n    usedBytes\n    freeBytes\n    totalBytes\n    usedPct\n  }\n}": typeof types.FilesystemsDocument,
    "query Stages {\n  config {\n    root {\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n    anchor {\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n    nodes {\n      id\n      name\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n  }\n}": typeof types.StagesDocument,
    "query Version {\n  version\n}": typeof types.VersionDocument,
};
const documents: Documents = {
    "mutation CreateMigration($input: MigrationConfigInput!) {\n  createMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}": types.CreateMigrationDocument,
    "mutation CreateStage($input: StageData!) {\n  createStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}": types.CreateStageDocument,
    "mutation DeleteMigration($input: String!) {\n  deleteMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}": types.DeleteMigrationDocument,
    "mutation RunMigration($edgeId: String!) {\n  runMigration(edgeId: $edgeId) {\n    edgeId\n    source\n    destination\n    copiedFiles\n    copiedDirs\n    tombstonesCopied\n    tombstonesRemoved\n    sourceEntriesRemoved\n    skippedChanged\n    errors\n  }\n}": types.RunMigrationDocument,
    "mutation DeleteStage($input: String!) {\n  deleteStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}": types.DeleteStageDocument,
    "mutation UpdateAnchorPolicy($input: PolicyConfigInput!) {\n  updateAnchorPolicy(input: $input) {\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n  }\n}": types.UpdateAnchorPolicyDocument,
    "mutation UpdateAnchor($input: MountConfigInput!) {\n  updateAnchor(input: $input) {\n    name\n    path\n    tags\n  }\n}": types.UpdateAnchorDocument,
    "mutation UpdateConfig($input: PipelineConfigInput!) {\n  updateConfig(input: $input) {\n    server {\n      port\n      corsOrigins\n    }\n    root {\n      name\n      path\n      tags\n    }\n    anchor {\n      name\n      path\n      tags\n    }\n    anchorPolicy {\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n    }\n    nodes {\n      id\n      mode\n      name\n      path\n      tags\n    }\n    edges {\n      id\n      source\n      destination\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n      actions {\n        actionType\n        parameters\n      }\n    }\n  }\n}": types.UpdateConfigDocument,
    "mutation UpdateMigration($input: MigrationConfigInput!) {\n  updateMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}": types.UpdateMigrationDocument,
    "mutation UpdateRoot($input: MountConfigInput!) {\n  updateRoot(input: $input) {\n    name\n    path\n    tags\n  }\n}": types.UpdateRootDocument,
    "mutation UpdateServer($input: ServerConfigInput!) {\n  updateServer(input: $input) {\n    port\n    corsOrigins\n  }\n}": types.UpdateServerDocument,
    "mutation UpdateStage($input: StageConfigInput!) {\n  updateStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}": types.UpdateStageDocument,
    "query Config {\n  config {\n    server {\n      port\n      corsOrigins\n    }\n    root {\n      name\n      path\n      tags\n    }\n    anchor {\n      name\n      path\n      tags\n    }\n    anchorPolicy {\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n    }\n    nodes {\n      id\n      mode\n      name\n      path\n      tags\n    }\n    edges {\n      id\n      source\n      destination\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n      actions {\n        actionType\n        parameters\n      }\n    }\n  }\n}": types.ConfigDocument,
    "query FilesDirectoryResolved($subpath: String!) {\n  filesDirectoryResolved(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}": types.FilesDirectoryResolvedDocument,
    "query FilesDirectoryStack($subpath: String!) {\n  filesDirectoryStack(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}": types.FilesDirectoryStackDocument,
    "query FilesDirectoryWalk($subpath: String!) {\n  filesDirectoryWalk(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}": types.FilesDirectoryWalkDocument,
    "query FilesDirectory($subpath: String!) {\n  filesDirectory(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}": types.FilesDirectoryDocument,
    "query FilesExist($subpath: String!) {\n  filesExist(subpath: $subpath)\n}": types.FilesExistDocument,
    "query FilesFile($subpath: String!) {\n  filesFile(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}": types.FilesFileDocument,
    "query FilesPath($subpath: String!) {\n  filesPath(subpath: $subpath)\n}": types.FilesPathDocument,
    "query FilesResolveFile($subpath: String!) {\n  filesResolveFile(subpath: $subpath)\n}": types.FilesResolveFileDocument,
    "query FilesStack($subpath: String!) {\n  filesStack(subpath: $subpath)\n}": types.FilesStackDocument,
    "query Filesystems {\n  filesystems {\n    id\n    usedBytes\n    freeBytes\n    totalBytes\n    usedPct\n  }\n}": types.FilesystemsDocument,
    "query Stages {\n  config {\n    root {\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n    anchor {\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n    nodes {\n      id\n      name\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n  }\n}": types.StagesDocument,
    "query Version {\n  version\n}": types.VersionDocument,
};

/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 *
 *
 * @example
 * ```ts
 * const query = graphql(`query GetUser($id: ID!) { user(id: $id) { name } }`);
 * ```
 *
 * The query argument is unknown!
 * Please regenerate the types.
 */
export function graphql(source: string): unknown;

/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CreateMigration($input: MigrationConfigInput!) {\n  createMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}"): (typeof documents)["mutation CreateMigration($input: MigrationConfigInput!) {\n  createMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation CreateStage($input: StageData!) {\n  createStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}"): (typeof documents)["mutation CreateStage($input: StageData!) {\n  createStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation DeleteMigration($input: String!) {\n  deleteMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}"): (typeof documents)["mutation DeleteMigration($input: String!) {\n  deleteMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}"];

/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation RunMigration($edgeId: String!) {\n  runMigration(edgeId: $edgeId) {\n    edgeId\n    source\n    destination\n    copiedFiles\n    copiedDirs\n    tombstonesCopied\n    tombstonesRemoved\n    sourceEntriesRemoved\n    skippedChanged\n    errors\n  }\n}"): (typeof documents)["mutation RunMigration($edgeId: String!) {\n  runMigration(edgeId: $edgeId) {\n    edgeId\n    source\n    destination\n    copiedFiles\n    copiedDirs\n    tombstonesCopied\n    tombstonesRemoved\n    sourceEntriesRemoved\n    skippedChanged\n    errors\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation DeleteStage($input: String!) {\n  deleteStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}"): (typeof documents)["mutation DeleteStage($input: String!) {\n  deleteStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation UpdateAnchorPolicy($input: PolicyConfigInput!) {\n  updateAnchorPolicy(input: $input) {\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n  }\n}"): (typeof documents)["mutation UpdateAnchorPolicy($input: PolicyConfigInput!) {\n  updateAnchorPolicy(input: $input) {\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation UpdateAnchor($input: MountConfigInput!) {\n  updateAnchor(input: $input) {\n    name\n    path\n    tags\n  }\n}"): (typeof documents)["mutation UpdateAnchor($input: MountConfigInput!) {\n  updateAnchor(input: $input) {\n    name\n    path\n    tags\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation UpdateConfig($input: PipelineConfigInput!) {\n  updateConfig(input: $input) {\n    server {\n      port\n      corsOrigins\n    }\n    root {\n      name\n      path\n      tags\n    }\n    anchor {\n      name\n      path\n      tags\n    }\n    anchorPolicy {\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n    }\n    nodes {\n      id\n      mode\n      name\n      path\n      tags\n    }\n    edges {\n      id\n      source\n      destination\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n      actions {\n        actionType\n        parameters\n      }\n    }\n  }\n}"): (typeof documents)["mutation UpdateConfig($input: PipelineConfigInput!) {\n  updateConfig(input: $input) {\n    server {\n      port\n      corsOrigins\n    }\n    root {\n      name\n      path\n      tags\n    }\n    anchor {\n      name\n      path\n      tags\n    }\n    anchorPolicy {\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n    }\n    nodes {\n      id\n      mode\n      name\n      path\n      tags\n    }\n    edges {\n      id\n      source\n      destination\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n      actions {\n        actionType\n        parameters\n      }\n    }\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation UpdateMigration($input: MigrationConfigInput!) {\n  updateMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}"): (typeof documents)["mutation UpdateMigration($input: MigrationConfigInput!) {\n  updateMigration(input: $input) {\n    id\n    source\n    destination\n    triggers {\n      triggerType\n      parameters\n    }\n    conditions {\n      conditionType\n      parameters\n    }\n    actions {\n      actionType\n      parameters\n    }\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation UpdateRoot($input: MountConfigInput!) {\n  updateRoot(input: $input) {\n    name\n    path\n    tags\n  }\n}"): (typeof documents)["mutation UpdateRoot($input: MountConfigInput!) {\n  updateRoot(input: $input) {\n    name\n    path\n    tags\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation UpdateServer($input: ServerConfigInput!) {\n  updateServer(input: $input) {\n    port\n    corsOrigins\n  }\n}"): (typeof documents)["mutation UpdateServer($input: ServerConfigInput!) {\n  updateServer(input: $input) {\n    port\n    corsOrigins\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "mutation UpdateStage($input: StageConfigInput!) {\n  updateStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}"): (typeof documents)["mutation UpdateStage($input: StageConfigInput!) {\n  updateStage(input: $input) {\n    id\n    mode\n    name\n    path\n    tags\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query Config {\n  config {\n    server {\n      port\n      corsOrigins\n    }\n    root {\n      name\n      path\n      tags\n    }\n    anchor {\n      name\n      path\n      tags\n    }\n    anchorPolicy {\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n    }\n    nodes {\n      id\n      mode\n      name\n      path\n      tags\n    }\n    edges {\n      id\n      source\n      destination\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n      actions {\n        actionType\n        parameters\n      }\n    }\n  }\n}"): (typeof documents)["query Config {\n  config {\n    server {\n      port\n      corsOrigins\n    }\n    root {\n      name\n      path\n      tags\n    }\n    anchor {\n      name\n      path\n      tags\n    }\n    anchorPolicy {\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n    }\n    nodes {\n      id\n      mode\n      name\n      path\n      tags\n    }\n    edges {\n      id\n      source\n      destination\n      triggers {\n        triggerType\n        parameters\n      }\n      conditions {\n        conditionType\n        parameters\n      }\n      actions {\n        actionType\n        parameters\n      }\n    }\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query FilesDirectoryResolved($subpath: String!) {\n  filesDirectoryResolved(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}"): (typeof documents)["query FilesDirectoryResolved($subpath: String!) {\n  filesDirectoryResolved(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query FilesDirectoryStack($subpath: String!) {\n  filesDirectoryStack(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}"): (typeof documents)["query FilesDirectoryStack($subpath: String!) {\n  filesDirectoryStack(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query FilesDirectoryWalk($subpath: String!) {\n  filesDirectoryWalk(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}"): (typeof documents)["query FilesDirectoryWalk($subpath: String!) {\n  filesDirectoryWalk(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query FilesDirectory($subpath: String!) {\n  filesDirectory(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}"): (typeof documents)["query FilesDirectory($subpath: String!) {\n  filesDirectory(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query FilesExist($subpath: String!) {\n  filesExist(subpath: $subpath)\n}"): (typeof documents)["query FilesExist($subpath: String!) {\n  filesExist(subpath: $subpath)\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query FilesFile($subpath: String!) {\n  filesFile(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}"): (typeof documents)["query FilesFile($subpath: String!) {\n  filesFile(subpath: $subpath) {\n    path\n    root\n    subpath\n    tombstone\n    directory\n    size\n    modified\n    checksum\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query FilesPath($subpath: String!) {\n  filesPath(subpath: $subpath)\n}"): (typeof documents)["query FilesPath($subpath: String!) {\n  filesPath(subpath: $subpath)\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query FilesResolveFile($subpath: String!) {\n  filesResolveFile(subpath: $subpath)\n}"): (typeof documents)["query FilesResolveFile($subpath: String!) {\n  filesResolveFile(subpath: $subpath)\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query FilesStack($subpath: String!) {\n  filesStack(subpath: $subpath)\n}"): (typeof documents)["query FilesStack($subpath: String!) {\n  filesStack(subpath: $subpath)\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query Filesystems {\n  filesystems {\n    id\n    usedBytes\n    freeBytes\n    totalBytes\n    usedPct\n  }\n}"): (typeof documents)["query Filesystems {\n  filesystems {\n    id\n    usedBytes\n    freeBytes\n    totalBytes\n    usedPct\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query Stages {\n  config {\n    root {\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n    anchor {\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n    nodes {\n      id\n      name\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n  }\n}"): (typeof documents)["query Stages {\n  config {\n    root {\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n    anchor {\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n    nodes {\n      id\n      name\n      path\n      filesystem\n      totalBytes\n      usedBytes\n    }\n  }\n}"];
/**
 * The graphql function is used to parse GraphQL queries into a document that can be used by GraphQL clients.
 */
export function graphql(source: "query Version {\n  version\n}"): (typeof documents)["query Version {\n  version\n}"];

export function graphql(source: string) {
  return (documents as any)[source] ?? {};
}

export type DocumentType<TDocumentNode extends DocumentNode<any, any>> = TDocumentNode extends DocumentNode<  infer TType,  any>  ? TType  : never;