export type PipelineConfig = {
    server: ServerConfig;
    root: MountConfig;
    anchor: MountConfig;
    anchorPolicy: PolicyConfig;
    nodes: StageConfig[];
    edges: MigrationConfig[];
}

export type ServerConfig = {
    port: number | null;
}

export type StageConfig = MountConfig & {
    id: string;
    mode: string;
}

export type MountConfig = {
    path: string;
    name: string;
    tags: string[];
}

export type MigrationConfig = PolicyConfig & {
    id: string;
    source: string;
    actions: ActionConfig[];
}

export type PolicyConfig = {
    triggers: TriggerConfig[];
    conditions: ConditionConfig[];
}

export type TriggerConfig = {
    triggerType?: string | null;
    parameters?: unknown;
}

export type ConditionConfig = {
    conditionType?: string | null;
    parameters?: unknown;
}

export type ActionConfig = {
    actionType?: string | null;
    parameters?: unknown;
}
