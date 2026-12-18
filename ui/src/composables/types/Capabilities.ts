export interface Capabilities {
  configEndpoint?: boolean;
  graphV1?: boolean;
  s3?: boolean;
  // Legacy/optional flags (not currently reported by the backend)
  healthEndpoint?: boolean;
  stagesEndpoint?: boolean;
  filesEndpoint?: boolean;
  migrateEndpoint?: boolean;
  eventsEndpoint?: boolean;
  policiesEndpoint?: boolean;
}
