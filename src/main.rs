// Import the config module
mod config;
mod graphql;
mod payloads;
mod services;
mod router;
mod store;

use std::sync::{Arc, RwLock};

use config::pipeline::PipelineConfig;

use crate::store::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // let cli = Cli::parse();

    // Default to config.toml if no config is specified
    // let loaded_config_result = PipelineConfig::load_or_create(cli.config.get_or_insert("config.toml".to_string()));
    let config = PipelineConfig::load_or_create("config.toml").unwrap();

    println!("pipeline-fs initialized successfully.");
    println!("Stages configured: {:?}", config.nodes.iter().map(|s| &s.path).collect::<Vec<_>>());

    let state = AppState {config: Arc::new(RwLock::new(config.clone())) };
    // Start the HTTP server if a port is specified
    router::serve_routes(
        "config.toml".to_string(), 
        config.server.port.unwrap_or(8080),
        state).await;

    Ok(())
}

// #[cfg(test)]
// mod tests {
//     use std::path::PathBuf;
//     use super::*;

//     fn test_config_path() -> PathBuf {
//         let unique = std::time::SystemTime::now()
//             .duration_since(std::time::UNIX_EPOCH)
//             .unwrap()
//             .as_nanos();
//         std::env::temp_dir().join(format!(
//             "pipeline-fs-config-{}-{unique}.toml",
//             std::process::id()
//         ))
//     }

//     #[tokio::test]
//     async fn config_endpoint_get_returns_current_configuration() {
//         let config_path = test_config_path();
//         std::fs::write(&config_path, "stages = [\"/tmp/stage0\"]\nport = 8080\n").unwrap();

//         let response = warp::test::request()
//             .method("GET")
//             .path("/api/v1/config")
//             .reply(&config_route(config_path.clone()))
//             .await;
//         let config: serde_json::Value = serde_json::from_slice(response.body()).unwrap();

//         assert_eq!(response.status(), StatusCode::OK);
//         assert_eq!(config["stages"][0], "/tmp/stage0");
//         assert_eq!(config["port"], 8080);
//         std::fs::remove_file(config_path).unwrap();
//     }

//     #[tokio::test]
//     async fn config_endpoint_put_persists_configuration() {
//         let config_path = test_config_path();
//         std::fs::write(&config_path, "stages = [\"/tmp/stage0\"]\n").unwrap();
//         let new_config = PipelineConfig::default();

//         let response = warp::test::request()
//             .method("PUT")
//             .path("/api/v1/config")
//             .json(&new_config)
//             .reply(&config_route(config_path.clone()))
//             .await;

//         assert_eq!(response.status(), StatusCode::OK);
//         std::fs::remove_file(config_path).unwrap();
//     }

//     #[tokio::test]
//     async fn config_endpoint_put_rejects_empty_stages() {
//         let config_path = test_config_path();
//         std::fs::write(&config_path, "stages = [\"/tmp/stage0\"]\n").unwrap();
//         let invalid_config = Config {
//             stages: Vec::new(),
//             port: None,
//             mount_point: None,
//         };

//         let response = warp::test::request()
//             .method("PUT")
//             .path("/api/v1/config")
//             .json(&invalid_config)
//             .reply(&config_route(config_path.clone()))
//             .await;

//         assert_eq!(response.status(), StatusCode::BAD_REQUEST);
//         std::fs::remove_file(config_path).unwrap();
//     }

//     #[tokio::test]
//     async fn config_endpoint_is_unavailable_when_disabled() {
//         let config_path = test_config_path();
//         let response = warp::test::request()
//             .method("GET")
//             .path("/api/v1/config")
//             .reply(&config_route(config_path, false))
//             .await;

//         assert_eq!(response.status(), StatusCode::NOT_FOUND);
//     }

//     #[tokio::test]
//     async fn config_endpoint_allows_cors_put_preflight() {
//         let response = warp::test::request()
//             .method("OPTIONS")
//             .path("/api/v1/config")
//             .header("origin", "http://localhost:5173")
//             .header("access-control-request-method", "PUT")
//             .reply(
//                 &config_route(test_config_path()).with(
//                     warp::cors()
//                         .allow_any_origin()
//                         .allow_methods(vec!["GET", "POST", "PUT", "DELETE"])
//                         .allow_headers(vec!["Content-Type", "Authorization"]),
//                 ),
//             )
//             .await;

//         assert_eq!(response.status(), StatusCode::OK);
//         assert!(response
//             .headers()
//             .get("access-control-allow-methods")
//             .unwrap()
//             .to_str()
//             .unwrap()
//             .contains("PUT"));
//     }

//     #[tokio::test]
//     async fn health_reports_config_endpoint_availability() {
//         let response = health_check(true).await.unwrap().into_response();
//         let body = warp::hyper::body::to_bytes(response.into_body())
//             .await
//             .unwrap();
//         let health: serde_json::Value = serde_json::from_slice(&body).unwrap();

//         assert_eq!(health["capabilities"]["configEndpoint"], true);
//         assert_eq!(health["capabilities"]["stagesEndpoint"], true);
//     }

//     #[cfg(unix)]
//     #[tokio::test]
//     async fn stages_endpoint_reports_directory_and_filesystem_space() {
//         let config_path = test_config_path();
//         let stage_path = config_path.with_extension("stage");
//         std::fs::create_dir_all(stage_path.join("nested")).unwrap();
//         std::fs::write(stage_path.join("first"), b"1234").unwrap();
//         std::fs::write(stage_path.join("nested/second"), b"567890").unwrap();
//         let config = PipelineConfig::default();
//         std::fs::write(&config_path, toml::to_string(&config).unwrap()).unwrap();

//         let response = warp::test::request()
//             .method("GET")
//             .path("/api/v1/stages")
//             .reply(&stages_route(config_path.clone()))
//             .await;
//         let stages: serde_json::Value = serde_json::from_slice(response.body()).unwrap();

//         assert_eq!(response.status(), StatusCode::OK);
//         assert_eq!(stages["stages"][0]["index"], 0);
//         assert!(stages["stages"][0]["totalBytes"].as_u64().unwrap() > 0);
//         assert!(stages["stages"][0]["usedBytes"].as_u64().is_some());
//         assert!(stages["stages"][0]["availableBytes"].as_u64().is_some());
//         let directory_bytes = stages["stages"][0]["directoryBytes"].as_u64().unwrap();
//         assert!(directory_bytes > 0);
//         assert_eq!(stages["stages"][0]["fileCount"], 2);
//         assert_eq!(
//             stages["stages"][0]["effectiveCapacityBytes"]
//                 .as_u64()
//                 .unwrap(),
//             stages["stages"][0]["totalBytes"].as_u64().unwrap()
//                 - stages["stages"][0]["usedBytes"].as_u64().unwrap()
//                 + directory_bytes
//         );
//         assert!(stages["stages"][0]["error"].is_null());
//         assert!(stages["stages"][0]["directoryError"].is_null());
//         assert!(stages["stages"][0]["filesystemId"].as_u64().is_some());
//         assert_eq!(stages["ioDirectory"]["directoryBytes"], directory_bytes);
//         assert_eq!(stages["ioDirectory"]["fileCount"], 2);
//         assert_eq!(
//             stages["ioDirectory"]["effectiveCapacityBytes"]
//                 .as_u64()
//                 .unwrap(),
//             stages["ioDirectory"]["totalBytes"].as_u64().unwrap()
//                 - stages["ioDirectory"]["usedBytes"].as_u64().unwrap()
//                 + directory_bytes
//         );
//         assert_eq!(
//             stages["ioDirectory"]["filesystemId"],
//             stages["stages"][0]["filesystemId"]
//         );
//         assert_eq!(stages["totalCapacity"]["filesystemCount"], 1);
//         assert_eq!(
//             stages["totalCapacity"]["totalBytes"],
//             stages["stages"][0]["totalBytes"]
//         );
//         assert_eq!(stages["directoryUsage"]["configuredDirectoryCount"], 1);
//         assert_eq!(stages["directoryUsage"]["scannedDirectoryCount"], 1);
//         assert_eq!(stages["directoryUsage"]["totalBytes"], directory_bytes);
//         assert_eq!(stages["directoryUsage"]["fileCount"], 2);
//         std::fs::remove_file(config_path).unwrap();
//         std::fs::remove_dir_all(stage_path).unwrap();
//     }
// }
