export type PipelineConfig = {
    server: ServerConfig;
    root: MountConfig;
    anchor: MountConfig;
    anchor_policy: PolicyConfig;
    nodes: StageConfig[];
    edges: MigrationConfig[];
}

export type ServerConfig = {
    port: number;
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
    source: string;
    actions: ActionConfig[];
}

export type PolicyConfig = {
    triggers: TriggerConfig[];
    conditions: ConditionConfig[];
}

export type TriggerConfig = {
    trigger_type: string;
    parameters: Record<string, string>;
}

export type ConditionConfig = {
    condition_type: string;
    parameters: Record<string, string>;
}

export type ActionConfig = {
    action_type: string;
    parameters: Record<string, string>;
}
