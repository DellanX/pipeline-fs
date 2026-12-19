# AGENTS.md

## Project
- `pipeline-fs` is a Rust (Axum + async-graphql + s3s) daemon with a Vue 3/Vite UI (`ui/`).
- It presents a cascading overlay filesystem backed by stage directories: `root` (active write cache) -> `anchor` (stage 0) -> configured nodes.
- Config is `config.yaml` (see `config.example.yaml`); runtime state is `AppState` (`src/store/mod.rs`).

## Key concepts
- **Stages/nodes**: `root` and `anchor` are mandatory mounts; additional nodes are `PipelineConfig.nodes`.
- **Edges/migrations**: `PipelineConfig.edges` (`MigrationConfig { id, source, destination, triggers, conditions, actions }`). The fixed ingress edge is root->anchor (`anchor_policy` holds triggers/conditions; no actions).
- **Cascade order**: `PipelineConfig::get_stage_mounts()/get_paths()` resolves order (root, anchor, then graph-reachable nodes; unreachable nodes appended). Overlay reads use this order.
- **Overlay resolution** (`src/services/files.rs`): first matching non-tombstoned entry wins. A tombstone file at a path OR any parent hides lower-stage entries. Tombstone marker path is `<stage>/.pipelinefs/tombstones/<subpath>` (file marker; tombstone dirs are containers, not deletions). Internal `.pipelinefs` is excluded from normal listings.
- **S3** (`src/services/s3/backend.rs`): `default` = aggregated overlay (writable, writes go to root), `root` = direct writable, `anchor`/`stage-*` = read-only. S3 writes/deletes already manage tombstones for overlay semantics.

## Manual migration (implemented)
- GraphQL mutation: `runMigration(edgeId: String!): MigrationRunResult!` (`src/graphql/mutation.rs`).
- `edgeId` is a configured edge id, or the fixed ingress sentinel `root->anchor` (also accepts `anchor`/`ingress`).
- Manual migration **bypasses triggers/rules/conditions/actions**. It is a source-stage -> destination-stage operation.
- UI: “Run now” buttons on edge segments in `ui/src/components/ConfigCard.vue`; store action `ui/src/stores/pipeline.ts`.

### Algorithm / invariants (do not break)
For each physical source entry (real files/dirs excluding `.pipelinefs`, plus tombstone marker files under `.pipelinefs/tombstones`), processed iteratively (children before parent dir removal):

1. **Copy** source entry to destination (same relative path). Files are copied via temp+rename; metadata best-effort.
2. **Verify** destination is present/valid (file exists, type/size match; tombstone marker exists when copied).
3. **Delete source only after verify**. Never remove a stage root directory.

Source-specific rules:
- **Non-root source**: verified entries are removed; empty source dirs are cleaned up.
- **Root source (active S3 write cache)**: per-file safety. Snapshot before copy (dev/inode/size/mtime on Unix); delete source file only if unchanged since snapshot. If changed/new, skip deletion and count `skippedChanged` (next run picks it up). S3 may still write root concurrently.
- **Tombstone markers**: if any real entry at/under the path exists in stages below destination (cascade order), copy marker to destination then delete source marker. If nothing below destination is hidden (boundary/only-copy-for-level-and-lower case), delete both source and destination tombstone markers.

Overlay invariant: deleting a migrated source entry must not change overlay-visible resolution for that path.

## Locking
- Migration locks are per **non-root node** only (`root`/overlay never locked). A non-root node is single-use (source OR destination) for a migration.
- Manual migration takes locks for involved non-root endpoints atomically in deterministic key order; contention fails fast with a clear error.
- Lock state is in-memory and also persisted as `<node>/.pipelinefs/lock.json` (`owner`, acquired/expires, timeout). Owner may extend; expired locks are reclaimable.
- Default timeout: `server.migration_lock_timeout_secs` (default 600s / 10 min). Config field name differs from helper (`migration_lock_timeout()`).
- S3 mutation operations remain exempt (they only mutate root/overlay). Any future non-root writer must use the same node lock.

## Code map
- `src/main.rs` - startup/load config/serve routes.
- `src/store/mod.rs` - `AppState` (config + migration lock manager).
- `src/config/` - config model (`pipeline.rs` has stage resolution helpers).
- `src/services/files.rs` - overlay/tombstone path resolution helpers.
- `src/services/s3/backend.rs` - S3 overlay read/write/delete + tombstone behavior.
- `src/migration/lock.rs` - node lock manager/guards.
- `src/migration/manual.rs` - manual edge migration algorithm.
- `src/graphql/` - schema/queries/mutations (`runMigration`).
- `ui/src/components/ConfigCard.vue` - pipeline graph UI + Run now actions.
- `ui/src/stores/pipeline.ts` - GraphQL mutation calls.

## Dev commands
- Rust: `cargo check`, `cargo test` (devcontainer has toolchain; this environment may not).
- UI: `cd ui && npm run build` (or `npm run dev`). GraphQL codegen: `npm run codegen` (needs backend schema; generated files may be updated manually when offline).

## Gotchas
- `resolve_edge()` returns `(edge_id, source_key, dest_key, source_path, dest_path)`.
- Do not confuse config field `migration_lock_timeout_secs` with method `migration_lock_timeout()`.
- Keep S3/root write-cache behavior intact; root is not a normal “empty after copy” demotion source.
- When changing tombstone logic, preserve parent-tombstone masking semantics and `.pipelinefs` exclusion.
