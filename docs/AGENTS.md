# Repository Guide

## Project shape

- **Frontend:** Vue 3 (Composition API) + TypeScript built with Vite and packaged as a Tauri v2 desktop application.
  - Entry point: `src/main.ts`. Primary shell: `src/App.vue`.
  - Views & Inspectors: Table view (`src/components/table/PersonTableView.vue`), Canvas tree (`src/components/tree/TreeCanvasView.vue`), 3-tab Details drawer (`src/components/details/PersonDetailsDrawer.vue` + `src/components/details/PersonGedcom7Tabs.vue` + `src/utils/sanitizeGedcomHtml.ts`), Design studio (`src/components/DesignTree.vue`), 5-tab Statistics (`src/components/stats/StatisticsView.vue`, `DemographicsTab.vue` incl. `D3LivingTimelineChart.vue`, `VisualizationsTab.vue` with 8 D3 charts), Research assistant (`src/components/research/ResearchAssistantView.vue`), Export hub (`src/components/ExportView.vue`), User Guide window (`src/components/UserGuideWindow.vue` + `scripts/vite-plugin-user-guide.ts`), Global viewport-aware tooltip (`src/components/common/GlobalTooltip.vue`).
  - AI & MCP UI: AI Layout Exchange modal (`src/components/modals/AiLayoutExchangeModal.vue`), AI Suggestion Basket / Staging review modal (`src/components/modals/AiStagingReviewModal.vue`), Local AI / Ollama settings pane (`src/components/modals/LocalAiSettingsPane.vue`), MCP server settings pane (`src/components/modals/McpSettingsPane.vue`).
  - Core composables & domain: `src/composables/usePersons.ts` (Entity state & mutations), `src/composables/useLineageBranches.ts` + `src/domain/lineage/branchHierarchy.ts` (Central branches & sub-branches), `src/domain/lineage/nameNormalization.ts` (Genealogical name normalization), `src/composables/useShortestPath.ts` (BFS/A* pathfinding), `src/composables/useStatistics.ts` + `src/composables/useVisualStatistics.ts` (D3 statistics, Living Relatives timeline & 8 visual analytics charts), `src/composables/useDateFormat.ts` (Date formatting & GEDCOM normalization), `src/composables/useDesignStudioStore.ts` + `src/domain/design/*` (Design Studio layout, edge routing & scene graph), `src/utils/latexAst.ts` + `src/utils/latexExport.ts` (AST-based 2+1 LaTeX book generation), `src/viewer/*` + `src/components/export/MobileShareExportPane.vue` (Zero-Knowledge AES-256-GCM `.lgview` codec, privacy filter, Relationship Finder, 2D QR scanner & standalone offline PWA viewer).
  - Localization: `src/locales/de.json`, `en.json`, `fr.json`, and `pt.json`, registered in `src/locales/registry.ts` and configured in `src/i18n.ts` (verified via `npm run check:locales`).
- **Backend:** Rust 2024 / Tauri v2 application located in `src-tauri/`.
  - Main & command router: `src-tauri/src/lib.rs` (registered IPC commands, AppState mutex holding active SQLite connection, storage, `last_active_tree` & peer-sync state).
  - Persistence & schema: `src-tauri/src/db.rs` (schema definition, idempotent GEDCOM 7.0 & Design v3 migrations, Henry-code utilities) and `src-tauri/src/design_repo.rs` (Design v2/v3 documents, media assets, AES-256-GCM `.lgproj` bundles).
  - Domain services:
    - `src-tauri/src/gedcom_core.rs` & `src-tauri/src/parser.rs`: Atomic full GEDCOM 5.5–7.0.x & GEDZIP `.gdz` parser/import (including `person_names`, `associations`, `external_ids`, `RESN`, `PEDI`/`STAT`, `NO` assertions, unmarried `NO MARR`).
    - `src-tauri/src/gedcom_date.rs`: Multilingual GEDCOM date parsing and normalization (including `DATE` + `PHRASE`).
    - `src-tauri/src/gedcom_import_merge.rs`: 3-way differential GEDCOM staging, heuristic scoring, conflict diff & merge (with `RESN: LOCKED` protection).
    - `src-tauri/src/gedcom_export.rs`: Scoped GEDCOM 7.0 & GEDZIP `.gdz` export (All, Descendants, Ancestors, SpecificList).
    - `src-tauri/src/csv_export.rs`: Scoped CSV export with UTF-8 BOM and delimiter selection.
    - `src-tauri/src/design_solver.rs` & `src-tauri/src/design_router.rs`: Backend contour placement solver and orthogonal A* connector router with line-bridge detection.
    - `src-tauri/src/design_ai_bridge.rs` & `src-tauri/src/design_ai_local.rs`: Zero-PII `.lgai.json` layout exchange bridge, pseudonym token map, and loopback-only local AI (Ollama) integration.
    - `src-tauri/src/mcp_config.rs`, `src-tauri/src/mcp_data_layer.rs`, `src-tauri/src/mcp_server.rs`, `src-tauri/src/mcp_docs.rs`, `src-tauri/src/mcp_staging.rs`, `src-tauri/src/mcp_analytics.rs`, `src-tauri/src/mcp_chronicle.rs`: Local loopback-only MCP server (`127.0.0.1`), client profiles & SHA-256 bearer tokens (stored in `mcp_config.json` outside `<tree>.db`), privacy-tier gatekeeper (`Tier 0`–`Tier 3`), audit log, human-in-the-loop staging basket (`ai_draft`), analytics, chronicle dossier tools, and `Tier 0` embedded documentation/use-case/troubleshooting resources (`docs/ai-context/*.json`).
    - `src-tauri/src/research.rs`: Rule-based genealogical gap detection, archive link generator, priority scoring, and Island Finder.
- **Data storage:** Isolated SQLite databases (`<tree_name>.db`, `-wal`, `-shm`) stored locally in the OS application data directory (`AppState.app_dir`).

## Commands

- `npm run dev`: Starts the Vite development server.
- `npm run check:locales`: Verifies key parity across all locale files (`de`, `en`, `fr`, `pt`).
- `npm run check:guide`: Verifies section parity, glossary anchors, and internal links across `docs/user-guide/USER_GUIDE.<locale>.md`.
- `npm run build:viewer`: Builds the standalone Zero-Knowledge PWA viewer (`dist-viewer/`) and syncs the embedded web-viewer bundle to `public/viewer-bundle/` for static `.zip` package exports.
- `npm run licenses:generate`: Regenerates `THIRD_PARTY_LICENSES.txt` from dependencies.
- `npm run build`: Runs locale parity check, user guide check, standalone viewer build & sync (`build:viewer`), TypeScript verification (`vue-tsc --noEmit`), and creates the frontend production bundle.
- `npm run tauri dev`: Runs the full Tauri desktop application in development mode.
- `cargo check --manifest-path src-tauri/Cargo.toml`: Type-checks the Rust backend.
- `cargo test --manifest-path src-tauri/Cargo.toml`: Runs the Rust automated unit/integration test suite.

Tauri's configured build hooks run `npm run build` before packaging. Use the existing package scripts and Rust toolchain; do not introduce a second build system.

## Change guidance

### Codebase & Architecture
- **IPC & Payloads:** Keep frontend and backend command names and serialized payloads in exact sync when modifying or adding Tauri commands.
- **Database integrity:** Keep all SQLite schema definitions and runtime migrations centralized in `src-tauri/src/db.rs`. Always preserve `PRAGMA foreign_keys = ON;` and `PRAGMA journal_mode = WAL;`.
- **Windows Filelock Safety:** When disconnecting or deleting databases, always flush WAL (`wal_checkpoint(TRUNCATE)`) and swap the active connection to in-memory before file removal to prevent Windows sharing violations.
- **Transaction Safety:** GEDCOM full imports clear and replace records in the active tree inside a single database transaction. GEDCOM merge operations must also run atomically.
- **Localization:** Never hardcode user-facing strings in Vue templates. Always add keys to all locale files (`src/locales/de.json`, `en.json`, `fr.json`, `pt.json`) and verify with `npm run check:locales`.
- **Scope Discipline:** Keep changes strictly scoped to the task. Do not edit generated files under `src-tauri/gen/` or build output.

### ALM Documentation Maintenance
Whenever code modifications introduce, change, or deprecate functional capabilities, schema fields, Tauri commands, or UI workflows, you **MUST** update the ALM documentation suite to keep traceability intact:

1. **`REQ.md` (Requirements):**
   - Add or update the corresponding requirement (`REQ-<DOMÄNE>-<NR>`).
   - Specify the business value, acceptance criteria, and business rules.
2. **`SPEC.md` (Specifications):**
   - Map the requirement to a technical specification (`SPEC-<DOMÄNE>-<NR> -> REQ-...`).
   - Document the architectural layer, affected files, data flow, structs/composables, and algorithms.
3. **`Architecture.md` (Architecture & Traceability Matrix):**
   - Update the Traceability Matrix (`REQ-ID` | `Requirement` | `SPEC-ID` | `Layer` | `Source Files`).
   - If architectural tiers, IPC bridges, or DB entities change, update the Mermaid component or ER diagrams.
4. **`TEST_CASES.md` (Test & Quality):**
   - Add or adapt the test case (`TC-<DOMÄNE>-<NR>`).
   - Maintain the end-to-end matrix (`REQ-ID` -> `SPEC-ID` -> `TC-ID`) with test type and coverage level.
5. **`docs/user-guide/USER_GUIDE.<locale>.md` (Multilingual User Manual) & `docs/ai-context/*.json`:**
   - Leading source is `docs/user-guide/USER_GUIDE.de.md`. If the change affects visible functionality or user workflows, document it in clear, non-technical language following the three-part structure: *What does it do?*, *How do I use it?*, and *What is the result?*, and update `docs/user-guide/USER_GUIDE.en.md` (and any additional guide translations) in sync. Verify with `npm run check:guide`.
   - Keep `docs/ai-context/{use_cases,app_troubleshooting,ui_glossary}.json` (embedded by `src-tauri/src/mcp_docs.rs`) aligned with any renamed guide headings or new user workflows.

### Software Bill of Materials (SBOM) Maintenance
- The project maintains a CycloneDX 1.7 Software Bill of Materials in `docs/sbom-cyclonedx.json` (generated via Syft from `package-lock.json` and `src-tauri/Cargo.lock`).
- **Trigger:** Whenever dependencies are added, updated, or removed in `package.json` / `package-lock.json` or `src-tauri/Cargo.toml` / `src-tauri/Cargo.lock`:
  - Regenerate or update `docs/sbom-cyclonedx.json` using Syft (`syft dir:. -o cyclonedx-json=docs/sbom-cyclonedx.json`) or an equivalent CycloneDX generator.
  - If Syft is not installed in the local environment, update `docs/sbom-cyclonedx.json` metadata/components or note the pending SBOM regeneration in your change summary.
