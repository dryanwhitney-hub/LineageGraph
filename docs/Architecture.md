# System Architecture & Traceability Matrix (Architecture)

**System:** LineageGraph  
**Document Version:** 3.5.0  
**Status:** Released As-Is State  
**Date:** December 29, 2026  
**Referenced Documents:** [REQ.md](./REQ.md), [SPEC.md](./SPEC.md)

---

## 1. System Architecture & Tech Stack

LineageGraph is built on a hybrid desktop architecture (Tauri v2) that combines a lightweight, reactive web frontend with a high-performance, memory-safe Rust backend.

### 1.1 Layer Overview

```
+-------------------------------------------------------------------------+
|                    Presentation Layer (Frontend)                        |
|  Vue 3 (Composition API) | TypeScript | Canvas/SVG & D3.js | Vue-I18n   |
+-------------------------------------------------------------------------+
                                    |
            IPC Bridge: @tauri-apps/api/core::invoke() (JSON-RPC)
            System Plugins: @tauri-apps/plugin-dialog, plugin-opener
                                    v
+-------------------------------------------------------------------------+
|                   Application Layer (Rust Backend)                      |
|  Tauri v2 Commands | Mutex State | petgraph | Tera | aes-gcm | axum 0.8 |
|  Loopback-only Local AI (Ollama 127.0.0.1) & MCP Server (Tier 0–3)      |
+-------------------------------------------------------------------------+
                                    |
                           rusqlite (WAL Mode)
                                    v
+-------------------------------------------------------------------------+
|                    Data Persistence Layer (Filesystem)                  |
|  Isolated SQLite databases (*.db) in local AppData or target folder     |
+-------------------------------------------------------------------------+
```

---

## 2. Traceability Matrix

The following matrix maps the end-to-end connection between business requirements ([REQ.md](./REQ.md)), technical specifications ([SPEC.md](./SPEC.md)), architectural layers, and concrete source files:

| REQ-ID | Business Requirement | SPEC-ID | Layer | Affected Source Files (Frontend & Backend) |
| :--- | :--- | :--- | :--- | :--- |
| **[REQ-TRM-001](./REQ.md#req-trm-001-multi-tree-management--switching)** | Multi-Tree Management & Switching | [SPEC-TRM-001](./SPEC.md#spec-trm-001---req-trm-001) | Backend / Composable / UI | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/composables/usePersons.ts`](../src/composables/usePersons.ts), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue) |
| **[REQ-TRM-002](./REQ.md#req-trm-002-two-step-safe-deletion-with-file-lock-protection)** | 2-Step Safe Deletion with Process Guard | [SPEC-TRM-002](./SPEC.md#spec-trm-002---req-trm-002) | Backend / UI Modal / State | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/modals/DeleteTreeModal.vue`](../src/components/modals/DeleteTreeModal.vue) |
| **[REQ-TRM-003](./REQ.md#req-trm-003-automatic-fallback--empty-state-handling)** | Empty-State Handling & Fallback | [SPEC-TRM-003](./SPEC.md#spec-trm-003---req-trm-003) | Backend / App Orchestration | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/App.vue`](../src/App.vue), [`src/components/modals/GedcomImportModal.vue`](../src/components/modals/GedcomImportModal.vue) |
| **[REQ-TRM-004](./REQ.md#req-trm-004-application-updates-version-checks--multilingual-user-guide)** | App Updates, Version Checks & Guide | [SPEC-TRM-004](./SPEC.md#spec-trm-004---req-trm-004) | Backend / IPC / Composable / Modal / Guide | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/composables/useAppUpdater.ts`](../src/composables/useAppUpdater.ts), [`src/utils/releaseNotes.ts`](../src/utils/releaseNotes.ts), [`src/components/modals/UpdateConfirmModal.vue`](../src/components/modals/UpdateConfirmModal.vue), [`src/components/modals/WhatsNewModal.vue`](../src/components/modals/WhatsNewModal.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue), [`src/components/UserGuideWindow.vue`](../src/components/UserGuideWindow.vue), [`scripts/vite-plugin-user-guide.ts`](../scripts/vite-plugin-user-guide.ts), [`src/App.vue`](../src/App.vue) |
| **[REQ-TRM-005](./REQ.md#req-trm-005-configurable-storage-location--peer-synchronization)** | Storage Location & Peer Synchronization | [SPEC-TRM-005](./SPEC.md#spec-trm-005---req-trm-005) | Backend Storage / Peer Polling / Settings | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue), [`src/App.vue`](../src/App.vue) |
| **[REQ-TRM-006](./REQ.md#req-trm-006-local-tree-backups--full-database-archive)** | Local Tree Backups & Full Archive | [SPEC-TRM-006](./SPEC.md#spec-trm-006---req-trm-006) | Backend Backup / Settings | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue) |
| **[REQ-DAT-001](./REQ.md#req-dat-001-person-entry--incremental-xref-generation)** | Person Entry & Incremental XREF Gen | [SPEC-DAT-001](./SPEC.md#spec-dat-001---req-dat-001) | Backend DB / UI Modal / Composable | [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/modals/AddPersonModal.vue`](../src/components/modals/AddPersonModal.vue) |
| **[REQ-DAT-002](./REQ.md#req-dat-002-tabular-batch-editing--validation-engine)** | Tabular Batch Editing & Validation | [SPEC-DAT-002](./SPEC.md#spec-dat-002---req-dat-002) | Backend / TableView / Composable | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/table/PersonTableView.vue`](../src/components/table/PersonTableView.vue), [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) |
| **[REQ-DAT-003](./REQ.md#req-dat-003-parent-child-linking-with-cycle--recursion-detection)** | Parent-Child with Recursion Detection | [SPEC-DAT-003](./SPEC.md#spec-dat-003---req-dat-003) | Backend / Detail Drawer / Composable | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/details/PersonDetailsDrawer.vue`](../src/components/details/PersonDetailsDrawer.vue), [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) |
| **[REQ-DAT-004](./REQ.md#req-dat-004-partnership--marriage-data-management)** | Marriage & Unmarried Partnership Lifecycle | [SPEC-DAT-004](./SPEC.md#spec-dat-004---req-dat-004) | Backend / Detail Drawer / Add Modal | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/details/PersonDetailsDrawer.vue`](../src/components/details/PersonDetailsDrawer.vue), [`src/components/modals/AddPersonModal.vue`](../src/components/modals/AddPersonModal.vue) |
| **[REQ-DAT-005](./REQ.md#req-dat-005-audit--revision-fields-gedcom-chan--uid)** | Audit (CHAN/UID), RESN & GEDCOM 7.0 Master Data | [SPEC-DAT-005](./SPEC.md#spec-dat-005---req-dat-005) | Backend Domain / SQLite Schema | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) |
| **[REQ-DAT-006](./REQ.md#req-dat-006-single--branch-deletion-with-automatic-backup)** | Single & Branch Deletion with Backup | [SPEC-DAT-006](./SPEC.md#spec-dat-006---req-dat-006) | Backend IPC / UI Modal / Cascade Cleanup | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/modals/DeletePersonModal.vue`](../src/components/modals/DeletePersonModal.vue), [`src/composables/usePersons.ts`](../src/composables/usePersons.ts), [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue), [`src/components/details/PersonDetailsDrawer.vue`](../src/components/details/PersonDetailsDrawer.vue) |
| **[REQ-DAT-007](./REQ.md#req-dat-007-selective-person-merge-with-conflict-resolution)** | Selective Person Merge & Conflicts | [SPEC-DAT-007](./SPEC.md#spec-dat-007---req-dat-007) | Backend IPC / UI Modal / Audit Trail | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/modals/PersonMergeModal.vue`](../src/components/modals/PersonMergeModal.vue), [`src/composables/usePersons.ts`](../src/composables/usePersons.ts), [`src/App.vue`](../src/App.vue), [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue) |
| **[REQ-DAT-008](./REQ.md#req-dat-008-multilingual-date-normalization--configurable-formatting)** | Date Normalization & Formatting | [SPEC-DAT-008](./SPEC.md#spec-dat-008---req-dat-008) | Backend GEDCOM Date / Frontend Input & Composable | [`src-tauri/src/gedcom_date.rs`](../src-tauri/src/gedcom_date.rs), [`src/composables/useDateFormat.ts`](../src/composables/useDateFormat.ts), [`src/components/common/DateInput.vue`](../src/components/common/DateInput.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue) |
| **[REQ-ALG-001](./REQ.md#req-alg-001-multi-proband-management-multi-root--central-branches)** | Multi-Proband & Central Branch Mgmt | [SPEC-ALG-001](./SPEC.md#spec-alg-001---req-alg-001) | Backend / Domain / Composable / UI | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src/domain/lineage/branchHierarchy.ts`](../src/domain/lineage/branchHierarchy.ts), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src/App.vue`](../src/App.vue), [`src/composables/usePersons.ts`](../src/composables/usePersons.ts), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue) |
| **[REQ-ALG-002](./REQ.md#req-alg-002-chronological--patrilinearmatrilinear-henry-code-calculation)** | Chronological Henry Code Calculation | [SPEC-ALG-002](./SPEC.md#spec-alg-002---req-alg-002) | Backend Domain / SQLite Schema | [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) |
| **[REQ-ALG-003](./REQ.md#req-alg-003-shortest-relationship-path-a--bfs-graph-search)** | Shortest Relationship Path (A* & BFS) | [SPEC-ALG-003](./SPEC.md#spec-alg-003---req-alg-003) | Backend Petgraph / Frontend Composable | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/composables/useShortestPath.ts`](../src/composables/useShortestPath.ts), [`src/components/modals/ShortestPathModal.vue`](../src/components/modals/ShortestPathModal.vue) |
| **[REQ-UI-001](./REQ.md#req-ui-001-interactive-data-table-with-sorting--multi-filters)** | Interactive Data Table (incl. Branch/Gen Filter, GEDCOM 7 Cols & Matrix Drag & Drop) | [SPEC-UI-001](./SPEC.md#spec-ui-001---req-ui-001) | Frontend View / Settings / Composable / Branch Index | [`src/components/table/PersonTableView.vue`](../src/components/table/PersonTableView.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue), [`src/components/common/GlobalTooltip.vue`](../src/components/common/GlobalTooltip.vue), [`src/composables/usePersons.ts`](../src/composables/usePersons.ts), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts) |
| **[REQ-UI-002](./REQ.md#req-ui-002-infinite-canvas-family-tree-visualization)** | Infinite Canvas Tree (incl. Branch Badges/Jump, Unmarried & GEDCOM 7 Badges) | [SPEC-UI-002](./SPEC.md#spec-ui-002---req-ui-002) | Frontend Canvas & TreeNode / Branch Index | [`src/components/tree/TreeCanvasView.vue`](../src/components/tree/TreeCanvasView.vue), [`src/components/TreeNode.vue`](../src/components/TreeNode.vue), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts) |
| **[REQ-UI-003](./REQ.md#req-ui-003-slide-over-detail-drawer--kinship-inspector)** | 3-Tab Slide-Over Detail Drawer (Overview, Timeline, Assoc. & Notes) | [SPEC-UI-003](./SPEC.md#spec-ui-003---req-ui-003) | Frontend UI / GEDCOM 7 Tabs / Sanitizer / Backend | [`src/components/details/PersonDetailsDrawer.vue`](../src/components/details/PersonDetailsDrawer.vue), [`src/components/details/PersonGedcom7Tabs.vue`](../src/components/details/PersonGedcom7Tabs.vue), [`src/utils/sanitizeGedcomHtml.ts`](../src/utils/sanitizeGedcomHtml.ts), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) |
| **[REQ-UI-004](./REQ.md#req-ui-004-free-quick-query-modal)** | Free Quick Query | [SPEC-UI-004](./SPEC.md#spec-ui-004---req-ui-004) | Frontend Modal | [`src/components/modals/FreeQueryModal.vue`](../src/components/modals/FreeQueryModal.vue) |
| **[REQ-UI-005](./REQ.md#req-ui-005-full-internationalization-de--en--fr--pt)** | Internationalization (DE / EN / FR / PT) & Global Tooltips | [SPEC-UI-005](./SPEC.md#spec-ui-005---req-ui-005) | I18n / Registry / Tooltips / Guide / Build Check | [`src/i18n.ts`](../src/i18n.ts), [`src/locales/registry.ts`](../src/locales/registry.ts), [`src/locales/de.json`](../src/locales/de.json), [`src/locales/en.json`](../src/locales/en.json), [`src/locales/fr.json`](../src/locales/fr.json), [`src/locales/pt.json`](../src/locales/pt.json), [`src/components/common/LanguageSelector.vue`](../src/components/common/LanguageSelector.vue), [`src/components/common/GlobalTooltip.vue`](../src/components/common/GlobalTooltip.vue), [`src/components/UserGuideWindow.vue`](../src/components/UserGuideWindow.vue), [`scripts/vite-plugin-user-guide.ts`](../scripts/vite-plugin-user-guide.ts), [`scripts/check-locales.mjs`](../scripts/check-locales.mjs), [`scripts/check-user-guide.mjs`](../scripts/check-user-guide.mjs) |
| **[REQ-UI-006](./REQ.md#req-ui-006-genealogical-statistics--analytics-view)** | Genealogical Statistics (5 Tabs, Living Relatives Timeline & Visual Analytics) | [SPEC-UI-006](./SPEC.md#spec-ui-006---req-ui-006) | Frontend Stats View / D3.js / Composables | [`src/components/stats/StatisticsView.vue`](../src/components/stats/StatisticsView.vue), [`src/composables/useStatistics.ts`](../src/composables/useStatistics.ts), [`src/composables/useVisualStatistics.ts`](../src/composables/useVisualStatistics.ts), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src/utils/gedcomDate.ts`](../src/utils/gedcomDate.ts), [`src/components/stats/tabs/DemographicsTab.vue`](../src/components/stats/tabs/DemographicsTab.vue), [`src/components/stats/tabs/FamiliesTab.vue`](../src/components/stats/tabs/FamiliesTab.vue), [`src/components/stats/tabs/NamesPlacesTab.vue`](../src/components/stats/tabs/NamesPlacesTab.vue), [`src/components/stats/tabs/QualityStructureTab.vue`](../src/components/stats/tabs/QualityStructureTab.vue), [`src/components/stats/tabs/VisualizationsTab.vue`](../src/components/stats/tabs/VisualizationsTab.vue), [`src/components/stats/charts/D3LivingTimelineChart.vue`](../src/components/stats/charts/D3LivingTimelineChart.vue), [`src/components/stats/charts/D3SunburstChart.vue`](../src/components/stats/charts/D3SunburstChart.vue), [`src/components/stats/charts/D3PolarRoseChart.vue`](../src/components/stats/charts/D3PolarRoseChart.vue), [`src/components/stats/charts/D3HeatmapChart.vue`](../src/components/stats/charts/D3HeatmapChart.vue), [`src/components/stats/charts/D3StreamgraphChart.vue`](../src/components/stats/charts/D3StreamgraphChart.vue), [`src/components/stats/charts/D3SankeyChart.vue`](../src/components/stats/charts/D3SankeyChart.vue), [`src/components/stats/charts/D3ChordChart.vue`](../src/components/stats/charts/D3ChordChart.vue), [`src/components/stats/charts/D3CirclePackChart.vue`](../src/components/stats/charts/D3CirclePackChart.vue), [`src/components/stats/charts/D3ForceNetworkChart.vue`](../src/components/stats/charts/D3ForceNetworkChart.vue) |
| **[REQ-DSG-001](./REQ.md#req-dsg-001-automatic-hierarchical-pedigree-layout--growth-direction)** | Automatic Pedigree Layout & Growth Direction | [SPEC-DSG-001](./SPEC.md#spec-dsg-001---req-dsg-001) | Frontend Domain Engine & Backend Solver / Store / Canvas | [`src/domain/design/contourLayoutEngine.ts`](../src/domain/design/contourLayoutEngine.ts), [`src/domain/design/lineageResolver.ts`](../src/domain/design/lineageResolver.ts), [`src/domain/design/sceneGraphBuilder.ts`](../src/domain/design/sceneGraphBuilder.ts), [`src/domain/design/affineTransform.ts`](../src/domain/design/affineTransform.ts), [`src-tauri/src/design_solver.rs`](../src-tauri/src/design_solver.rs), [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/composables/useDesignNavigation.ts`](../src/composables/useDesignNavigation.ts), [`src/components/DesignTree.vue`](../src/components/DesignTree.vue), [`src/components/design/DesignCanvas.vue`](../src/components/design/DesignCanvas.vue) |
| **[REQ-DSG-002](./REQ.md#req-dsg-002-orthogonal--organic-edge-routing-track-assignment--line-bridges)** | Orthogonal/Organic Edge Routing & Bridges | [SPEC-DSG-002](./SPEC.md#spec-dsg-002---req-dsg-002) | Frontend & Backend Edge Router / Export / SVG Connector | [`src/domain/design/edgeRouter.ts`](../src/domain/design/edgeRouter.ts), [`src-tauri/src/design_router.rs`](../src-tauri/src/design_router.rs), [`src/utils/designSceneExport.ts`](../src/utils/designSceneExport.ts), [`src/components/design/DesignConnectorLayer.vue`](../src/components/design/DesignConnectorLayer.vue) |
| **[REQ-DSG-003](./REQ.md#req-dsg-003-fully-configurable-person-cards--density-profiles)** | Configurable Person Cards & Density Profiles | [SPEC-DSG-003](./SPEC.md#spec-dsg-003---req-dsg-003) | Frontend Card Metrics / Types | [`src/domain/design/cardMetrics.ts`](../src/domain/design/cardMetrics.ts), [`src/domain/design/sceneTypes.ts`](../src/domain/design/sceneTypes.ts), [`src/components/design/DesignPersonCard.vue`](../src/components/design/DesignPersonCard.vue), [`src/types/design.ts`](../src/types/design.ts) |
| **[REQ-DSG-004](./REQ.md#req-dsg-004-background-styling--media-asset-persistence)** | Background Styling & Media Assets | [SPEC-DSG-004](./SPEC.md#spec-dsg-004---req-dsg-004) | Backend Media Repo / Frontend Store | [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/components/design/DesignSidebar.vue`](../src/components/design/DesignSidebar.vue) |
| **[REQ-DSG-005](./REQ.md#req-dsg-005-document-persistence-v2-file-io--undoredo-history)** | Document Persistence (v2) & Undo/Redo | [SPEC-DSG-005](./SPEC.md#spec-dsg-005---req-dsg-005) | Frontend Store / Backend Design Repo / SQLite | [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/components/design/DesignSidebar.vue`](../src/components/design/DesignSidebar.vue), [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) |
| **[REQ-DSG-006](./REQ.md#req-dsg-006-hierarchical-master--subtree-layouts-subtree-composition)** | Hierarchical Master/Subtree & Central Branches | [SPEC-DSG-006](./SPEC.md#spec-dsg-006---req-dsg-006) | Frontend Scene Graph / Branch Sync / Backend Design Repo | [`src/domain/design/sceneTypes.ts`](../src/domain/design/sceneTypes.ts), [`src/domain/design/sceneGraphBuilder.ts`](../src/domain/design/sceneGraphBuilder.ts), [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src/components/DesignTree.vue`](../src/components/DesignTree.vue), [`src/components/design/DesignSidebar.vue`](../src/components/design/DesignSidebar.vue), [`src/components/design/DesignSubtreeLayer.vue`](../src/components/design/DesignSubtreeLayer.vue), [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) |
| **[REQ-DSG-007](./REQ.md#req-dsg-007-encrypted-project-export--import-lgproj)** | Encrypted Project Export/Import (.lgproj) | [SPEC-DSG-007](./SPEC.md#spec-dsg-007---req-dsg-007) | Backend Crypto & Repo / Frontend Store | [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts) |
| **[REQ-DSG-008](./REQ.md#req-dsg-008-zero-pii-ai-layout-exchange--re-hydration-lgaijson)** | Zero-PII AI Layout Exchange (.lgai.json) | [SPEC-DSG-008](./SPEC.md#spec-dsg-008---req-dsg-008) | Backend AI Bridge / Frontend Domain & Modal / SQLite | [`src-tauri/src/design_ai_bridge.rs`](../src-tauri/src/design_ai_bridge.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/domain/design/aiLayoutContract.ts`](../src/domain/design/aiLayoutContract.ts), [`src/domain/design/pngMaskToPolygon.ts`](../src/domain/design/pngMaskToPolygon.ts), [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/components/modals/AiLayoutExchangeModal.vue`](../src/components/modals/AiLayoutExchangeModal.vue), [`src/components/design/DesignInspectorDock.vue`](../src/components/design/DesignInspectorDock.vue), [`src/components/DesignTree.vue`](../src/components/DesignTree.vue), [`scripts/ai-layout-optimizer/optimize_lgai.py`](../scripts/ai-layout-optimizer/optimize_lgai.py), [`scripts/test-png-mask-to-polygon.mjs`](../scripts/test-png-mask-to-polygon.mjs) |
| **[REQ-DSG-009](./REQ.md#req-dsg-009-strictly-local-direct-ai-layout-execution-hardware-advisor--1-click-setup-127001)** | Strictly Local Direct AI Execution (127.0.0.1) | [SPEC-DSG-009](./SPEC.md#spec-dsg-009---req-dsg-009) | Backend Loopback Client & Native Optimizer / Settings & Dock UI | [`src-tauri/src/design_ai_local.rs`](../src-tauri/src/design_ai_local.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src-tauri/Cargo.toml`](../src-tauri/Cargo.toml), [`src/composables/useLocalAiSettings.ts`](../src/composables/useLocalAiSettings.ts), [`src/components/common/OriginFlagIcon.vue`](../src/components/common/OriginFlagIcon.vue), [`src/components/modals/LocalAiSettingsPane.vue`](../src/components/modals/LocalAiSettingsPane.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue), [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/components/design/DesignInspectorDock.vue`](../src/components/design/DesignInspectorDock.vue), [`src/components/DesignTree.vue`](../src/components/DesignTree.vue), [`src/App.vue`](../src/App.vue) |
| **[REQ-DSG-010](./REQ.md#req-dsg-010-poster-board-composer-tafel-composer--detached-stem-panels-master-overview-toggle--qr-anchors)** | Poster Board Composer (`Tafel-Composer`: Detached Stem Panels, Master Toggle & QR Anchors) | [SPEC-DSG-010](./SPEC.md#spec-dsg-010---req-dsg-010) | Rust Schema (`show_master_root_tree`) / Scoped Scene Layout & Auto-Grid / Design UI & Poster Export | [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src/domain/design/tafelComposer.ts`](../src/domain/design/tafelComposer.ts), [`src/domain/design/contourLayoutEngine.ts`](../src/domain/design/contourLayoutEngine.ts), [`src/domain/design/edgeRouter.ts`](../src/domain/design/edgeRouter.ts), [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/components/design/DesignSubtreeLayer.vue`](../src/components/design/DesignSubtreeLayer.vue), [`src/components/design/DesignSidebar.vue`](../src/components/design/DesignSidebar.vue), [`src/utils/designSceneExport.ts`](../src/utils/designSceneExport.ts) |
| **[REQ-IMP-001](./REQ.md#req-imp-001-atomic-full-gedcom--gedzip-import-55--70x)** | Atomic Full GEDCOM & GEDZIP Import | [SPEC-IMP-001](./SPEC.md#spec-imp-001---req-imp-001) | Backend Parser / Lib | [`src-tauri/src/gedcom_core.rs`](../src-tauri/src/gedcom_core.rs), [`src-tauri/src/parser.rs`](../src-tauri/src/parser.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) |
| **[REQ-IMP-002](./REQ.md#req-imp-002-smart-gedcom-staging--matching)** | GEDCOM Staging & Matching | [SPEC-IMP-002](./SPEC.md#spec-imp-002---req-imp-002) | Backend Staging Engine | [`src-tauri/src/gedcom_import_merge.rs`](../src-tauri/src/gedcom_import_merge.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) |
| **[REQ-IMP-003](./REQ.md#req-imp-003-differential-3-way-merge-with-conflict-resolution)** | Differential 3-Way Merge | [SPEC-IMP-003](./SPEC.md#spec-imp-003---req-imp-003) | Backend Merge / UI Modal | [`src-tauri/src/gedcom_import_merge.rs`](../src-tauri/src/gedcom_import_merge.rs), [`src/components/modals/GedcomImportModal.vue`](../src/components/modals/GedcomImportModal.vue) |
| **[REQ-EXP-001](./REQ.md#req-exp-001-scoped-gedcom-70--gedzip-export)** | Scoped GEDCOM 7.0 & GEDZIP Export | [SPEC-EXP-001](./SPEC.md#spec-exp-001---req-exp-001) | Backend Export / UI Pane | [`src-tauri/src/gedcom_export.rs`](../src-tauri/src/gedcom_export.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/export/GedcomExportPane.vue`](../src/components/export/GedcomExportPane.vue) |
| **[REQ-EXP-002](./REQ.md#req-exp-002-structured-csv-export)** | Structured CSV Export | [SPEC-EXP-002](./SPEC.md#spec-exp-002---req-exp-002) | Backend Export / UI Pane | [`src-tauri/src/csv_export.rs`](../src-tauri/src/csv_export.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/export/CsvExportPane.vue`](../src/components/export/CsvExportPane.vue) |
| **[REQ-EXP-003](./REQ.md#req-exp-003-self-contained-interactive-html-chronicle)** | Legacy HTML Chronicle *(Removed / Superseded by `REQ-EXP-006`)* | [SPEC-EXP-003](./SPEC.md#spec-exp-003---req-exp-003) | Shared Tree Builder Extracted | [`src/utils/exportTreeBuilder.ts`](../src/utils/exportTreeBuilder.ts) |
| **[REQ-EXP-004](./REQ.md#req-exp-004-high-resolution-image--vector-tree-export)** | Image/Vector Export (SVG/PNG) | [SPEC-EXP-004](./SPEC.md#spec-exp-004---req-exp-004) | Frontend Scene Export / UI Pane | [`src/utils/designSceneExport.ts`](../src/utils/designSceneExport.ts), [`src/components/export/DesignImageExportPane.vue`](../src/components/export/DesignImageExportPane.vue) |
| **[REQ-EXP-005](./REQ.md#req-exp-005-21-latex-family-book-ast-masks--protected-book-directory-sync)** | 2+1 LaTeX Family Book, Master Detection & Book Sync | [SPEC-EXP-005](./SPEC.md#spec-exp-005---req-exp-005) | Frontend Name Norm, AST, Starter & UI / Backend Book Sync & Config | [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src/domain/lineage/nameNormalization.ts`](../src/domain/lineage/nameNormalization.ts), [`src/utils/latexAst.ts`](../src/utils/latexAst.ts), [`src/utils/latexExport.ts`](../src/utils/latexExport.ts), [`src/components/export/LatexExportPane.vue`](../src/components/export/LatexExportPane.vue), [`src/components/export/LatexConfigModal.vue`](../src/components/export/LatexConfigModal.vue), [`src/components/export/LatexStarterProjectModal.vue`](../src/components/export/LatexStarterProjectModal.vue) |
| **[REQ-EXP-006](./REQ.md#req-exp-006-cross-platform-zero-knowledge-pwa-sharing-lgview--static-web-package)** | Cross-Platform Zero-Knowledge PWA Sharing (`.lgview` & Web `.zip`) | [SPEC-EXP-006](./SPEC.md#spec-exp-006---req-exp-006) | Frontend Tree Builder/Crypto/Privacy/Finder/QR/Stats/PWA / Export UI / Rust ZIP Bundler / Pages CI | [`src/utils/exportTreeBuilder.ts`](../src/utils/exportTreeBuilder.ts), [`src/viewer/shared/lgviewFormat.ts`](../src/viewer/shared/lgviewFormat.ts), [`src/viewer/shared/privacyFilter.ts`](../src/viewer/shared/privacyFilter.ts), [`src/viewer/shared/relationshipFinder.ts`](../src/viewer/shared/relationshipFinder.ts), [`src/viewer/shared/qrWorkflow.ts`](../src/viewer/shared/qrWorkflow.ts), [`src/viewer/shared/viewerStatistics.ts`](../src/viewer/shared/viewerStatistics.ts), [`src/viewer/components/ViewerStatsPanel.vue`](../src/viewer/components/ViewerStatsPanel.vue), [`src/viewer/qrScanner.ts`](../src/viewer/qrScanner.ts), [`src/viewer/storage.ts`](../src/viewer/storage.ts), [`src/viewer/ViewerApp.vue`](../src/viewer/ViewerApp.vue), [`src/components/export/MobileShareExportPane.vue`](../src/components/export/MobileShareExportPane.vue), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`vite.config.viewer.ts`](../vite.config.viewer.ts), [`.github/workflows/deploy-viewer.yml`](../.github/workflows/deploy-viewer.yml) |
| **[REQ-EXP-007](./REQ.md#req-exp-007-event--printables-export-module-qr-name-badges-table-tents-correction-cards--gap-poster)** | Event & Printables (QR Badges, Table Tents, Correction Cards, Gap Poster) | [SPEC-EXP-007](./SPEC.md#spec-exp-007---req-exp-007) | Frontend Print/CSV Engine (`qrcode` offline SVG) / Export UI | [`src/utils/eventPrintExport.ts`](../src/utils/eventPrintExport.ts), [`src/components/export/EventPrintExportPane.vue`](../src/components/export/EventPrintExportPane.vue), [`src/components/ExportView.vue`](../src/components/ExportView.vue) |
| **[REQ-EXP-008](./REQ.md#req-exp-008-offline-browser-kiosk-5-type-update-tickets-lgpatch--staging-batch-importer)** | Offline Browser-Kiosk, 5-Type `.lgpatch` Tickets & Staging Batch Importer | [SPEC-EXP-008](./SPEC.md#spec-exp-008---req-exp-008) | Shared Patch Codec / Viewer Kiosk / Rust Staging Importer / Universal Inbox UI | [`src/viewer/shared/patchFormat.ts`](../src/viewer/shared/patchFormat.ts), [`src/viewer/storage.ts`](../src/viewer/storage.ts), [`src/viewer/ViewerApp.vue`](../src/viewer/ViewerApp.vue), [`src/components/export/MobileShareExportPane.vue`](../src/components/export/MobileShareExportPane.vue), [`src-tauri/src/mcp_staging.rs`](../src-tauri/src/mcp_staging.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/modals/AiStagingReviewModal.vue`](../src/components/modals/AiStagingReviewModal.vue), [`src/App.vue`](../src/App.vue) |
| **[REQ-RES-001](./REQ.md#req-res-001-rule-based-gap-detection--heuristics)** | Rule-Based Gap Detection & Branch Filter | [SPEC-RES-001](./SPEC.md#spec-res-001---req-res-001) | Backend Research Engine / Frontend Filter & Branch Index | [`src-tauri/src/research.rs`](../src-tauri/src/research.rs), [`src/composables/useResearchAssistant.ts`](../src/composables/useResearchAssistant.ts), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src/types/research.ts`](../src/types/research.ts) |
| **[REQ-RES-002](./REQ.md#req-res-002-contextual-research-recommendations--archive-links)** | Contextual Recommendations & Archive Links | [SPEC-RES-002](./SPEC.md#spec-res-002---req-res-002) | Backend Links Engine / Frontend View | [`src-tauri/src/research.rs`](../src-tauri/src/research.rs), [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue) |
| **[REQ-RES-003](./REQ.md#req-res-003-priority-scoring--persistent-task-management)** | Priority Scoring & Task Management | [SPEC-RES-003](./SPEC.md#spec-res-003---req-res-003) | Backend SQLite & Scoring / Frontend Navigation | [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src-tauri/src/research.rs`](../src-tauri/src/research.rs), [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue), [`src/App.vue`](../src/App.vue) |
| **[REQ-RES-004](./REQ.md#req-res-004-configurable-research-portals--person-centered-research-dossier)** | Configurable Portals & Dossier Usability | [SPEC-RES-004](./SPEC.md#spec-res-004---req-res-004) | Settings & Portals Composable / UI Dossier | [`src/types/research.ts`](../src/types/research.ts), [`src/composables/useResearchPortals.ts`](../src/composables/useResearchPortals.ts), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue), [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue) |
| **[REQ-RES-005](./REQ.md#req-res-005-isolated-branch-detection--analysis-island-finder)** | Isolated Branch Detection (Island Finder) | [SPEC-RES-005](./SPEC.md#spec-res-005---req-res-005) | Backend Graph BFS & Persistence / Composable / Master-Detail & D3 Visual UI | [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src-tauri/src/research.rs`](../src-tauri/src/research.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/composables/useResearchAssistant.ts`](../src/composables/useResearchAssistant.ts), [`src/components/research/IsolatedBranchesPane.vue`](../src/components/research/IsolatedBranchesPane.vue), [`src/components/research/IsolatedArchipelagoMap.vue`](../src/components/research/IsolatedArchipelagoMap.vue), [`src/components/research/IsolatedBranchMiniGraph.vue`](../src/components/research/IsolatedBranchMiniGraph.vue), [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue) |
| **[REQ-MCP-001](./REQ.md#req-mcp-001-privacy-by-design-scoped-data-facade-pstg--5--resn-gatekeeper--audit-log)** | Embedded GDPR- & PStG-Compliant MCP Server (Tier 0–3, Staging, Audit, Not-Aus) | [SPEC-MCP-001](./SPEC.md#spec-mcp-001---req-mcp-001) | Backend Loopback HTTP (`axum`) / Privacy Facade / Staging Queue / Settings & Review UI | [`src-tauri/src/mcp_config.rs`](../src-tauri/src/mcp_config.rs), [`src-tauri/src/mcp_data_layer.rs`](../src-tauri/src/mcp_data_layer.rs), [`src-tauri/src/mcp_server.rs`](../src-tauri/src/mcp_server.rs), [`src-tauri/src/mcp_staging.rs`](../src-tauri/src/mcp_staging.rs), [`src-tauri/src/mcp_analytics.rs`](../src-tauri/src/mcp_analytics.rs), [`src-tauri/src/mcp_chronicle.rs`](../src-tauri/src/mcp_chronicle.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src/components/modals/McpSettingsPane.vue`](../src/components/modals/McpSettingsPane.vue), [`src/components/modals/AiStagingReviewModal.vue`](../src/components/modals/AiStagingReviewModal.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue), [`src/App.vue`](../src/App.vue) |
| **[REQ-MCP-002](./REQ.md#req-mcp-002-zero-pii-documentation-use-case-playbooks--live-capabilities-via-mcp)** | Zero-PII Documentation, Use-Case Playbooks & Live Capabilities via MCP | [SPEC-MCP-002](./SPEC.md#spec-mcp-002---req-mcp-002) | Backend Embedded Knowledge Index & MCP Resources | [`src-tauri/src/mcp_docs.rs`](../src-tauri/src/mcp_docs.rs), [`src-tauri/src/mcp_server.rs`](../src-tauri/src/mcp_server.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`docs/ai-context/use_cases.json`](../docs/ai-context/use_cases.json), [`docs/ai-context/app_troubleshooting.json`](../docs/ai-context/app_troubleshooting.json), [`docs/ai-context/ui_glossary.json`](../docs/ai-context/ui_glossary.json) |

---

## 3. Architecture Diagram (Mermaid.js)

```mermaid
flowchart TB
    subgraph FRONTEND ["Presentation Layer (Vue 3 + TypeScript + Vite)"]
        direction TB

        subgraph CoreApp ["Core Application & State Orchestration"]
            AppVue["App.vue (Global UI State, Peer Sync Polling, View Routing)"]
            usePersonsComp["usePersons.ts (Central Entity Store & Mutations)"]
            useBranchesComp["useLineageBranches.ts + branchHierarchy.ts (Central Branches & Sub-Branches)"]
            useShortestPathComp["useShortestPath.ts (Client Graph Search & Highlighting)"]
            useAppUpdaterComp["useAppUpdater.ts (Online Status & Update Lifecycle)"]
            useDateFormatComp["useDateFormat.ts (Date Formatting & GEDCOM Normalization)"]
            I18nSystem["i18n.ts + registry.ts (DE / EN / FR / PT Localization)"]
            GlobalTooltipComp["GlobalTooltip.vue (Viewport-Aware Data Tooltips)"]
        end

        subgraph MainViews ["Workspace Views"]
            TableView["PersonTableView.vue (Filterable & Editable Data Table)"]
            TreeCanvasView["TreeCanvasView.vue + TreeNode.vue (Infinite-Canvas Tree)"]
            DesignTreeStudio["DesignTree.vue (Design Studio Canvas & SVG Bridges)"]
            ExportHubView["ExportView.vue (Central Export Hub)"]
            StatsView["StatisticsView.vue (5-Tab D3 Analytics: Demographics/Living Timeline, Families, Names/Places, Quality/Implex & 8 Visual Charts)"]
            ResearchView["ResearchAssistantView.vue (Gap Finder & Island Finder)"]
        end

        subgraph StudioComps ["Design Studio Components & Domain"]
            DesignCanvasComp["DesignCanvas.vue (Viewport, Drag & Drop)"]
            DesignConnectorComp["DesignConnectorLayer.vue (SVG Line Bridges)"]
            DesignCardComp["DesignPersonCard.vue (Stylable Person Cards)"]
            DesignSidebarComp["DesignSidebar.vue (Typography, Color, Density & Background Editor)"]
            DesignStoreHook["useDesignStudioStore.ts (Central Store & Undo/Redo)"]
            DesignDomain["src/domain/design/* (contourLayoutEngine, edgeRouter, lineageResolver, sceneGraphBuilder)"]
        end

        subgraph DetailInspectors ["Inspectors & Modals"]
            DetailsDrawerComp["PersonDetailsDrawer.vue + PersonGedcom7Tabs.vue + sanitizeGedcomHtml.ts (3-Tab GEDCOM 7.0 Inspector)"]
            GedcomImportModalComp["GedcomImportModal.vue (Diff & Merge Wizard)"]
            DeleteTreeModalComp["DeleteTreeModal.vue (2-Step Dialog with Autofocus)"]
            SettingsModalComp["SettingsModal.vue (Language, Date, Storage, Backups, Licenses, Updates)"]
            UpdateConfirmModalComp["UpdateConfirmModal.vue (Confirmation & Download Progress)"]
            WhatsNewModalComp["WhatsNewModal.vue (Release Notes via releaseNotes.ts)"]
            FreeQueryModalComp["FreeQueryModal.vue (Quick Search)"]
            ShortestPathModalComp["ShortestPathModal.vue (Kinship Finder)"]
            AiMcpModals["AiLayoutExchangeModal + AiStagingReviewModal + LocalAiSettingsPane + McpSettingsPane"]
        end

        subgraph ClientExportGenerators ["Client-Side Export Engines"]
            ExportTreeBuilder["exportTreeBuilder.ts (Shared Henry Tree Builder)"]
            MobileShareUtil["MobileShareExportPane.vue + src/viewer/* (Zero-Knowledge AES-256-GCM .lgview & Standalone PWA Viewer)"]
            EventPrintUtil["EventPrintExportPane.vue + eventPrintExport.ts (Offline QR SVG Badges, Tents, Cards & Gap Poster)"]
            DesignExportUtil["designSceneExport.ts (SVG Vector & High-DPI PNG Renderer)"]
            LatexAstUtil["nameNormalization.ts + latexAst.ts + latexExport.ts (Name Norm, AST Masks & 2+1 Book)"]
        end
    end

    subgraph TAURI_BRIDGE ["Tauri v2 IPC Bridge & System Plugins"]
        direction TB
        TauriInvoke["@tauri-apps/api/core::invoke() (JSON-RPC IPC Tunnel)"]
        TauriDialogPlugin["@tauri-apps/plugin-dialog (Native OS File Dialogs)"]
        TauriOpenerPlugin["@tauri-apps/plugin-opener (System File Associations)"]
        TauriUpdaterPlugin["@tauri-apps/plugin-updater (Signed Release Check & Installation)"]
    end

    subgraph BACKEND ["Application Layer (Rust 2024 / src-tauri)"]
        direction TB
        
        subgraph TauriRuntime ["Tauri Command Dispatcher & State"]
            LibMain["lib.rs (AppState Mutex: DB Connection, Active Tree, AppData Dir, Peer Sync)"]
            CommandHandler["60+ Registered Tauri Command Handlers"]
        end

        subgraph DomainServices ["Domain Services & Computation Engines"]
            HenryEngine["Henry Engine (calculate_henry_codes_internal, Sorting, Patrilinear)"]
            RecursionEngine["Recursion Guard (check_parent_recursion via BFS Ancestor Check)"]
            PetgraphEngine["Graph Engine (petgraph A* Shortest Relationship Path)"]
            GedcomParserService["gedcom_core.rs & parser.rs (GEDCOM 5.5–7.0.x & GEDZIP)"]
            GedcomDateService["gedcom_date.rs (Multilingual Date Parsing & Normalization)"]
            MergeEngine["gedcom_import_merge.rs (Staging, Scoring, Diff & 3-Way Merge)"]
            DesignRepoService["design_repo.rs (Design v2/v3 Persistence, Media Assets, AES-256-GCM .lgproj)"]
            DesignSolverRouter["design_solver.rs & design_router.rs (Backend Contour Solver & Orthogonal A* Router)"]
            DesignAiServices["design_ai_bridge.rs & design_ai_local.rs (Zero-PII .lgai.json & Loopback Ollama)"]
            McpServices["mcp_server.rs, mcp_docs.rs & mcp_* (Loopback axum MCP, Privacy Gatekeeper, Staging, Embedded Docs)"]
            GedcomExporter["gedcom_export.rs (Scoped GEDCOM 7.0 & GEDZIP .gdz Generator)"]
            CsvExporter["csv_export.rs (Scoped CSV Generator with BOM)"]
            WebZipBundler["export_web_viewer_zip (Static PWA Web Package .zip Bundler)"]
            LatexService["2+1 LaTeX Book Sync, Master File Detection & % lg-anchor: Intro Scan"]
        end

        subgraph PersistenceLayer ["Database Access & Migration"]
            DbModule["db.rs (WAL Configuration, Schema Setup, Auto-Migration)"]
        end
    end

    subgraph STORAGE ["Physical Data Storage (Local Filesystem)"]
        direction TB
        SQLiteFiles[("SQLite Database Files (*.db, *.db-wal, *.db-shm in AppData Directory)")]
        GedcomInputFiles["GEDCOM / GEDZIP Files (*.ged, *.gedcom, *.gdz)"]
        GeneratedOutputs["Export Files (*.ged, *.gdz, *.lgview, *.zip, *.csv, *.svg, *.png, *.pdf, *.tex)"]
    end

    %% UI Connections
    AppVue --> usePersonsComp
    AppVue --> useBranchesComp
    AppVue --> useShortestPathComp
    AppVue --> TableView
    AppVue --> TreeCanvasView
    AppVue --> DesignTreeStudio
    AppVue --> ExportHubView
    AppVue --> DetailsDrawerComp
    AppVue --> GedcomImportModalComp
    AppVue --> DeleteTreeModalComp
    AppVue --> SettingsModalComp

    DesignTreeStudio --> DesignCanvasComp
    DesignTreeStudio --> DesignConnectorComp
    DesignTreeStudio --> DesignCardComp
    DesignTreeStudio --> DesignSidebarComp
    DesignTreeStudio --> DesignStoreHook
    DesignStoreHook --> DesignDomain

    ExportHubView --> ExportTreeBuilder
    ExportHubView --> MobileShareUtil
    ExportHubView --> DesignExportUtil

    %% IPC Connections
    usePersonsComp <--> TauriInvoke
    useBranchesComp <--> TauriInvoke
    useShortestPathComp <--> TauriInvoke
    GedcomImportModalComp <--> TauriInvoke
    DetailsDrawerComp <--> TauriInvoke
    SettingsModalComp <--> TauriInvoke
    ExportHubView <--> TauriInvoke

    AppVue --> TauriDialogPlugin
    TauriDialogPlugin --> GedcomInputFiles

    %% Backend Command Dispatch
    TauriInvoke <--> LibMain
    LibMain --> CommandHandler
    CommandHandler --> HenryEngine
    CommandHandler --> RecursionEngine
    CommandHandler --> PetgraphEngine
    CommandHandler --> GedcomParserService
    CommandHandler --> MergeEngine
    CommandHandler --> DesignRepoService
    CommandHandler --> DesignSolverRouter
    CommandHandler --> DesignAiServices
    CommandHandler --> McpServices
    CommandHandler --> GedcomExporter
    CommandHandler --> CsvExporter
    CommandHandler --> WebZipBundler
    CommandHandler --> LatexService
    CommandHandler --> DbModule

    %% Storage Connections
    DbModule <--> SQLiteFiles
    HenryEngine <--> SQLiteFiles
    RecursionEngine <--> SQLiteFiles
    MergeEngine <--> SQLiteFiles
    GedcomParserService --> SQLiteFiles
    GedcomInputFiles -.-> GedcomParserService
    LatexService --> GeneratedOutputs
    GedcomExporter --> GeneratedOutputs
    CsvExporter --> GeneratedOutputs
    WebZipBundler --> GeneratedOutputs
    ExportTreeBuilder --> MobileShareUtil
    MobileShareUtil --> GeneratedOutputs
    DesignExportUtil --> GeneratedOutputs
```

---

## 4. Data Model & Entity-Relationship Diagram

Each family tree is managed inside an isolated SQLite database file.

```mermaid
erDiagram
    INDIVIDUALS ||--o{ PARENT_CHILD : "is child in"
    INDIVIDUALS ||--o{ FAMILIES : "husband (husband_id)"
    INDIVIDUALS ||--o{ FAMILIES : "wife (wife_id)"
    FAMILIES ||--|{ PARENT_CHILD : "has children"
    INDIVIDUALS ||--o| ROOT_ANCESTORS : "is defined as proband"
    INDIVIDUALS ||--o{ LINEAGE_BRANCHES : "is root (root_person_id)"
    INDIVIDUALS ||--o{ LINEAGE_BRANCHES : "is branch anchor (anchor_person_id)"
    INDIVIDUALS ||--o| LATEX_BOOK_CONFIGS : "owns book configuration"
    ROOT_ANCESTORS ||--o{ PROBAND_HENRY_CODES : "defines lineage for"
    INDIVIDUALS ||--o{ PROBAND_HENRY_CODES : "holds code in lineage"
    INDIVIDUALS ||--o{ EVENTS : "has events"
    FAMILIES ||--o{ EVENTS : "has family events"
    INDIVIDUALS ||--o{ PERSON_NAMES : "has alternate names"
    INDIVIDUALS ||--o{ ASSOCIATIONS : "has associations"
    INDIVIDUALS ||--o{ EXTERNAL_IDS : "has external IDs"
    INDIVIDUALS ||--o{ RESEARCH_TASKS : "has research gaps"
    INDIVIDUALS ||--o| ISOLATED_BRANCH_STATES : "anchors island state"

    INDIVIDUALS {
        TEXT id PK "Unique ID (e.g., I1 or I-UUID)"
        TEXT xref_id "GEDCOM XREF"
        TEXT given_name "Given name"
        TEXT surname "Surname"
        TEXT sex "Sex (M, F, X, U)"
        TEXT birth_date "Birth date"
        TEXT birth_place "Birth place"
        TEXT death_date "Death date"
        TEXT death_place "Death place"
        TEXT henry_code "Legacy column"
        INTEGER generation "Legacy generation"
        TEXT restriction "GEDCOM 7.0 RESN (LOCKED, CONFIDENTIAL, PRIVACY)"
        TEXT uid "GEDCOM 7.0 UID (UUID)"
        TEXT json_data "Additional GEDCOM tags & audit (CHAN, _UID)"
    }

    FAMILIES {
        TEXT id PK "Family ID (e.g., F1 or F-UUID)"
        TEXT xref_id "GEDCOM XREF"
        TEXT husband_id FK "Father / Husband / Partner 1"
        TEXT wife_id FK "Mother / Wife / Partner 2"
        TEXT marriage_date "Marriage date"
        TEXT marriage_place "Marriage place"
        TEXT marriage_type "Marriage type (e.g., Civil, Religious)"
        TEXT divorce_date "Divorce date"
        BOOLEAN is_divorced "Explicit divorce flag (0/1)"
        INTEGER is_unmarried "Unmarried partnership / GEDCOM 7.0 NO MARR (0/1)"
        INTEGER is_separated "Separation flag for unmarried partnership (0/1)"
        TEXT separation_date "Separation date"
        TEXT restriction "GEDCOM 7.0 RESN"
        TEXT json_data "Raw family JSON data"
    }

    PARENT_CHILD {
        TEXT family_id PK, FK "Family"
        TEXT child_id PK, FK "Child"
        TEXT pedigree "GEDCOM 7.0 PEDI (BIRTH, ADOPTED, FOSTER, SEALING, OTHER)"
        TEXT pedigree_phrase "Custom pedigree phrase"
        TEXT status "GEDCOM 7.0 STAT (PROVEN, CHALLENGED, DISPROVEN)"
    }

    PERSON_NAMES {
        TEXT id PK "Name row ID"
        TEXT person_id FK "Reference to INDIVIDUALS"
        INTEGER is_primary "Primary name flag (0/1)"
        INTEGER sort_order "Display order"
        TEXT full_value "Full GEDCOM NAME value"
        TEXT name_type "GEDCOM 7.0 TYPE (MAIDEN, MARRIED, BIRTH, AKA, etc.)"
        TEXT type_phrase "Custom type phrase (PHRASE)"
        TEXT given_name "Given name (GIVN)"
        TEXT surname "Surname (SURN)"
        TEXT prefix "Name prefix (NPFX)"
        TEXT nickname "Nickname (NICK)"
        TEXT surname_prefix "Surname prefix (SPFX)"
        TEXT suffix "Name suffix (NSFX)"
        TEXT lang "Language tag (LANG)"
        TEXT json_data "Additional name subtags (JSON)"
    }

    ASSOCIATIONS {
        TEXT id PK "Association ID"
        TEXT owner_id "Owner ID"
        TEXT owner_type "INDI or FAM"
        TEXT event_id "Optional linked event ID"
        TEXT target_person_id "Optional linked target person ID"
        TEXT target_phrase "Unlinked target label"
        TEXT role "GEDCOM 7.0 ROLE (GODP, WITN, CLERGY, etc.)"
        TEXT role_phrase "Custom role phrase"
        TEXT notes "Association notes"
    }

    EXTERNAL_IDS {
        TEXT id PK "External ID row key"
        TEXT owner_id "Owner ID"
        TEXT owner_type "INDI or FAM"
        TEXT kind "EXID or REFN"
        TEXT value "Identifier value"
        TEXT type_uri "GEDCOM 7.0 EXID TYPE URI"
    }

    ROOT_ANCESTORS {
        TEXT person_id PK, FK "Proband / Root ancestor"
        TEXT starting_code "Custom starting code (e.g., 1, 2, A)"
        TEXT name "Display name of the main lineage"
        TEXT short_code "Short code (e.g., HF)"
        TEXT color "Accent color (Hex)"
        TEXT notes "Lineage notes"
    }

    LINEAGE_BRANCHES {
        TEXT id PK "Branch ID (UUID)"
        TEXT root_person_id FK "Associated root ancestor / proband"
        TEXT anchor_person_id FK "Anchor person of the branch / sub-branch"
        TEXT name "Custom branch name"
        TEXT short_code "Branch short code (e.g., HF)"
        TEXT color "Branch accent color (Hex)"
        TEXT notes "Branch notes"
        TEXT created_at "Creation timestamp"
        TEXT updated_at "Update timestamp"
    }

    PROBAND_HENRY_CODES {
        TEXT proband_id PK, FK "Reference to ROOT_ANCESTORS"
        TEXT person_id PK, FK "Reference to INDIVIDUALS"
        TEXT henry_code "Calculated Henry code in this lineage"
        INTEGER generation "Generation relative to this proband"
    }

    EVENTS {
        TEXT id PK "Event ID"
        TEXT owner_id "Owner ID"
        TEXT owner_type "INDI or FAM"
        TEXT tag "GEDCOM tag"
        TEXT event_kind "event, attribute, or non_event (NO)"
        TEXT event_type "Subtype (TYPE)"
        TEXT value_text "Attribute/fact value"
        TEXT date_str "Date string"
        TEXT sort_date "Chronological sort date (SDATE)"
        TEXT date_time "Time of event (TIME)"
        TEXT place "Place"
        REAL place_lat "Place latitude (MAP.LATI)"
        REAL place_lng "Place longitude (MAP.LONG)"
        TEXT cause "Cause (CAUS)"
        TEXT age "Age at event (AGE)"
        TEXT agency "Agency (AGNC)"
        TEXT restriction "GEDCOM 7.0 RESN"
        INTEGER is_primary "Primary flag (0/1)"
        INTEGER sort_order "Display order"
        TEXT json_data "Additional event data"
    }

    DESIGN_LAYOUTS {
        TEXT id PK "Layout ID"
        TEXT proband_id "Reference to proband"
        TEXT name "Layout name"
        TEXT created_at "Creation timestamp"
        TEXT layout_data "Serialized state (JSON)"
        TEXT layout_type "Layout type (master or subtree)"
        TEXT anchor_person_id "Anchor person ID for subtree"
    }

    LATEX_EXPORT_TEMPLATES {
        TEXT id PK "Template ID"
        TEXT name "Template name"
        TEXT created_at "Creation timestamp"
        TEXT config_data "Configuration JSON"
    }

    LATEX_BOOK_CONFIGS {
        TEXT root_person_id PK, FK "Root ancestor / Proband"
        TEXT selected_branch_ids_json "Legacy migration of selected branches (JSON)"
        TEXT excluded_branch_ids_json "Excluded branch IDs (JSON)"
        INTEGER branches_migrated "One-time migration flag (0/1)"
        TEXT lineage_policy "patrilinear, matrilinear, or oldest_branch"
        TEXT template_id "Reference to LaTeX template"
        TEXT template_config_json "Persisted mask/style options (JSON)"
        INTEGER max_generations "Maximum generation depth"
        INTEGER include_ancestors_block "Ancestors chapter enabled (0/1)"
        TEXT export_locale "Export language (auto, de, en, fr, pt)"
        TEXT book_title "Book title"
        TEXT book_subtitle "Subtitle"
        TEXT updated_at "Update timestamp"
    }

    RESEARCH_TASKS {
        TEXT id PK "Task ID"
        TEXT person_id FK "Reference to INDIVIDUALS"
        TEXT gap_type "Gap type (MISSING_PARENTS, MISSING_DEATH, etc.)"
        TEXT context_json "Context details (JSON)"
        TEXT status "Status (open, in_progress, completed, ignored)"
        INTEGER priority_score "Calculated relevance score (0-100)"
        TEXT notes "Genealogist notes"
        TEXT created_at "Creation timestamp"
        TEXT updated_at "Update timestamp"
    }

    ISOLATED_BRANCH_STATES {
        TEXT anchor_person_id PK,FK "Canonical smallest person_id in component"
        TEXT status "Status (open, separate, ignored)"
        TEXT notes "Genealogist notes on island origin or separation"
        TEXT updated_at "Update timestamp"
    }

    MEDIA_ASSETS {
        TEXT id PK "Asset ID"
        TEXT file_name "File name"
        TEXT mime_type "MIME type"
        INTEGER width "Width in px"
        INTEGER height "Height in px"
        INTEGER byte_size "File size"
        TEXT sha256 "Deduplication hash"
        BLOB data "Binary data"
        TEXT created_at "Creation timestamp"
    }

    DESIGN_DOCUMENTS {
        TEXT id PK "Document ID"
        TEXT name "Document name"
        TEXT root_person_id "Root ancestor / Anchor person"
        TEXT document_kind "master or subtree"
        TEXT growth_direction "bottom_up or top_down"
        TEXT lineage_policy "patrilinear, matrilinear, or oldest_branch"
        TEXT routing_style "orthogonal_bus or organic_bezier"
        INTEGER enable_line_bridges "Line bridges enabled (0/1)"
        TEXT card_density_profile "detail, standard, compact_years, narrow"
        TEXT card_config_json "Card styling (JSON)"
        TEXT bg_asset_id FK "Reference to MEDIA_ASSETS"
        TEXT bg_config_json "Background configuration (JSON)"
        TEXT created_at "Creation timestamp"
        TEXT updated_at "Update timestamp"
    }

    DESIGN_PERSON_RULES {
        TEXT document_id PK, FK "Reference to DESIGN_DOCUMENTS"
        TEXT person_id PK "Person ID"
        INTEGER is_hidden "Hidden (0/1)"
        TEXT custom_group_key "Custom group"
        INTEGER level_offset "Level offset"
        TEXT implex_active_parent_id "Active implex parent"
        INTEGER split_children_by_marriage "Split children by marriage (0/1)"
    }

    DESIGN_GROUP_RULES {
        TEXT document_id PK, FK "Reference to DESIGN_DOCUMENTS"
        TEXT group_key PK "Group key"
        TEXT anchor_parent_id "Anchor parent"
        INTEGER max_columns_per_row "Max columns per row"
        REAL relative_delta_x "Horizontal offset"
        TEXT dock_target_group_key "Dock target group"
        TEXT custom_member_ids_json "Member list (JSON)"
        INTEGER level_override "Level override"
    }

    DESIGN_SUBTREE_MOUNTS {
        TEXT document_id PK, FK "Reference to DESIGN_DOCUMENTS"
        TEXT anchor_person_id PK "Anchor person in master"
        TEXT sub_document_id FK "Reference to subtree document"
        TEXT display_mode "inline or capsule"
        REAL relative_delta_x "Horizontal offset"
    }

    DESIGN_EDGE_WAYPOINTS {
        TEXT document_id PK, FK "Reference to DESIGN_DOCUMENTS"
        TEXT edge_key PK "Edge key"
        TEXT parent_person_id "Parent person ID"
        REAL lane_offset_delta "Track offset"
        REAL vertical_channel_delta_x "Vertical channel offset"
    }

    DESIGN_TARGET_ZONES {
        TEXT document_id PK, FK "Reference to DESIGN_DOCUMENTS"
        TEXT id PK "Target zone ID"
        TEXT name "Zone display name"
        INTEGER sort_order "Display order"
        TEXT shape_kind "Geometry shape kind"
        TEXT shape_json "Zone polygon/sector geometry (JSON)"
        TEXT guide_axis_json "Optional guide axis (JSON)"
        INTEGER allow_auto_rotation "Auto-rotation flag (0/1)"
        REAL target_fill_ratio "Target fill ratio"
    }

    DESIGN_AI_TOKEN_MAP {
        TEXT document_id PK, FK "Reference to DESIGN_DOCUMENTS"
        TEXT entity_kind PK "doc | person | group | subtree | zone | edge"
        TEXT real_id PK "Local database entity identifier"
        TEXT token_id UK "Opaque pseudonym token (n1, g1, z1, ...)"
        TEXT created_at "ISO-8601 timestamp"
    }

    DESIGN_DOCUMENTS ||--o| MEDIA_ASSETS : "references background"
    DESIGN_DOCUMENTS ||--o{ DESIGN_PERSON_RULES : "contains person rules"
    DESIGN_DOCUMENTS ||--o{ DESIGN_GROUP_RULES : "contains group rules"
    DESIGN_DOCUMENTS ||--o{ DESIGN_SUBTREE_MOUNTS : "mounts branches"
    DESIGN_DOCUMENTS ||--o{ DESIGN_EDGE_WAYPOINTS : "stores waypoints"
    DESIGN_DOCUMENTS ||--o{ DESIGN_TARGET_ZONES : "defines target zones"
    DESIGN_DOCUMENTS ||--o{ DESIGN_AI_TOKEN_MAP : "maps local AI pseudonyms"
```

### Embedded MCP Server Entities & Privacy Boundary

- `MCP_TOKEN_MAP` (`entity_kind`, `real_id`, `token_id`, `created_at`): tree-wide stable pseudonym vault (`p*`, `f*`, `b*`, `t*`), synced on person rename/merge and wiped on `.lgproj` export.
- `MCP_AUDIT_LOG` (`timestamp`, `client_profile_id`, `client_profile_name`, `tool_name`, `tier_used`, `records_returned`, `redacted_living_count`, `redacted_resn_count`, `status`, `detail`): local accountability log, wiped on `.lgproj` export.
- `AI_STAGING_PROPOSALS` (`id`, `proposal_kind`, `client_profile_name`, `tier_used`, `provenance_flag='ai_draft'`, `target_real_id`, `title`, `rationale`, `payload_json`, `status`, `created_at`, `reviewed_at`): Human-in-the-Loop staging queue, wiped on `.lgproj` export.
- `default_app_dir/mcp_config.json`: app-wide MCP configuration and SHA-256-hashed client bearer tokens stored outside `<tree>.db`.
- **Emergency Stop (Not-Aus):** `emergency_stop_mcp_server` immediately terminates the loopback listener on `127.0.0.1` and sets `auto_start_on_launch = false` in `mcp_config.json`.
- **Local AI (Ollama) Boundary:** `design_ai_local.rs` enforces loopback-only (`127.0.0.1`) execution; `Tier 3` and local media/scans are restricted exclusively to `LocalOnlyOllama` MCP profiles (`CloudSafe` maxes out at opted-in `Tier 2b`).
- **Embedded Documentation Context (`mcp_docs.rs`):** `USER_GUIDE.{de,en}.md` and `docs/ai-context/{use_cases,app_troubleshooting,ui_glossary}.json` are compiled in via `include_str!`, exposed strictly as read-only `Tier 0` (Zero-PII) tools and MCP Resources, and audited in `MCP_AUDIT_LOG`.
