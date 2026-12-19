use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::{
    migration::MigrationConfig, mount::MountConfig, policy::PolicyConfig, server::ServerConfig, stage::{StageConfig, StageData}
};

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
    InputObject,
)]
#[graphql(input_name = "PipelineConfigInput")]
pub struct PipelineConfig {
    pub server: ServerConfig,
    pub root: MountConfig,
    pub anchor: MountConfig,
    pub anchor_policy: PolicyConfig,
    pub nodes: Vec<StageConfig>,
    pub edges: Vec<MigrationConfig>,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            root: MountConfig::from_id("root".to_string()),
            anchor: MountConfig::from_id("anchor".to_string()),
            anchor_policy: PolicyConfig::default(),
            nodes: vec![],
            edges: vec![],
        }
    }
}

impl PipelineConfig {
    pub fn load_or_create(config_path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        if config_path.exists() {
            let contents = std::fs::read_to_string(config_path)?;
            let mut config: PipelineConfig = serde_yaml::from_str(&contents)?;
            config.normalize();
            Ok(config)
        } else {
            // Create default config
            let default_config = Self::default();
            let serialized = serde_yaml::to_string(&default_config)?;
            std::fs::write(config_path, serialized)?;
            Ok(default_config)
        }
    }

    /// Normalize legacy/deprecated config shapes (e.g. actions -> post_actions).
    pub fn normalize(&mut self) {
        self.edges = self.edges.drain(..).map(|e| e.normalized()).collect();
    }

    pub fn save(&self, config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let mut normalized = self.clone();
        normalized.normalize();
        let serialized = serde_yaml::to_string(&normalized)?;
        std::fs::write(config_path, serialized)?;
        Ok(())
    }

    /// Returns stage mounts in cascade order.
    ///
    /// The order follows the migration edges instead of the node array. The
    /// root and anchor are always present, with the ingress edge from root to
    /// anchor treated as the first edge. Nodes that are not reachable from the
    /// root are appended afterwards in configuration order so their data is
    /// still resolvable.
    pub fn get_stage_mounts(&self) -> Vec<MountConfig> {
        let adjacency = self.migration_adjacency();
        let mut visited = HashSet::new();
        let mut mounts = Vec::new();

        self.visit_stage("root", &adjacency, &mut visited, &mut mounts);

        for node in &self.nodes {
            self.visit_stage(&node.id, &adjacency, &mut visited, &mut mounts);
        }

        mounts
    }

    pub fn get_paths(&self) -> Vec<PathBuf> {
        self.get_stage_mounts().iter().map(|m| PathBuf::from(&m.path)).collect()
    }

    /// Builds an adjacency list keyed by canonical stage identifiers.
    fn migration_adjacency(&self) -> HashMap<String, Vec<String>> {
        let mut adjacency: HashMap<String, Vec<String>> = HashMap::new();

        // Root to anchor is the mandatory ingress edge.
        adjacency
            .entry("root".to_string())
            .or_default()
            .push("anchor".to_string());

        for edge in &self.edges {
            let source = self.resolve_stage_key(&edge.source);
            let destination = self.resolve_stage_key(&edge.destination);

            if let (Some(source), Some(destination)) = (source, destination) {
                adjacency.entry(source).or_default().push(destination);
            }
        }

        adjacency
    }

    /// Resolves a configured source/destination identifier to a canonical key.
    ///
    /// Edges may refer to nodes by id, name, or path. Core stages also accept
    /// their conventional names (`root`, `anchor`, `stage_0`).
    pub fn resolve_stage_key(&self, key: &str) -> Option<String> {
        let key = key.trim();

        if key.is_empty() {
            return None;
        }

        if key == "root"
            || key == "null"
            || key == "stage_null"
            || key == self.root.name
            || key == self.root.path
        {
            return Some("root".to_string());
        }

        if key == "anchor"
            || key == "stage_0"
            || key == "stage0"
            || key == self.anchor.name
            || key == self.anchor.path
        {
            return Some("anchor".to_string());
        }

        self.nodes
            .iter()
            .find(|node| key == node.id || key == node.name || key == node.path)
            .map(|node| node.id.clone())
    }

    pub fn mount_for_key(&self, key: &str) -> Option<MountConfig> {
        match key {
            "root" => Some(self.root.clone()),
            "anchor" => Some(self.anchor.clone()),
            _ => self
                .nodes
                .iter()
                .find(|node| node.id == key)
                .map(StageConfig::mount_config),
        }
    }

    fn visit_stage(
        &self,
        key: &str,
        adjacency: &HashMap<String, Vec<String>>,
        visited: &mut HashSet<String>,
        mounts: &mut Vec<MountConfig>,
    ) {
        if !visited.insert(key.to_string()) {
            return;
        }

        let Some(mount) = self.mount_for_key(key) else {
            return;
        };

        mounts.push(mount);

        if let Some(destinations) = adjacency.get(key) {
            for destination in destinations {
                self.visit_stage(destination, adjacency, visited, mounts);
            }
        }
    }

    pub fn update_server(&mut self, server: ServerConfig) -> ServerConfig {
        self.server = server.clone();
        server
    }

    pub fn update_root(&mut self, root: MountConfig) -> MountConfig {
        self.root = root.clone();
        root
    }

    pub fn update_anchor(&mut self, anchor: MountConfig) -> MountConfig {
        self.anchor = anchor.clone();
        anchor
    }

    pub fn update_anchor_policy(&mut self, policy: PolicyConfig) -> PolicyConfig {
        self.anchor_policy = policy.clone();
        policy
    }

    pub fn create_stage(&mut self, data: StageData) -> StageConfig {
        let id = Uuid::new_v4().to_string();
        let config = data.to_config(id.clone());
        self.nodes.push(config.clone());
        config
    }

    pub fn update_stage(
        &mut self,
        data: StageConfig,
    ) -> Option<StageConfig> {
        let node = self
            .nodes
            .iter_mut()
            .find(|n| n.id == data.id)?;

        *node = data.clone();

        Some(data)
    }

    pub fn update_migration(
        &mut self,
        data: MigrationConfig,
    ) -> Option<MigrationConfig> {
        let data = data.normalized();
        let edge = self
            .edges
            .iter_mut()
            .find(|n| n.id == data.id)?;

        *edge = data.clone();

        Some(data)
    }


    pub fn create_migration(&mut self, data: MigrationConfig) -> MigrationConfig {
        let data = data.normalized();
        self.edges.push(data.clone());
        data
    }
    
    pub fn delete_stage(
        &mut self,
        id: String,
    ) -> Option<StageConfig> {
        let idx = self
            .nodes
            .iter()
            .position(|n| n.id == id)?;

        Some(self.nodes.remove(idx))
    }
    
    pub fn delete_migration(
        &mut self,
        id: String,
    ) -> Option<MigrationConfig> {
        let idx = self
            .edges
            .iter()
            .position(|n| n.id == id)?;

        Some(self.edges.remove(idx))
    }

    /// Validates that all move actions have target_stage >= current stage number
    /// This ensures write cache stability and prevents backward writes
    pub fn validate_stage_constraints(&self) -> Result<(), String> {
        // In a real implementation, this would check each action's target_stage 
        // against the current stage number. For now, just return Ok as the validation
        // logic would need to be implemented in the actual pipeline execution code.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pipeline_configs_eq(expected: &PipelineConfig, actual: &PipelineConfig) {
        // Verify they match
        assert_eq!(expected.server.port, actual.server.port);
        assert_mount_configs_eq(&expected.root, &actual.root);
        assert_mount_configs_eq(&expected.anchor, &actual.anchor);
        assert_policy_configs_eq(&expected.anchor_policy, &actual.anchor_policy);

        for(i, stage) in expected.nodes.iter().enumerate() {
            assert_stage_configs_eq(stage, &actual.nodes[i]);
        }
        for(i, migration) in expected.edges.iter().enumerate() {
            assert_migration_configs_eq(migration, &actual.edges[i]);
        }
    }

    fn assert_mount_configs_eq(expected: &MountConfig, actual: &MountConfig) {
        assert_eq!(expected.path, actual.path);
        assert_eq!(expected.name, actual.name);
        for (n, tag) in expected.tags.iter().enumerate() {
            assert_eq!(tag.to_string(), actual.tags[n]);
        }
    }

    fn assert_stage_configs_eq(expected: &StageConfig, actual: &StageConfig) {
        assert_eq!(expected.id, actual.id);
        assert_eq!(expected.mode, actual.mode);
        assert_mount_configs_eq(&expected.mount_config(), &actual.mount_config());
    }

    fn assert_policy_configs_eq(expected: &PolicyConfig, actual: &PolicyConfig) {
        for(i, trigger) in expected.triggers.iter().enumerate() {
            assert_eq!(trigger.trigger_type, actual.triggers[i].trigger_type);
            assert_eq!(trigger.parameters, actual.triggers[i].parameters);
        }
        for(i, condition) in expected.conditions.iter().enumerate() {
            assert_eq!(condition.condition_type, actual.conditions[i].condition_type);
            assert_eq!(condition.parameters, actual.conditions[i].parameters);
        }
    }

    fn assert_migration_configs_eq(expected: &MigrationConfig, actual: &MigrationConfig) {
        assert_eq!(expected.source, actual.source);
        assert_eq!(expected.destination, actual.destination);
        assert_policy_configs_eq(&expected.policy(), &actual.policy());
        
        for(i, action) in expected.actions.iter().enumerate() {
            assert_eq!(action.action_type, actual.actions[i].action_type);
            assert_eq!(action.parameters, actual.actions[i].parameters);
        }
    }

    fn migration(source: &str, destination: &str) -> MigrationConfig {
        MigrationConfig {
            id: format!("{source}->{destination}"),
            source: source.to_string(),
            destination: destination.to_string(),
            ..MigrationConfig::default()
        }
    }

    #[test]
    fn test_mount_config_from_id() {
        let config = MountConfig::from_id("test".to_string());

        assert_eq!("test", config.name);
        assert_eq!("/opt/pipelinefs/test", config.path);
        assert_eq!(0, config.tags.iter().count());
    }
    
    #[test]
    fn test_migration_from_id() {
        let config = MigrationConfig::from_id("source".to_string());
        
        assert_eq!("source", config.source);
        assert_eq!("", config.destination);
        assert_eq!(0, config.triggers.iter().count());
        assert_eq!(0, config.conditions.iter().count());
        assert_eq!(0, config.actions.iter().count());
    }

    #[test]
    fn test_migration_policy() {
        let config = MigrationConfig::from_id("source".to_string());

        assert_policy_configs_eq(&PolicyConfig::default(), &config.policy());
    }

    #[test]
    fn test_stage_config_from_id() {
        let config = StageConfig::from_id("alpha".to_string());

        assert_eq!("alpha", config.id);
        assert_eq!("stage", config.mode);
        assert_eq!("/opt/pipelinefs/alpha", config.path);
        assert_eq!("alpha", config.name);
        assert_eq!(0, config.tags.iter().count());
    }

    #[test]
    fn test_stage_config_mount_config() {
        let config = StageConfig::from_id("some-id".to_string());

        assert_mount_configs_eq(&MountConfig::from_id("some-id".to_string()), &config.mount_config());
    }

    #[test]
    fn test_config_serialization() {
        let original_config = PipelineConfig::default();
        
        // Serialize to YAML string
        let yaml_string = serde_yaml::to_string(&original_config).unwrap();
        
        // Deserialize back from YAML string
        let deserialized_config: PipelineConfig = serde_yaml::from_str(&yaml_string).unwrap();
        
        // Verify they match
        assert_pipeline_configs_eq(&original_config, &deserialized_config);
    }

    #[test]
    fn test_config_file_load_save() {
        // Create a temporary config file
        let temp_config = Path::new("temp_test_config.yaml");
        
        // Load or create default config
        let config = PipelineConfig::load_or_create(temp_config.clone()).unwrap();
        
        // Save it back to disk
        config.save(temp_config.clone()).unwrap();
        
        // Load it again
        let loaded_config = PipelineConfig::load_or_create(temp_config.clone()).unwrap();
        
        // Verify they match
        assert_pipeline_configs_eq(&config, &loaded_config);

        // Clean up
        std::fs::remove_file(temp_config).unwrap();
    }

    #[test]
    fn test_config_get_stage_mounts() {
        let mut config = PipelineConfig::default();

        config.nodes.push(StageConfig::from_id("some-id".to_string()));

        let mounts = config.get_stage_mounts();

        assert_mount_configs_eq(&config.root, &mounts[0]);
        assert_mount_configs_eq(&config.anchor, &mounts[1]);
        assert_mount_configs_eq(&MountConfig::from_id("some-id".to_string()), &mounts[2]);     
    }

    #[test]
    fn test_stage_mounts_follow_edge_traversal() {
        let mut config = PipelineConfig::default();

        // Deliberately list the nodes out of pipeline order.
        config.nodes = vec![
            StageConfig::from_id("stage_c".to_string()),
            StageConfig::from_id("stage_a".to_string()),
            StageConfig::from_id("stage_b".to_string()),
        ];
        config.edges = vec![
            migration("stage_a", "stage_b"),
            migration("stage_0", "stage_a"),
            migration("stage_b", "stage_c"),
        ];

        let paths = config.get_paths();

        assert_eq!(
            paths,
            vec![
                PathBuf::from(&config.root.path),
                PathBuf::from(&config.anchor.path),
                PathBuf::from("/opt/pipelinefs/stage_a"),
                PathBuf::from("/opt/pipelinefs/stage_b"),
                PathBuf::from("/opt/pipelinefs/stage_c"),
            ]
        );
    }

    #[test]
    fn test_stage_mounts_include_unreachable_nodes_last() {
        let mut config = PipelineConfig::default();

        config.nodes = vec![
            StageConfig::from_id("connected".to_string()),
            StageConfig::from_id("detached".to_string()),
        ];
        config.edges = vec![migration("anchor", "connected")];

        let paths = config.get_paths();

        assert_eq!(
            paths,
            vec![
                PathBuf::from(&config.root.path),
                PathBuf::from(&config.anchor.path),
                PathBuf::from("/opt/pipelinefs/connected"),
                PathBuf::from("/opt/pipelinefs/detached"),
            ]
        );
    }
}
