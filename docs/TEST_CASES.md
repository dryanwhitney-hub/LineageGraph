# Test & Quality Assurance Specification (TEST_CASES.md)

**System:** LineageGraph  
**Document Version:** 3.5.0  
**Status:** Released QA & Test Specification  
**Date:** December 29, 2026  
**Referenced Documents:** [REQ.md](./REQ.md), [SPEC.md](./SPEC.md), [Architecture.md](./Architecture.md)

---

## Part 1: Test Strategy & Scope

### 1.1 Test Methodology & QA Architecture

LineageGraph follows a multi-layered testing and quality assurance strategy (*Testing Pyramid*) tailored to a hybrid desktop application (Tauri v2 with a Rust backend and a Vue 3 / TypeScript frontend):

```
           / \
          /   \        E2E & Manual UI Tests
         / E2E \       (Tauri desktop app, canvas panning & zoom, dialogs)
        /-------\
       /         \     Integration & Tauri IPC Tests
      / IPC / INT \    (Tauri commands, DB transactions, GEDCOM merge, scoped exports)
     /-------------\
    /               \  Unit Tests (Rust Cargo & Frontend Composables)
   /   UNIT TESTS    \ (Henry code engine, petgraph A*, recursion check, XREF gen, layout)
  /-------------------\
```

1. **Unit Tests (Rust / `cargo test`):**
   * Verification of all mathematical, graph-theoretic, GEDCOM 5.5–7.0.x, Design Studio solver/router/AI bridge, local AI, embedded MCP server/docs, and database core algorithms in [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs), [`src-tauri/src/gedcom_core.rs`](../src-tauri/src/gedcom_core.rs), [`src-tauri/src/gedcom_import_merge.rs`](../src-tauri/src/gedcom_import_merge.rs), [`src-tauri/src/gedcom_export.rs`](../src-tauri/src/gedcom_export.rs), [`src-tauri/src/csv_export.rs`](../src-tauri/src/csv_export.rs), [`src-tauri/src/gedcom_date.rs`](../src-tauri/src/gedcom_date.rs), [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src-tauri/src/design_router.rs`](../src-tauri/src/design_router.rs), [`src-tauri/src/design_solver.rs`](../src-tauri/src/design_solver.rs), [`src-tauri/src/design_ai_bridge.rs`](../src-tauri/src/design_ai_bridge.rs), [`src-tauri/src/design_ai_local.rs`](../src-tauri/src/design_ai_local.rs), [`src-tauri/src/mcp_config.rs`](../src-tauri/src/mcp_config.rs), [`src-tauri/src/mcp_data_layer.rs`](../src-tauri/src/mcp_data_layer.rs), [`src-tauri/src/mcp_server.rs`](../src-tauri/src/mcp_server.rs), [`src-tauri/src/mcp_docs.rs`](../src-tauri/src/mcp_docs.rs), [`src-tauri/src/mcp_staging.rs`](../src-tauri/src/mcp_staging.rs), [`src-tauri/src/mcp_analytics.rs`](../src-tauri/src/mcp_analytics.rs), [`src-tauri/src/mcp_chronicle.rs`](../src-tauri/src/mcp_chronicle.rs), and [`src-tauri/src/research.rs`](../src-tauri/src/research.rs).
   * Deterministic execution (145 automated tests) using in-memory databases (`Connection::open_in_memory()`) or isolated temporary directories via `cargo test --manifest-path src-tauri/Cargo.toml`.

2. **Component, Composable & Build Tests (Vue 3 / TypeScript):**
   * Validation of reactive state stores and computation logic in [`src/composables/usePersons.ts`](../src/composables/usePersons.ts), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src/composables/useShortestPath.ts`](../src/composables/useShortestPath.ts), [`src/composables/useStatistics.ts`](../src/composables/useStatistics.ts), [`src/composables/useVisualStatistics.ts`](../src/composables/useVisualStatistics.ts), [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/domain/design/contourLayoutEngine.ts`](../src/domain/design/contourLayoutEngine.ts), [`src/domain/design/edgeRouter.ts`](../src/domain/design/edgeRouter.ts), [`src/viewer/shared/lgviewFormat.ts`](../src/viewer/shared/lgviewFormat.ts), and [`scripts/test-png-mask-to-polygon.mjs`](../scripts/test-png-mask-to-polygon.mjs).
   * Validation of filter, sort, and formatting logic, as well as the canvas viewport and SVG routing.
   * Automated localization parity (`npm run check:locales`), multilingual User Guide parity/link checks (`npm run check:guide`), standalone PWA viewer build & sync (`npm run build:viewer`), and static type checking (`vue-tsc --noEmit`).

3. **Integration Tests (Tauri IPC & OS Integration):**
   * Testing the JSON-RPC protocol between `@tauri-apps/api/core::invoke()` and registered command handlers.
   * Verification of OS interactions: file-lock release on Windows during database deletion, temporary/project file generation for LaTeX compilation (`pdflatex` / `lualatex`), and native OS file dialogs via `@tauri-apps/plugin-dialog`.

---

## Part 2: Structured Test Cases by Domain

### 2.1 Domain: Family Tree & Workspace Management (TRM)

#### TC-TRM-001: Listing and Switching Family Trees
- **Traceability:** [REQ-TRM-001](./REQ.md#req-trm-001-multi-tree-management--switching) -> [SPEC-TRM-001](./SPEC.md#spec-trm-001---req-trm-001)
- **Test Type:** Unit & Integration Test (*Implemented: `tests::test_resolve_and_persist_last_active_tree` & Tauri IPC / State*)
- **Objective:** Ensure that all `.db` files present in the storage folder are discovered and loaded seamlessly without interference, and that the last active family tree is persisted and automatically reopened on restart.
- **Preconditions:** At least two databases (`BaumA.db`, `BaumB.db`) exist in the application data directory. `BaumA` is currently loaded.
- **Test Steps:**
  1. Invoke the `get_trees` IPC command.
  2. Inspect the returned list.
  3. Invoke `switch_tree("BaumB")`.
  4. Invoke `get_all_persons`.
  5. Simulate an application restart (`resolve_initial_tree_name` & `get_active_tree` via `initTrees`).
- **Expected Result:**
  * `get_trees` returns `["BaumA", "BaumB"]`.
  * `switch_tree` closes the connection to `BaumA.db`, opens `BaumB.db` without file locks, and persists `last_active_tree = "BaumB"` in `storage_config.json`.
  * `get_all_persons` returns exclusively the entities from `BaumB`.
  * On restart, `BaumB` is automatically selected and loaded instead of defaulting to `BaumA` (falling back to `BaumA` only if `BaumB` was deleted).

#### TC-TRM-002: Two-Step Safe Deletion with File-Lock Release & Preservation of Other Trees
- **Traceability:** [REQ-TRM-002](./REQ.md#req-trm-002-two-step-safe-deletion-with-file-lock-protection) -> [SPEC-TRM-002](./SPEC.md#spec-trm-002---req-trm-002)
- **Test Type:** Unit & Integration Test (*Implemented: `tests::test_delete_tree_removes_database_and_preserves_others`*)
- **Objective:** Verify that deleting a tree physically removes all associated files (`.db`, `-wal`, `-shm`, `-journal`), leaves other trees untouched, and avoids Windows file-lock errors.
- **Preconditions:** Three test databases (`delete_me.db`, `keep_a.db`, `keep_b.db`) in WAL mode exist; `delete_me` is actively connected.
- **Test Steps:**
  1. Execute `delete_tree_internal(&mut conn, &app_dir, &mut active_tree, "delete_me")`.
  2. Inspect the filesystem inside the application data directory.
  3. Verify `keep_a.db` and `keep_b.db` remain unmodified.
- **Expected Result:**
  * Connection flushes via `wal_checkpoint` and switches to an in-memory connection.
  * All `delete_me.*` files are deleted from disk.
  * `keep_a.db` and `keep_b.db` remain completely intact.
  * The returned tree list contains only `["keep_a", "keep_b"]`.

#### TC-TRM-003: Consistent Empty State After Deleting the Last Family Tree
- **Traceability:** [REQ-TRM-003](./REQ.md#req-trm-003-automatic-fallback--empty-state-handling) -> [SPEC-TRM-003](./SPEC.md#spec-trm-003---req-trm-003)
- **Test Type:** Integration Test (Frontend Orchestration & Backend)
- **Objective:** Validate that deleting the only existing family tree leaves no stale ghost state and transitions the UI cleanly to an empty state.
- **Preconditions:** Exactly one family tree (`LastTree.db`) exists.
- **Test Steps:**
  1. Complete and confirm deletion of `LastTree` in the UI.
  2. Inspect reactive state in `usePersons.ts`.
  3. Open the configuration dialog (`SettingsModal.vue`).
- **Expected Result:**
  * `delete_tree` returns an empty array `[]`.
  * `activeTree.value` is empty string `""`.
  * `persons.value` and `rootAncestors.value` are completely cleared (`[]`).
  * `SettingsModal.vue` shows the empty-state notice (*"No active family tree"*) and disables/hides the delete button.

#### TC-TRM-004: Automated Startup Version Check, Manual Check & Multilingual User Guide
- **Traceability:** [REQ-TRM-004](./REQ.md#req-trm-004-application-updates-version-checks--multilingual-user-guide) -> [SPEC-TRM-004](./SPEC.md#spec-trm-004---req-trm-004)
- **Test Type:** Unit & Integration Test (*Implemented: `tests::test_check_internet_connection`, `tests::test_build_user_guide_url` & Tauri IPC / Composable*)
- **Objective:** Validate resilient connectivity probing, silent startup behavior, manual update check in Settings, the multilingual User Guide window (`UserGuideWindow.vue`) including app-locale selection, English fallback, and non-persistent toolbar switcher, plus mandatory confirmation before download.
- **Preconditions:** Application initialized; test environment running either online or offline.
- **Test Steps:**
  1. Run `cargo test --manifest-path src-tauri/Cargo.toml -- test_check_internet_connection test_build_user_guide_url`.
  2. Invoke `check_internet_connection` in the frontend via `useAppUpdater`.
  3. On startup (`onMounted` in `App.vue`), verify offline behavior (no popup) vs. online behavior.
  4. In Settings (`SettingsModal.vue` -> section `ℹ️ About LineageGraph`), click `🔍 Check for Updates`.
  5. When a newer version is found, inspect `UpdateConfirmModal.vue` (`Remind Me Later` cancel vs. `✨ Update Now`); after a version upgrade, verify `WhatsNewModal.vue` with `renderReleaseNotesHtml` (XSS sanitization) and inspect third-party licenses (`THIRD_PARTY_LICENSES.txt`) in `ℹ️ About LineageGraph`.
  6. Switch the app language sequentially to `de`, `en`, and `fr`, click `📖 User Guide` (`open_user_guide`) for each, toggle the guide language via the guide toolbar switcher, then close and reopen the guide window.
- **Expected Result:**
  * `check_connectivity()` / `check_internet_connection()` terminates within timeout (`<= 1500 ms`) without panic or UI thread blocking.
  * Offline startup never delays or blocks application launch.
  * Manual update search in Settings displays clear status messages (up to date, offline, etc.).
  * Installation is **never** started unprompted; the confirmation modal enforces explicit user consent.
  * The guide window opens in German for `de`, English for `en`, and English fallback (with notice banner) for `fr`; toggling the guide-window language switcher does not overwrite `localStorage`, and reopening restores alignment with the configured app locale.

#### TC-TRM-005: Configurable Storage Location, Fallback & Peer Synchronization
- **Traceability:** [REQ-TRM-005](./REQ.md#req-trm-005-configurable-storage-location--peer-synchronization) -> [SPEC-TRM-005](./SPEC.md#spec-trm-005---req-trm-005)
- **Test Type:** Integration Test (Tauri IPC / Storage / Sync)
- **Objective:** Verify pre-flight directory inspection, storage directory migration, fallback behavior when the configured path is unreachable, and peer sync polling.
- **Preconditions:** App running with an active tree in the default directory; a second writable target directory exists.
- **Test Steps:**
  1. In `SettingsModal.vue` -> `Storage Location`, inspect the target directory via `inspect_storage_directory`.
  2. Switch storage location via `change_storage_directory` and confirm `get_storage_info` returns `is_custom = true`.
  3. Call `poll_storage_sync_state` and verify `genealogy_fingerprint`, `design_doc_timestamps`, and `active_peers`.
  4. Trigger `close_peer_session` on shutdown.
- **Expected Result:**
  * `inspect_storage_directory` accurately reports writability and existing `.db` files.
  * If the custom path is unreachable, fallback activates `default_data_dir` (`is_fallback_active = true`, `storage_warning != null`).
  * Peer session marker files are cleanly registered and removed on exit.

#### TC-TRM-006: Local Tree Backups & Full Database Archive
- **Traceability:** [REQ-TRM-006](./REQ.md#req-trm-006-local-tree-backups--full-database-archive) -> [SPEC-TRM-006](./SPEC.md#spec-trm-006---req-trm-006)
- **Test Type:** Integration Test (Tauri IPC / SQLite Backup)
- **Objective:** Verify that manual backups can be created, listed, restored, deleted, and archived in bulk.
- **Preconditions:** Active family tree containing at least 5 individuals.
- **Test Steps:**
  1. Call `create_tree_backup` and verify via `list_tree_backups`.
  2. Modify or delete a test person.
  3. Call `restore_tree_backup` with the backup filename created in step 1.
  4. Execute `backup_all_databases` to an export folder and test `delete_tree_backup`.
- **Expected Result:**
  * Backup file is created with a timestamp and listed accurately by `list_tree_backups`.
  * After `restore_tree_backup`, database contents match the pre-modification state exactly.
  * `backup_all_databases` copies all `.db` files to the destination folder.

---

### 2.2 Domain: Person & Relationship Master Data (DAT)

#### TC-DAT-001: Incremental XREF Generation, Sex X & Unmarried Partner Creation
- **Traceability:** [REQ-DAT-001](./REQ.md#req-dat-001-person-entry--incremental-xref-generation) -> [SPEC-DAT-001](./SPEC.md#spec-dat-001---req-dat-001)
- **Test Type:** Unit Test (*Implemented: `tests::test_get_next_individual_id`, `tests::test_add_person_unmarried_partner_creates_no_marr`*)
- **Objective:** Ensure the next free ID increments numerically past the highest existing number regardless of gaps, Sex `X` persists cleanly, and creating a person as an unmarried partner sets `is_unmarried = 1` (`1 NO MARR`).
- **Preconditions:** Database contains individuals with IDs `@I1@`, `@I2@`, `@I9@`.
- **Test Steps:**
  1. Execute `get_next_individual_id(&conn)`.
  2. Insert a person with the returned ID.
  3. Execute `get_next_individual_id(&conn)` again.
- **Expected Result:**
  * First call returns `"I10"`.
  * Second call returns `"I11"`.

#### TC-DAT-002: Batch Update of Person Data & Cascading ID Renaming
- **Traceability:** [REQ-DAT-002](./REQ.md#req-dat-002-tabular-batch-editing--validation-engine) -> [SPEC-DAT-002](./SPEC.md#spec-dat-002---req-dat-002)
- **Test Type:** Unit & Integration Test (*Implemented: `tests::test_update_persons_batch_and_traceability` & `test_update_persons_batch_rejects_invalid_xref`*)
- **Objective:** Verify atomic persistence of edited person fields and cascading foreign-key renaming across families, parent-child links, and root ancestors.
- **Preconditions:** Person `I1` is father in family `F1` with child `I2` and listed in `root_ancestors`.
- **Test Steps:**
  1. Submit an update batch renaming `I1` to `I999` and changing given name to `"Maximilian"`.
  2. Submit a batch containing an invalid ID `"I 999 with space"`.
- **Expected Result:**
  * Step 1: `individuals.id` becomes `I999`, given name becomes `Maximilian`. `families.husband_id` and `root_ancestors.person_id` update to `I999`. All links stay intact.
  * Step 2: Call fails with an invalid XREF format error and makes zero database modifications.

#### TC-DAT-003: Ancestor Recursion Guard on Parent Assignment
- **Traceability:** [REQ-DAT-003](./REQ.md#req-dat-003-parent-child-linking-with-cycle--recursion-detection) -> [SPEC-DAT-003](./SPEC.md#spec-dat-003---req-dat-003)
- **Test Type:** Unit Test (Backend Recursion Algorithm)
- **Objective:** Verify that cyclic lineage assignments (making a person their own ancestor) are reliably detected and rejected.
- **Preconditions:** Lineage chain: Grandfather `I1` -> Father `I2` -> Child `I3`.
- **Test Steps:**
  1. Attempt to assign `I3` as father of `I1` (`update_person_parents("I1", Some("I3"), None)`).
  2. Attempt to assign `I1` as father of itself (`update_person_parents("I1", Some("I1"), None)`).
- **Expected Result:**
  * Both calls fail with a recursion/cycle error message.
  * Database remains unchanged; no cycle is introduced.

#### TC-DAT-004: Marriage, Unmarried Partnership (`NO MARR`) & Child Lifecycle (Link & Unlink)
- **Traceability:** [REQ-DAT-004](./REQ.md#req-dat-004-partnership--marriage-data-management) -> [SPEC-DAT-004](./SPEC.md#spec-dat-004---req-dat-004)
- **Test Type:** Unit Test (*Implemented: `tests::test_update_family_marriage`, `tests::test_link_and_unlink_spouses`, `tests::test_link_spouses_unmarried_creates_no_marr`, `tests::test_unmarried_to_marriage_transition_preserves_children`, `tests::test_unmarried_partnership_gedcom7_roundtrip`, `tests::test_unmarried_partnership_legacy_55_fallbacks`, `tests::test_add_and_remove_child_link`*)
- **Objective:** Validate creating, modifying, transitioning (unmarried ↔ marriage while preserving children), round-tripping in GEDCOM 7.0 (`1 NO MARR`), and removing partner and parent-child relationships.
- **Preconditions:** Unlinked individuals `I1` (M) and `I2` (F), plus child `I3`.
- **Test Steps:**
  1. Call `link_spouses_internal(&mut conn, "I1", "I2")`.
  2. Execute `update_family_marriage_internal` (marriage: 1950, divorce: 1960, `is_divorced: true`).
  3. Execute `add_child_link_internal` for `I3`.
  4. Execute `unlink_family_internal` for the created family.
- **Expected Result:**
  * After step 1: New family `F...` exists with husband `I1` and wife `I2`.
  * After step 2: Marriage data and divorce flag are stored accurately in `families`.
  * After step 3: `parent_child` contains `(family, I3)`.
  * After step 4: Family and `parent_child` link are removed while `I1`, `I2`, and `I3` remain intact.

#### TC-DAT-005: Audit Fields (`CHAN`/`UID`), `RESN` & Full GEDCOM 7.0 Master Structures
- **Traceability:** [REQ-DAT-005](./REQ.md#req-dat-005-audit--revision-fields-gedcom-chan--uid) -> [SPEC-DAT-005](./SPEC.md#spec-dat-005---req-dat-005)
- **Test Type:** Unit Test (*Implemented: `tests::test_system_fields_chan_and_uid`, `tests::test_gedcom7_phase1_phase2_full_structures_roundtrip`, `tests::test_alt_name_without_primary_row_summary_and_gedcom7_export`*)
- **Objective:** Ensure every newly created person receives a UUID, every modification updates `CHAN`, and GEDCOM 7.0 master entities (`person_names`, typed `events`/`NO`, `associations`, `external_ids`, `RESN`, `PEDI`/`STAT`) round-trip cleanly.
- **Preconditions:** Individual exists in the database.
- **Test Steps:**
  1. Modify person data via `update_persons_batch_internal`.
  2. Read back the `json_data` field from SQLite.
- **Expected Result:**
  * `json_data` contains `"CHAN": {"DATE": "...", "TIME": "..."}` with the current date.
  * `_UID` contains a valid 32-character hexadecimal UUID.

#### TC-DAT-006: Single & Batch Deletion with Cascade Cleanup & Backup
- **Traceability:** [REQ-DAT-006](./REQ.md#req-dat-006-single--branch-deletion-with-automatic-backup) -> [SPEC-DAT-006](./SPEC.md#spec-dat-006---req-dat-006)
- **Test Type:** Unit & Integration Test (*Implemented: `tests::test_delete_person_and_cleanup_empty_families`*)
- **Objective:** Ensure deleting individuals cleanly cascades across dependent references (families, `parent_child`, `events`, Henry codes, `research_tasks`, `lineage_branches`) and removes orphaned empty families.
- **Preconditions:** Family `F1` with father `I1`, mother `I2`, child `I3`.
- **Test Steps:**
  1. Call `delete_person_internal(&mut conn, "I3")`.
  2. Confirm `parent_child` entry for `I3` is removed while `F1` remains with `I1` and `I2`.
  3. Call `delete_persons_batch_internal(&mut conn, &["I1".to_string(), "I2".to_string()])`.
  4. Verify `I1` and `I2` are deleted from `individuals` and the orphaned family `F1` is completely removed.
- **Expected Result:**
  * `I1`, `I2`, `I3` no longer exist in `individuals`.
  * Family `F1` is removed from `families`.
  * Zero orphaned foreign-key references or stale records remain in SQLite.

#### TC-DAT-007: Selective Person Merge with Attribute & Partner Resolution
- **Traceability:** [REQ-DAT-007](./REQ.md#req-dat-007-selective-person-merge-with-conflict-resolution) -> [SPEC-DAT-007](./SPEC.md#spec-dat-007---req-dat-007)
- **Test Type:** Unit & Integration Test (*Implemented: `tests::test_merge_persons_selective_fields`*)
- **Objective:** Verify that merging selectively adopts master attributes, rebinds children and spouses to the target person, deduplicates events, and records an audit note.
- **Preconditions:** Target person `I_TARGET` and source person `I_SOURCE`, each with their own child and spouse.
- **Test Steps:**
  1. Call `merge_persons_internal` with:
     - `given_name`: `"Johann Heinrich"` (from source)
     - `surname`: `"Weber"` (from target)
     - `birth_date`: `"1800-01-01"`
     - `parent_family_source`: `"target"`
     - `audit_note`: `"Merged on 2026-11-09."`
  2. Inspect `I_TARGET` and `I_SOURCE`.
- **Expected Result:**
  * `I_TARGET` has `given_name = "Johann Heinrich"`, `birth_date = "1800-01-01"`.
  * Children and spouses of `I_SOURCE` are now linked to `I_TARGET`.
  * `I_SOURCE` no longer exists in `individuals`.
  * `I_TARGET`'s `json_data` contains the audit note in `NOTE`.

#### TC-DAT-008: Multilingual Date Normalization & Display Formatting
- **Traceability:** [REQ-DAT-008](./REQ.md#req-dat-008-multilingual-date-normalization--configurable-formatting) -> [SPEC-DAT-008](./SPEC.md#spec-dat-008---req-dat-008)
- **Test Type:** Unit & Component Test (`gedcom_date.rs`, `useDateFormat.ts`, `DateInput.vue`)
- **Objective:** Verify normalization of multilingual user inputs to canonical GEDCOM format and runtime switching of display formats.
- **Preconditions:** `DateInput.vue` open inside `PersonDetailsDrawer.vue`.
- **Test Steps:**
  1. Run unit tests in `gedcom_date.rs` via `cargo test --manifest-path src-tauri/Cargo.toml`.
  2. Enter localized strings such as `"14. März 1890"`, `"ca. 1850"`, `"ABT 1850"`, or `"14/11/2026"` in `DateInput.vue` and blur the field.
  3. Switch display format in `SettingsModal.vue` among `locale`, `dd.mm.yyyy`, `yyyy-mm-dd`, `mm/dd/yyyy`, and `gedcom`.
- **Expected Result:**
  * `normalizeDateInputToGedcom` produces canonical GEDCOM (e.g., `14 MAR 1890`, `ABT 1850`).
  * `formatDisplayDate` immediately formats the stored GEDCOM string according to the active `DateFormatOption`.

---

### 2.3 Domain: Genealogical Calculations & Algorithms (ALG)

#### TC-ALG-001: Multi-Proband Management, Central Branches & Independent Numbering Ranges
- **Traceability:** [REQ-ALG-001](./REQ.md#req-alg-001-multi-proband-management-multi-root--central-branches) -> [SPEC-ALG-001](./SPEC.md#spec-alg-001---req-alg-001)
- **Test Type:** Integration & Unit Test (*Implemented: Rust Backend `tests::test_lineage_branches_crud_and_unique_constraint`, `tests::test_lineage_branches_migration_from_latex_book_configs`, `tests::test_lineage_branches_cascades_on_rename_merge_delete`, `tests::test_remove_root_ancestor_preserves_or_deletes_branches_and_cleanup`, `tests::test_root_ancestor_metadata_and_migration`*)
- **Objective:** Prove that multiple root ancestors (including `name`, `short_code`, `color`, `notes`) and hierarchical central branches (`lineage_branches`) are managed, migrated, cascaded on rename/merge/delete, and inherited accurately onto descendants via `resolveLineageBranchIndex`.
- **Preconditions:** Database containing two separate family lines.
- **Test Steps:**
  1. Call `add_root_ancestor("I1", "1")`, `add_root_ancestor("I100", "A")`, and `upsert_lineage_branch` for main and sub-branches.
  2. Run `calculate_henry_codes_from_roots` and inspect `resolveLineageBranchIndex` in the frontend.
  3. Verify ID rename, person merge, and person/root deletion cascades via `cargo test`.
- **Expected Result:**
  * Descendants of `I1` receive codes starting with `1` (e.g., `11`, `12`); descendants of `I100` start with `A`.
  * `lineage_branches` enforces `UNIQUE(root_person_id, anchor_person_id)` and cascades cleanly on rename/merge/delete; `cleanup_orphaned_lineage_branches` cleans orphaned branches after root removal.
  * `resolveLineageBranchIndex` nests sub-branches under parent branches and inherits branch membership down to descendants.

#### TC-ALG-002: Patrilinear/Matrilinear Henry Code Calculation with Chronological Sibling Ordering
- **Traceability:** [REQ-ALG-002](./REQ.md#req-alg-002-chronological--patrilinearmatrilinear-henry-code-calculation) -> [SPEC-ALG-002](./SPEC.md#spec-alg-002---req-alg-002)
- **Test Type:** Unit Test (*Implemented: `tests::test_henry_code_matrilinear_when_father_not_in_tree_and_patrilinear_when_both_in_tree` & `tests::test_birth_date_sorting_of_descendants`*)
- **Objective:** Verify patrilinear precedence, matrilinear fallback, and strict chronological birth-date ordering of siblings.
- **Preconditions:** Proband `I1` has three children: Child A (b. 1885), Child B (b. 1880), Child C (b. 1890).
- **Test Steps:**
  1. Execute Henry code calculation.
  2. Inspect assigned codes for Child B, Child A, and Child C.
- **Expected Result:**
  * Oldest Child B (b. 1880) receives suffix `1` (code `11`).
  * Middle Child A (b. 1885) receives suffix `2` (code `12`).
  * Youngest Child C (b. 1890) receives suffix `3` (code `13`).

#### TC-ALG-003: Shortest Relationship Path (A* & BFS Graph Search)
- **Traceability:** [REQ-ALG-003](./REQ.md#req-alg-003-shortest-relationship-path-a--bfs-graph-search) -> [SPEC-ALG-003](./SPEC.md#spec-alg-003---req-alg-003)
- **Test Type:** Unit & Integration Test (Petgraph & Frontend Composable)
- **Objective:** Locate the shortest connecting path between two distant individuals across parent, descendant, and spouse edges.
- **Preconditions:** Persons A and B are second cousins sharing great-grandfather U.
- **Test Steps:**
  1. Invoke `find_relationship_path("A", "B")` via IPC.
  2. Invoke `findShortestPathWithSpouses` in `useShortestPath.ts` with the same IDs.
- **Expected Result:**
  * Both calls return `[A, Father_A, Grandfather_A, U, Grandfather_B, Father_B, B]`.
  * Frontend populates all path IDs in `highlightedPathIds`.

---

### 2.4 Domain: User Interface & Views (UI)

#### TC-UI-001: Table Filtering, Sorting & Column Configuration
- **Traceability:** [REQ-UI-001](./REQ.md#req-ui-001-interactive-data-table-with-sorting--multi-filters) -> [SPEC-UI-001](./SPEC.md#spec-ui-001---req-ui-001)
- **Test Type:** Component Test (Vue / `PersonTableView.vue`)
- **Objective:** Verify accurate filtering across combined text, date, and branch criteria, plus sorting by Henry code, branch, and name.
- **Preconditions:** 500 test individuals loaded into `persons.value`.
- **Test Steps:**
  1. Set Surname column filter to `"Weber"`.
  2. Set Birth Place filter to `"Münster"`.
  3. With an active proband, narrow via the Branch filter (including the *"incl. sub-branches"* / *"Direct line only"* toggle) and select multiple generations (e.g., Generation 2 and Generation 4) in the Generation multi-select popover.
  4. Enable sorting by Birth Date and Branch columns.
  5. Drag a column header directly in `PersonTableView.vue` to a new position, then open `SettingsModal.vue` -> **Table View** to verify the synced order; drag an attribute row by its grip handle in Settings and press `Escape` during a second drag to verify cancellation.
- **Expected Result:**
  * Table displays only individuals matching the combined Surname, Birth Place, Branch, and selected Generations criteria, and `activeFilterCount` reflects the active Generation multi-select.
  * Rows sort chronologically in ascending birth-date order; clicking a header without dragging still toggles sort.
  * Dragging a column header reorders the column without triggering a sort toggle, immediately updates the Settings matrix order and detail drawer, persists across reload, and preserves hidden columns; cancelling with `Escape` leaves the order unchanged.

#### TC-UI-002: Infinite-Canvas Panning, Zooming & Node Exploration
- **Traceability:** [REQ-UI-002](./REQ.md#req-ui-002-infinite-canvas-family-tree-visualization) -> [SPEC-UI-002](./SPEC.md#spec-ui-002---req-ui-002)
- **Test Type:** UI / Component Test (`TreeCanvasView.vue`, `TreeNode.vue`)
- **Objective:** Smooth zooming (20%–250%), viewport panning, branch jumping, and interactive spouse/ancestor expansion.
- **Preconditions:** Tree open in Canvas view.
- **Test Steps:**
  1. Scroll mouse wheel up (zoom in).
  2. Drag the canvas while holding mouse button (pan).
  3. Click the spouse badge on a person node.
  4. Select a defined branch from the toolbar *"🌿 Jump to branch..."* menu.
- **Expected Result:**
  * Zoom factor increases up to the 2.5 (250%) cap.
  * CSS transform `translate(x, y) scale(zoom)` tracks cursor movement smoothly.
  * Spouse cluster expands horizontally with a red connector line.
  * Canvas centers on `anchor_person_id`; anchor nodes render colored branch badges (`short_code || name`) and descendants show a colored left border strip.

#### TC-UI-003: 3-Tab Slide-Over Detail Drawer, `RESN` Unlock, Sanitized HTML Notes & Relative Jump
- **Traceability:** [REQ-UI-003](./REQ.md#req-ui-003-slide-over-detail-drawer--kinship-inspector) -> [SPEC-UI-003](./SPEC.md#spec-ui-003---req-ui-003)
- **Test Type:** Component Test (`PersonDetailsDrawer.vue`, `PersonGedcom7Tabs.vue`, `sanitizeGedcomHtml.ts`)
- **Objective:** Instant refresh of details and relationship lists on relative/association jumps, full 3-tab inspection (**Overview**, **Timeline**, **Assoc. & Notes**), temporary session unlock for `RESN: LOCKED` records, and strict allowlist sanitization of GEDCOM 7.0 `MIME text/html` notes.
- **Preconditions:** Detail drawer open for person `I1`. Person `I2` appears in the children list.
- **Test Steps:**
  1. Click child entry `I2` in the drawer.
- **Expected Result:**
  * `jump-to` event is emitted with ID `I2`.
  * `selectedPerson` switches to `I2`.
  * Detail drawer renders `I2` with `I1` shown in its Parents list.

#### TC-UI-004: Free Quick Query Modal
- **Traceability:** [REQ-UI-004](./REQ.md#req-ui-004-free-quick-query-modal) -> [SPEC-UI-004](./SPEC.md#spec-ui-004---req-ui-004)
- **Test Type:** Component Test (`FreeQueryModal.vue`)
- **Objective:** Fast filtering across up to 4 concurrent criteria capped at 30 matching records.
- **Preconditions:** Modal opened from menu or shortcut.
- **Test Steps:**
  1. Enter surname `"Meyer"` and birth year `"1900"`.
  2. Click the first result row.
- **Expected Result:**
  * Live filter immediately renders matching records.
  * Clicking selects the person, closes the modal, and centers the active view.

#### TC-UI-005: Localization Switching (DE / EN / FR / PT), Key Parity & Guide Checks
- **Traceability:** [REQ-UI-005](./REQ.md#req-ui-005-full-internationalization-de--en--fr--pt) -> [SPEC-UI-005](./SPEC.md#spec-ui-005---req-ui-005)
- **Test Type:** Component & Build Test (`i18n.ts`, `registry.ts`, `GlobalTooltip.vue`, `UserGuideWindow.vue`, `scripts/check-locales.mjs`, `scripts/check-user-guide.mjs`)
- **Objective:** Complete UI translation upon runtime locale changes, full key parity across all 4 locale files, viewport-aware `GlobalTooltip` rendering on `data-tooltip` controls, and chapter/link parity across guide languages.
- **Preconditions:** Active language set to `de`.
- **Test Steps:**
  1. Execute `npm run check:locales` and `npm run check:guide`.
  2. Switch language sequentially via `LanguageSelector.vue` / `SettingsModal.vue` to `en`, `fr`, and `pt`.
  3. Inspect table headers, drawer labels, statistics tabs, and menu items.
- **Expected Result:**
  * `check-locales.mjs` reports 0 missing keys across `de.json`, `en.json`, `fr.json`, and `pt.json`.
  * `check-user-guide.mjs` reports complete chapter and glossary anchor parity between `USER_GUIDE.de.md` and `USER_GUIDE.en.md` and 0 broken internal links.
  * All visible strings update immediately to the selected language; `<html lang="...">` updates accordingly.

#### TC-UI-006: Genealogical Statistics View (5 Tabs, Living Relatives Timeline, Visual Analytics & Drilldown)
- **Traceability:** [REQ-UI-006](./REQ.md#req-ui-006-genealogical-statistics--analytics-view) -> [SPEC-UI-006](./SPEC.md#spec-ui-006---req-ui-006)
- **Test Type:** Component & Unit Test (`useStatistics.ts`, `useVisualStatistics.ts`, `gedcomDate.ts`, `StatisticsView.vue`, `DemographicsTab.vue`, `VisualizationsTab.vue`, `D3LivingTimelineChart.vue`)
- **Objective:** Accurate computation of demographic (incl. Living Relatives Over Time), family, name/place, branch comparison, data-quality/implex, and 8 visual-analytics D3 charts with interactive drilldown.
- **Preconditions:** Multi-generation tree with verified and approximate (`ABT`/`BEF`/`AFT`/`BET`) birth/death dates, branches, and at least one implex case loaded.
- **Test Steps:**
  1. Switch to `📊 Statistics` (`StatisticsView.vue`) and inspect all 5 tabs (`Demographics`, `Families`, `Names & Places`, `Quality & Structure`, and `Visual Analytics`).
  2. Vary `Sex` (incl. `X`), `Period` (`yearFrom`/`yearTo`), `Exact dates only`, `Proband`, and `Branch` filters.
  3. In **Demographics → Living Relatives Over Time (`D3LivingTimelineChart.vue`)**, toggle **Strict** vs. **Estimated** mode, change sampling step size (`1`/`5`/`10` yrs), cycle stacking modes (`Total`, `Sex`, `Age`, `Branch`), select a **Focus Person** with kinship degree (`1`–`5`) and `incl. spouses`, and click a reference year or KPI card (`Estimated` / `Excluded` / `Contemporaries`).
  4. In **Visual Analytics (`VisualizationsTab.vue`)**, inspect Sunburst (360°/180°, double-click focus), Polar Rose, Heatmap, Streamgraph, Migration/Occupation Sankey, Chord, Circle Pack, and Force Network charts, and click a chart segment to open the drilldown panel, then click `Open in Table`.
- **Expected Result:**
  * All D3 charts (`D3BarChart`, `D3GroupedBarChart`, `D3LineChart`, `D3LivingTimelineChart`, and the 8 visual-analytics charts), KPI cards, and the implex/branch comparison tables update reactively on filter changes.
  * In Living Relatives Over Time, `Strict` counts only verified/assumed-alive persons while `Estimated` transparently supplements missing dates using century/overall averages and GEDCOM bounds; the drilldown lists exact matching individuals with age and estimation context and navigates directly to the Table/Details view.

---

### 2.5 Domain: Family Tree Design Studio (DSG)

#### TC-DSG-001: Hierarchical Pedigree Layout Generation & Sub-Lane Resolution
- **Traceability:** [REQ-DSG-001](./REQ.md#req-dsg-001-automatic-hierarchical-pedigree-layout--growth-direction) -> [SPEC-DSG-001](./SPEC.md#spec-dsg-001---req-dsg-001)
- **Test Type:** Unit Test (`contourLayoutEngine.ts`, `sceneGraphBuilder.ts`)
- **Objective:** Collision-free placement of dense descendant branches honoring minimum spacing and automatic vertical sub-lane staggering.
- **Preconditions:** Large family with 8 children, 5 of whom have founded families of their own.
- **Test Steps:**
  1. Compute layout with horizontal spacing and automatic sub-lane resolution enabled.
  2. Check X and Y bounding boxes of all placed person cards for overlaps.
- **Expected Result:**
  * No two person cards have overlapping bounding boxes.
  * Crowded sibling groups stagger cleanly across sub-lanes.

#### TC-DSG-002: Bottom-Up Track Assignment, Lineage Implex Resolution & SVG Line Bridges
- **Traceability:** [REQ-DSG-002](./REQ.md#req-dsg-002-orthogonal--organic-edge-routing-track-assignment--line-bridges) -> [SPEC-DSG-002](./SPEC.md#spec-dsg-002---req-dsg-002)
- **Test Type:** Unit & Component Test (`edgeRouter.ts`, `designSceneExport.ts`, `DesignConnectorLayer.vue`)
- **Objective:** Verify greedy track assignment for bottom-up and top-down layouts (zero horizontal interval overlap with padding; outer-spanning buses sit closer to the parent node to prevent vertical crossings), lineage policy implex resolution, and SVG line bridges.
- **Preconditions:**
  1. Two or more connectors fan out between parent nodes and child/sibling groups (e.g., inner bus `[300, 500]` and outer bus `[100, 480]`).
  2. A child has both father and mother present as descendants in the visible tree (implex case).
- **Test Steps:**
  1. Run edge routing in `edgeRouter.ts` and SVG export via `designSceneExport.ts`.
  2. Inspect assigned track indices and connected parent cards.
- **Expected Result:**
  * Narrower bus `[300, 500]` receives Track 0 (closer to children), while wider bus `[100, 480]` receives Track 1 (closer to parent), eliminating crossings.
  * Non-overlapping intervals share tracks cleanly.
  * Under patrilinear policy, the implex child group connects only to the father card.
  * Unavoidable intersections include arc jump path commands (`A 8 8 0 0 1 ...`).

#### TC-DSG-003: Dynamic Card Styling (Colors, Dimensions, Density Profiles & Badges)
- **Traceability:** [REQ-DSG-003](./REQ.md#req-dsg-003-fully-configurable-person-cards--density-profiles) -> [SPEC-DSG-003](./SPEC.md#spec-dsg-003---req-dsg-003)
- **Test Type:** Component Test (`DesignPersonCard.vue`, `cardMetrics.ts`)
- **Objective:** Proper rendering of gender-specific color schemes, density profiles (`detail`, `standard`, `compact_years`, `narrow`), and configured metadata badges.
- **Preconditions:** Female person card rendered with `femaleBgColor: '#fce4ec'`, `showHenryCode: true`.
- **Test Steps:**
  1. Inspect computed CSS styles and DOM nodes of the card.
- **Expected Result:**
  * Card background matches `#fce4ec`.
  * Henry code badge is visibly rendered.

#### TC-DSG-004: Background Image Upload & SQLite BLOB Persistence
- **Traceability:** [REQ-DSG-004](./REQ.md#req-dsg-004-background-styling--media-asset-persistence) -> [SPEC-DSG-004](./SPEC.md#spec-dsg-004---req-dsg-004)
- **Test Type:** Integration Test (`design_repo.rs`, `useDesignStudioStore.ts`, `DesignSidebar.vue`)
- **Objective:** Upload, configure opacity/scale, deduplicate via SHA-256, and persistently store/reload a coat of arms or background image in `media_assets`.
- **Preconditions:** Design Studio open; local image file `wappen.png` available.
- **Test Steps:**
  1. Select image via `DesignSidebar.vue`.
  2. Set opacity to `35%`.
  3. Reload the document and inspect background rendering.
- **Expected Result:**
  * Image binary is stored deduplicated in SQLite `media_assets` with SHA-256 hash.
  * After reload, the image renders behind the tree at 0.35 opacity.

#### TC-DSG-005: Undo/Redo History, Proband Design Creation & Isolated Layout Persistence
- **Traceability:** [REQ-DSG-005](./REQ.md#req-dsg-005-document-persistence-v2-file-io--undoredo-history) -> [SPEC-DSG-005](./SPEC.md#spec-dsg-005---req-dsg-005)
- **Test Type:** Integration & Composable Test (`useDesignStudioStore.ts`, `DesignSidebar.vue`, `DesignCanvas.vue`, `design_repo.rs`)
- **Objective:** Revert/reapply editing actions, create new design documents per proband without auto-load collisions, and export/import portable JSON files cleanly.
- **Preconditions:** Proband `I1` has saved design `"Print v1"`; proband `I10` has no saved design yet.
- **Test Steps:**
  1. Hide/collapse a branch and execute `undo()`.
  2. Switch root proband from `I1` to `I10`.
  3. Confirm a fresh layout for `I10` builds rather than loading `I1`'s document.
  4. Trigger "New Design" for `I1` and confirm a fresh default document is created without overwriting `"Print v1"`.
  5. Export design as JSON via `save_design_file` and re-import via `read_design_file`.
- **Expected Result:**
  * After `undo()`, the branch visibility restores accurately.
  * Switching to `I10` preserves clean proband isolation.
  * JSON export/import round-trips the full design configuration losslessly.

#### TC-DSG-006: Hierarchical Master & Subtree Layouts (Subtree Composition & Central Branches)
- **Traceability:** [REQ-DSG-006](./REQ.md#req-dsg-006-hierarchical-master--subtree-layouts-subtree-composition) -> [SPEC-DSG-006](./SPEC.md#spec-dsg-006---req-dsg-006)
- **Test Type:** Unit & Integration Test (`design_repo.rs`, `sceneGraphBuilder.ts`, `useDesignStudioStore.ts`, `useLineageBranches.ts`)
- **Objective:** Verify isolated creation and storage of `subtree` design documents, bidirectional branch sync with `lineage_branches`, automatic anchor isolation from sibling groups, outward push collision avoidance in master layouts, and read-only lock behavior for inline mounts vs. capsule badges.
- **Preconditions:** Family tree with root ancestor `I1`, descendant `I10` in a sibling group with `I11` and `I12`, where `I10` has descendants (`I101`, `I102`).
- **Test Steps:**
  1. Save a `master` document for `I1` and a `subtree` document anchored at `I10`.
  2. Mount the subtree document on `I10` inside the master document (`design_subtree_mounts`).
  3. Inspect the resulting scene graph: verify `I10` isolates cleanly and adjacent siblings/branches push outward with zero overlap.
  4. Verify inline mount renders descendants read-only while capsule mode hides subtree details behind a compact badge; verify central branch creation/deletion stays synced when enabled.
  5. Switch into subtree editing mode and return to the master document.
- **Expected Result:**
  * Backend stores and resolves `design_subtree_mounts` cleanly; central `lineage_branches` reflect/mount properly.
  * Outward push maintains zero overlap across sibling groups.
  * Embedded subtree nodes respect `isReadOnly` locks in master view and preserve full editing state when switching back to the subtree document.

#### TC-DSG-007: Encrypted Project Export & Import (`.lgproj`)
- **Traceability:** [REQ-DSG-007](./REQ.md#req-dsg-007-encrypted-project-export--import-lgproj) -> [SPEC-DSG-007](./SPEC.md#spec-dsg-007---req-dsg-007)
- **Test Type:** Unit & Integration Test (`design_repo.rs`, `useDesignStudioStore.ts`)
- **Objective:** Verify AES-256-GCM encryption with PBKDF2-HMAC-SHA256, failure handling on wrong password, and full project restoration including `media_assets`.
- **Preconditions:** Design document with at least one mounted subtree document and one uploaded background asset (`media_assets`).
- **Test Steps:**
  1. Execute `export_encrypted_project` with passphrase `"secret123"` and verify the `LGPROJ01` magic header on disk.
  2. Call `import_encrypted_project` with an incorrect passphrase (`"wrong"`).
  3. Call `import_encrypted_project` with the correct passphrase (`"secret123"`) into a clean target database.
- **Expected Result:**
  * Wrong passphrase fails cleanly with a decryption error without mutating the target database.
  * Correct passphrase restores master document, mounted subtrees, all rule tables, and `media_assets` in full.

#### TC-DSG-008: Zero-PII AI Layout Exchange & Re-Hydration (`.lgai.json`)
- **Traceability:** [REQ-DSG-008](./REQ.md#req-dsg-008-zero-pii-ai-layout-exchange--re-hydration-lgaijson) -> [SPEC-DSG-008](./SPEC.md#spec-dsg-008---req-dsg-008)
- **Test Type:** Unit & Integration Test (`design_ai_bridge::tests::*`, `AiLayoutExchangeModal.vue`)
- **Objective:** Verify zero PII leakage in `zero_pii` exports, stable iterative token persistence, stripping of `design_ai_token_map` on `.lgproj` export, `is_pinned` protection, and geometry violation reporting during re-hydration.
- **Preconditions:** Design document containing individuals with canary PII strings (including readable GEDCOM XREFs and custom group keys), target zones, and at least one pinned person.
- **Test Steps:**
  1. Execute `test_zero_pii_export_strips_all_canaries` and assert that none of the canary names, places, XREFs, custom group keys, zone names, or filenames appear in the serialized `.lgai.json`.
  2. Execute `test_token_stability_and_lgproj_sanitization` across repeated exports, a newly added descendant, `reset_document_tokens`, and an encrypted `.lgproj` roundtrip.
  3. Execute `test_rehydration_respects_pins_and_reports_violations` with modified group/card placements, edge waypoints, an out-of-bounds group, a move attempt on a pinned card, and an embedded PNG background.
  4. Execute `test_rigid_subtree_blocks_preserve_internal_layout_and_apply_mount_transform` with `treat_subtrees_as_rigid_blocks = true` on a master + mounted subtree bundle.
  5. Execute `node scripts/test-png-mask-to-polygon.mjs` verifying alpha-transparency masks (rectangle + noise speck), dark-on-white circle masks, white-on-black masks, and blank-image rejection.
- **Expected Result:**
  * Zero canary substrings appear in `zero_pii` output; tokens remain stable across iterations and are empty (`0` rows) in decrypted `.lgproj` snapshots.
  * Pinned elements retain their original offsets; movable elements, waypoints, and PNG backgrounds are re-hydrated; out-of-bounds/overlap violations are accurately reported.
  * With `treat_subtrees_as_rigid_blocks = true`, internal subtree group/card/waypoint rules remain 100% unchanged (`skipped_rigid_subtree_items == 3`), while `subtree_mounts.auto_transform` and `target_zone_id` update cleanly.
  * PNG contour mask extraction yields exact 4-corner normalized `[0, 1]` rectangles, smooth 24–120-vertex circles within radius tolerance, ignores small noise specks, and cleanly rejects contrastless images.

#### TC-DSG-009: Strictly Local Direct AI Execution, Loopback Guard & Hardware Advisor
- **Traceability:** [REQ-DSG-009](./REQ.md#req-dsg-009-strictly-local-direct-ai-layout-execution-hardware-advisor--1-click-setup-127001) -> [SPEC-DSG-009](./SPEC.md#spec-dsg-009---req-dsg-009)
- **Test Type:** Unit & Integration Test (`design_ai_local::tests::*`, `LocalAiSettingsPane.vue`)
- **Objective:** Verify strict loopback-only URL validation, hardware-tier recommendation using exclusively curated EU/US models (no Chinese models), disk-space warnings, Vision wireframe PNG validation/payload construction, and collision-free native Rust tree-silhouette placement.
- **Preconditions:** None (pure deterministic unit tests in `design_ai_local.rs`).
- **Test Steps:**
  1. Execute `test_loopback_guard_rejects_non_localhost` and `test_ollama_default_endpoint_config` verifying `DEFAULT_OLLAMA_ENDPOINT` (`http://127.0.0.1:11434`), custom local Ollama ports, binary resolution, and rejection of cloud URLs, LAN IPs (`192.168.1.10`, `10.0.0.5`), HTTPS, and userinfo-spoofed URLs.
  2. Execute `test_hardware_model_recommendation_no_china` across high (24 GB), medium (12 GB), compact (8 GB) VRAM profiles and low disk space (6 GB free).
  3. Execute `test_native_tree_silhouette_optimizer_zero_overlaps` on a 2-branch graph (30 cards) and assert 2 generated tree contours, 30 placed cards, generated waypoints, and `0` pairwise overlaps.
  4. Execute `test_native_optimizer_rigid_subtree_blocks_collision_free` on a master + 2 embedded subtrees with `treat_subtrees_as_rigid_blocks = true`.
  5. Execute `test_wireframe_png_data_url_validation`, `test_chat_payload_vision_vs_text_only`, and `test_validate_ollama_model_tag_and_origin_inference` verifying strict PNG data-URL header/size validation (`<= 6 MB`, rejecting SVG/JPEG/HTTP/invalid base64), multimodal `image_url` payloads for Gemma 4 Vision models vs. text-only payloads, Ollama tag sanitization, and EU/US/CN origin inference.
- **Expected Result:**
  * All non-loopback endpoints are rejected; all curated models belong exclusively to EU/US providers; low disk space triggers a warning and fallback model; native optimizer achieves `0` card overlaps.
  * Rigid embedded subtrees are placed collision-free solely via `subtree_placements`, leaving all internal subtree nodes, groups, and edges untouched.
  * Valid PNG data URLs pass and build multimodal `image_url` payloads for Vision models; invalid/oversized/non-PNG inputs are rejected cleanly, and text-only models receive plain text payloads.

#### TC-DSG-010: Poster Board Composer (`Tafel-Composer`), Detached Panels & QR Anchor Export
- **Traceability:** [REQ-DSG-010](./REQ.md#req-dsg-010-poster-board-composer-tafel-composer--detached-stem-panels-master-overview-toggle--qr-anchors) -> [SPEC-DSG-010](./SPEC.md#spec-dsg-010---req-dsg-010)
- **Test Type:** Unit & Persistence Test (`design_repo::tests::test_tafel_composer_detached_panel_and_master_root_toggle_roundtrip`, `scripts/test-tafel-composer.mjs`)
- **Objective:** Verify SQLite/JSON round-trip persistence for `show_master_root_tree`, `detached_panel` mounts, and `show_panel_qr_codes`, collision-free Auto-Grid placement (respecting pinned panels), and nested vector QR extraction for single-file SVG poster exports.
- **Test Steps:**
  1. Run `cargo test --manifest-path src-tauri/Cargo.toml --lib test_tafel_composer_detached_panel_and_master_root_toggle_roundtrip`.
  2. Run `node scripts/test-tafel-composer.mjs`.
- **Expected Result:**
  * Legacy JSON without `show_master_root_tree` defaults to `true`; `detached_panel` and QR settings persist cleanly.
  * Auto-Grid places unpinned panels with zero pairwise overlaps below master bounds (or from origin when hidden) and skips pinned panels.
  * Nested SVG QR extraction preserves `viewBox` and decodes accurately via `jsQR`.

---

### 2.6 Domain: Import & Differential Data Reconciliation (IMP)

#### TC-IMP-001: Atomic Full GEDCOM & GEDZIP Import (5.5 – 7.0.x)
- **Traceability:** [REQ-IMP-001](./REQ.md#req-imp-001-atomic-full-gedcom--gedzip-import-55--70x) -> [SPEC-IMP-001](./SPEC.md#spec-imp-001---req-imp-001)
- **Test Type:** Unit & Integration Test (`gedcom_core::tests::*`, `tests::test_gedcom7_phase1_phase2_full_structures_roundtrip`, `parser::import_gedcom`)
- **Objective:** Complete, error-free import of individuals, families, marriage dates, shared notes, locations, and parent-child links across GEDCOM 5.5, 5.5.1, 5.5EL, 5.5.5, 7.0.x, and GEDZIP `.gdz` archives.
- **Preconditions:** Valid GEDCOM / GEDZIP test files across versions and encodings (UTF-8, UTF-16, Windows-1252, ANSEL).
- **Test Steps:**
  1. Run `gedcom_core::parse_gedcom_file(&file_path)` and `parser::import_gedcom(&mut conn, &file_path)`.
  2. Verify decoded characters, `CHIL`/`FAMC` `parent_child` links, `_LOC` places, `SNOTE`/`NOTE` resolution, and `PHRASE` dates.
- **Expected Result:**
  * All supported versions and `.gdz` archives import accurately without data loss.
  * GEDCOM 6.0 XML is rejected cleanly with an error message.
  * Transaction rolls back completely on parser/DB error.

#### TC-IMP-002: GEDCOM Staging & Heuristic Confidence Matching
- **Traceability:** [REQ-IMP-002](./REQ.md#req-imp-002-smart-gedcom-staging--matching) -> [SPEC-IMP-002](./SPEC.md#spec-imp-002---req-imp-002)
- **Test Type:** Unit Test (`stage_gedcom_for_merge`)
- **Objective:** Reliable person matching by XREF, name, and vital dates without modifying the database.
- **Preconditions:** Database holds `Johann Weber (b. 1850)`. Import file holds the same `Johann Weber` plus a new person `Maria Schulte`.
- **Test Steps:**
  1. Execute `stage_gedcom_for_merge(&conn, &file_path)`.
  2. Inspect the resulting `GedcomMergePlan`.
- **Expected Result:**
  * `Johann Weber` is classified under `mapped_persons` with high confidence (`>= 80`).
  * `Maria Schulte` is classified under `new_persons`.
  * The database remains untouched (read-only during staging).

#### TC-IMP-003: Differential 3-Way Merge with Conflict Resolution
- **Traceability:** [REQ-IMP-003](./REQ.md#req-imp-003-differential-3-way-merge-with-conflict-resolution) -> [SPEC-IMP-003](./SPEC.md#spec-imp-003---req-imp-003)
- **Test Type:** Unit & Integration Test (*Implemented: `tests::test_gedcom_merge_matching_diff_and_execution`*)
- **Objective:** Execute a detailed merge plan applying field-by-field decisions between existing database and imported values.
- **Preconditions:** DB death date is empty; import provides `1920`. Birth place conflicts (`"Münster"` vs. `"Muenster (Westf)"`).
- **Test Steps:**
  1. Pass resolution setting death date to `"import"` and keeping birth place on `"db"`.
  2. Execute `apply_gedcom_merge(&mut conn, resolution)`.
- **Expected Result:**
  * Death date updates to `1920`.
  * Birth place stays `"Münster"`.
  * `MergeResultStats` reports 1 updated person and 0 errors.

---

### 2.7 Domain: Multi-Format Export & Chronicle Generation (EXP)

#### TC-EXP-001: Scoped GEDCOM 7.0 & GEDZIP Export
- **Traceability:** [REQ-EXP-001](./REQ.md#req-exp-001-scoped-gedcom-70--gedzip-export) -> [SPEC-EXP-001](./SPEC.md#spec-exp-001---req-exp-001)
- **Test Type:** Unit Test (*Implemented: `tests::test_gedcom_export_scopes`, `tests::test_gedcom7_export_compliance_and_gedzip_roundtrip`, `tests::test_gedcom7_phase1_phase2_full_structures_roundtrip`, `tests::test_unmarried_partnership_gedcom7_roundtrip`*)
- **Objective:** Validate that GEDCOM 7.0 export strictly honors `All`, `Descendants`, `Ancestors`, and `SpecificList` scopes, GEDCOM 7.0 syntax (`2 VERS 7.0`, `PHRASE`, `SCHMA`, `CONT`, `UID`), and `.gdz` GEDZIP packaging.
- **Preconditions:** 3-generation family tree (grandparents, parents, children) with spouses.
- **Test Steps:**
  1. Export with scope `Descendants { person_id: "Father", include_spouses: false }` and `All` to `.ged` and `.gdz`.
  2. Inspect the generated GEDCOM 7.0 structure and re-import the `.gdz` archive.
- **Expected Result:**
  * File contains only Father and his children; grandparents and excluded spouses are omitted.
  * Output conforms to GEDCOM 7.0 (`2 VERS 7.0`, no `CHAR`/`FORM`/`CONC`) and `.gdz` roundtrips cleanly.

#### TC-EXP-002: Structured CSV Export with Delimiter & UTF-8 BOM
- **Traceability:** [REQ-EXP-002](./REQ.md#req-exp-002-structured-csv-export) -> [SPEC-EXP-002](./SPEC.md#spec-exp-002---req-exp-002)
- **Test Type:** Unit Test (*Implemented: `tests::test_csv_export_scopes_and_formatting`*)
- **Objective:** Validate CSV escaping of commas/quotes, BOM prefixing, and clear-text resolution of parent names.
- **Preconditions:** Individuals with commas/titles in names (`"Weber, Dr. Heinrich"`) and parent links.
- **Test Steps:**
  1. Run `generate_csv(&conn, &GedcomExportScope::All, ';', true)`.
- **Expected Result:**
  * First character is the UTF-8 Byte Order Mark `\u{FEFF}`.
  * Semicolon acts as delimiter; fields with special characters are properly quoted in `""`.
  * Parent name columns contain full names instead of raw IDs.

#### TC-EXP-003: Self-Contained Single-File HTML Chronicle *(Retired / Removed)*
- **Traceability:** [REQ-EXP-003](./REQ.md#req-exp-003-self-contained-interactive-html-chronicle) -> [SPEC-EXP-003](./SPEC.md#spec-exp-003---req-exp-003)
- **Status:** Retired in WP 0 together with the legacy interactive HTML export (`HtmlExportPane.vue`, `htmlExport.ts`, `d3.v7.min.ts`). Shared tree-builder logic (`src/utils/exportTreeBuilder.ts`) is covered via `TC-EXP-006`.

#### TC-EXP-004: High-Resolution Image & Vector Export (SVG / PNG)
- **Traceability:** [REQ-EXP-004](./REQ.md#req-exp-004-high-resolution-image--vector-tree-export) -> [SPEC-EXP-004](./SPEC.md#spec-exp-004---req-exp-004)
- **Test Type:** Component / Export Test (`src/utils/designSceneExport.ts`)
- **Objective:** Validate export of a crisp, unclipped vector SVG and high-DPI raster PNG of the Design Studio scene.
- **Preconditions:** Fully laid-out Design Studio tree on the canvas.
- **Test Steps:**
  1. Trigger SVG export.
  2. Trigger PNG export at 2.0x scale factor.
- **Expected Result:**
  * SVG is well-formed XML with an accurate `viewBox` enclosing full scene width/height.
  * PNG exhibits 2x pixel density with sharp text and lines.

#### TC-EXP-005: 2+1 LaTeX Family Book, AST Masks & Protected Book-Directory Sync
- **Traceability:** [REQ-EXP-005](./REQ.md#req-exp-005-21-latex-family-book-ast-masks--protected-book-directory-sync) -> [SPEC-EXP-005](./SPEC.md#spec-exp-005---req-exp-005)
- **Test Type:** Unit & Integration Test (*Implemented: `tests::test_validate_latex_relative_subpath`, `tests::test_latex_book_sync_prune_starter_and_intro`, `tests::test_latex_master_detection_and_custom_starter_filename`, `tests::test_latex_book_config_sqlite_roundtrip`, `tests::test_latex_book_config_migration_adds_template_config_json`*, Frontend `nameNormalization.ts`, `latexAst.ts` & `latexExport.ts`, real `pdflatex` / `lualatex` compilation)
- **Objective:** Verify the 2+1 book directory structure (`export/lineagegraph-format.tex`, `export/stammfolge.tex`, `export/stammbaum/stamm_*.tex`), renamed master `.tex` file detection and custom starter filename validation, genealogical name normalization (`nameNormalization.ts`), AST mask evaluation (`{eltern_hinweis}`, `{stamm_kuerzel}`, `{stamm_name}`, `{trennung}`, `{trennungsdatum}`, `@if`, `parentHintMode`, `showAlternateNames`, `explicitNameMode`, `showSeparationDetails`, `useDivorceLeadingSymbol`), `% lg-anchor:` intro recognition across `texte/intros/intro_*.tex`, path-traversal protection, `latex_book_configs` persistence, and error-free compilation under `pdflatex` and `lualatex`.
- **Preconditions:** Person dataset with hierarchical named branches, `short_code`, ancestors block, and target book folder containing existing `main.tex` plus `texte/intros/intro_<branch-name>.tex` (with `% lg-anchor:`).
- **Test Steps:**
  1. Run `cargo test --manifest-path src-tauri/Cargo.toml` (`test_validate_latex_relative_subpath`, `test_latex_book_sync_prune_starter_and_intro`, `test_latex_book_config_sqlite_roundtrip`, `test_latex_book_config_migration_adds_template_config_json`).
  2. Test `compileStandardOptionsToMasks` and `generateLatexExport` with `showParentHint: true`, `showBranchShortCode: true`, `introBreakStyle: 'page_break'`, `{eltern_hinweis}`, `{stamm_kuerzel}`, and `resolveIntroPathForPerson` after renaming a branch.
  3. Generate `generateStarterMainTex` for both `pdflatex` and `lualatex` and compile with `pdflatex` (2 passes) and `lualatex` (`-interaction=nonstopmode -halt-on-error`).
- **Expected Result:**
  * Path traversal (`..`) and writes outside `export/` or `texte/intros/` are strictly rejected; `sync_latex_export_directory` leaves `main.tex` and `texte/intros/*.tex` untouched and optionally prunes orphaned `stamm_*.tex`.
  * Existing intro files remain auto-included via `% lg-anchor:` even after branch renaming.
  * Both `pdflatex` (2 passes) and `lualatex` compile the generated book project with exit code 0 and zero LaTeX errors (`^!`).

#### TC-EXP-006: Cross-Platform Zero-Knowledge PWA Sharing (.lgview, Web ZIP, Privacy Filter, Relationship Finder & QR Scanner)
- **Traceability:** [REQ-EXP-006](./REQ.md#req-exp-006-cross-platform-zero-knowledge-pwa-sharing-lgview--static-web-package) -> [SPEC-EXP-006](./SPEC.md#spec-exp-006---req-exp-006)
- **Test Type:** Unit, Build & Cross-Platform Integration Test (`src/viewer/shared/*.ts`, `src/viewer/qrScanner.ts`, `MobileShareExportPane.vue`, `export_web_viewer_zip`)
- **Objective:** Verify AES-256-GCM + Gzip `.lgview` round-trip encryption, all 3 privacy filter levels, relationship path calculation, deterministic QR parsing, standalone PWA build (`npm run build:viewer`), and Rust ZIP packaging (`export_web_viewer_zip`).
- **Preconditions:** Multi-generation family dataset containing living and deceased individuals, spouses, and colored central branches.
- **Test Steps:**
  1. Run `applyPrivacyFilter` with `living_minimal`, `living_redacted`, and `full` and verify filtered living count and stripped fields.
  2. Run `encryptLgviewPayload` -> `serializeLgviewEnvelope` -> `parseLgviewEnvelope` -> `decryptLgviewEnvelope` with valid password (expect full round-trip) and wrong password (expect `WRONG_PASSWORD`).
  3. Run `findRelationship` across direct ancestors, siblings, aunts/uncles, and 1st/2nd cousins in `de`/`en`/`fr`/`pt`.
  4. Verify `buildQrTargetUrl` and `parseQrHenryCode` for `<Base-URL>#rel=1.2.1`, `?rel=1.2.1`, `LG:1.2.1`, and bare Henry codes.
  5. Run `npm run build:viewer` and `cargo check`, verifying `dist-viewer/` + `public/viewer-bundle/bundle-manifest.json` and path-traversal guards in `export_web_viewer_zip`.
  6. Run `node scripts/test-lgview-event-mode.mjs` to validate `normalizeCachePolicy`, `isLgviewExpired`, `resolveEffectiveCachePolicy` / `resolveEffectiveExpiresAt` tamper-resistance (modified unencrypted envelope cannot downgrade encrypted `ram_only` or extend encrypted `expiresAtIso`), and WebCrypto round-trips for `until_expiry`, `ram_only`, and `persistent`.
  7. Run `node scripts/test-qr-workflow.mjs` to validate `buildQrTargetUrl` / `parseQrHenryCode` round-trips (including partner codes) and `evaluateQrScanOutcome` across Stage 1 (`prompt_my_start`), `self_scan`, Stage 2 (`kinship_card` for descendant↔descendant across `de`/`en`/`fr`/`pt`, descendant↔partner, and partner↔partner), and `unknown`.
  8. Run `node scripts/test-viewer-statistics.mjs` to validate `computeViewerStatistics` counts, branch sizes, records, timeline peak, strict GDPR isolation under `living_minimal`/`living_redacted`, and encrypted `payload.statistics` round-trip.

#### TC-EXP-007: Event & Printables Export Module (QR Badges, Table Tents, Correction Cards, Gap Poster)
- **Traceability:** [REQ-EXP-007](./REQ.md#req-exp-007-event--printables-export-module-qr-name-badges-table-tents-correction-cards--gap-poster) -> [SPEC-EXP-007](./SPEC.md#spec-exp-007---req-exp-007)
- **Test Type:** Unit & QR Round-Trip Test (`scripts/test-event-print.mjs`)
- **Objective:** Verify offline SVG QR generation (decoded cleanly by `jsQR`), descendant/partner extraction with branch colors and implex deduplication, registration CSV matching, UTF-8-BOM CSV export, and XSS-safe print HTML generation across all 4 printable document types.
- **Test Steps:**
  1. Run `node scripts/test-event-print.mjs`.
- **Expected Result:**
  * Generated QR matrix decodes via `jsQR` to the exact `#rel=` target URL.
  * Registration CSV matcher handles BOM, `;`/`,` delimiters, umlauts, Henry codes, ambiguous rows, and unmatched rows.
  * All 4 print HTML generators escape hostile HTML/script payloads and format A4/A3 sheets cleanly.

#### TC-EXP-008: Offline Browser-Kiosk, 5-Type `.lgpatch` Update Tickets & Staging Batch Importer
- **Traceability:** [REQ-EXP-008](./REQ.md#req-exp-008-offline-browser-kiosk-5-type-update-tickets-lgpatch--staging-batch-importer) -> [SPEC-EXP-008](./SPEC.md#spec-exp-008---req-exp-008)
- **Test Type:** Unit & Integration Test (`scripts/test-patch-format.mjs`, `mcp_staging::tests::test_guest_patch_import_dedup_and_whatsapp_blocks`, `mcp_staging::tests::test_guest_ticket_accept_all_five_kinds_and_resn_locked`)
- **Objective:** Verify `LGPATCH1` block encoding/decoding across all 5 ticket types (including UTF-8 umlauts), SHA-256 Admin PIN hashing, deduplicated batch import from both `.lgpatch` bundles and pasted WhatsApp text, atomic apply for all 5 ticket kinds, and strict `RESN: LOCKED` protection.
- **Test Steps:**
  1. Run `node scripts/test-patch-format.mjs`.
  2. Run `cargo test --manifest-path src-tauri/Cargo.toml --lib mcp_staging`.
- **Expected Result:**
  * Multi-message `LGPATCH1` blocks and `.lgpatch` bundles parse cleanly and deduplicate by `ticketId`.
  * All 5 ticket kinds apply atomically to SQLite (`CHAN` updated); `RESN: LOCKED` targets are strictly rejected.
  6. Manually verify `.lgview` unlock, offline PWA caching (airplane mode), default 1-generation expand, branch colors, right-side link anchors, click-to-expand vs. dot-to-collapse, QR scan, and hybrid feedback on iOS Safari, Android Chrome, and Desktop.
- **Expected Result:**
  * All automated module assertions, `npm run build`, and `cargo check` exit with code 0.
  * `.lgview` and `.zip` exports open interactively and offline across iOS Safari, Android Chrome, and Desktop without leaking creator metadata or passwords in URLs.

---

### 2.8 Domain: Research Assistant & Genealogical Gap Finder (RES)

#### TC-RES-001: Rule-Based Gap Detection (Parents, Death, Places, Child Gap)
- **Traceability:** [REQ-RES-001](./REQ.md#req-res-001-rule-based-gap-detection--heuristics) -> [SPEC-RES-001](./SPEC.md#spec-res-001---req-res-001)
- **Test Type:** Unit Test (Rust `research::tests::test_analyze_gaps_in_memory`)
- **Objective:** Verify that all four genealogical gap rules execute deterministically under configurable thresholds.
- **Preconditions:** Test dataset: `I1` (no parents, b. 1820 without death), `I2` (child of `I1`, b. 1850 without birth place, d. 1920), `I3` (child of `I1`, b. 1856, spacing from `I2` = 6.5 years).
- **Test Steps:**
  1. Run `analyze_gaps` with `all` scope and thresholds (110 years, 3.5 years).
  2. Filter and inspect generated gap tasks by type.
- **Expected Result:**
  * `I1` produces `MISSING_PARENTS` and `MISSING_DEATH`.
  * `I2` produces `MISSING_PLACE` (missing birth place).
  * `I1`'s family produces `CHILD_GAP` between `I2` and `I3` with a 6.5-year gap.

#### TC-RES-002: Contextual Research Links & Parameter Encoding
- **Traceability:** [REQ-RES-002](./REQ.md#req-res-002-contextual-research-recommendations--archive-links) -> [SPEC-RES-002](./SPEC.md#spec-res-002---req-res-002)
- **Test Type:** Unit Test (Rust `research::tests::test_external_links_generation`)
- **Objective:** Verify standards-compliant URL generation for FamilySearch, Matricula, Archion, and Meyers Gazetteer including proper encoding of umlauts and special characters.
- **Preconditions:** Person attributes: `"Johann Müller"`, birth year `1850`, place `"Münster"`.
- **Test Steps:**
  1. Execute `generate_archive_links(Some("Johann"), Some("Müller"), Some(1850), Some("Münster"))`.
- **Expected Result:**
  * FamilySearch URL contains URL-encoded given name, surname, and date window (`1848` to `1852`).
  * Matricula, Archion, and Meyers URLs are properly formed with `"Münster"` location filter.

#### TC-RES-003: Priority Scoring, Status Persistence & Cascading
- **Traceability:** [REQ-RES-003](./REQ.md#req-res-003-priority-scoring--persistent-task-management) -> [SPEC-RES-003](./SPEC.md#spec-res-003---req-res-003)
- **Test Type:** Unit & Integration Test (Rust & SQLite)
- **Objective:** Validate priority scoring tiers (`urgent`, `high`, `medium`, `low`) and persistent task storage in SQLite `research_tasks`.
- **Preconditions:** SQLite database initialized with `research_tasks` schema.
- **Test Steps:**
  1. Call `calculate_priority_score` for a direct-line ancestor vs. a collateral relative.
  2. Insert task via `upsert_task_status` with status `in_progress` and notes.
  3. Update the same task to `completed` (`ON CONFLICT`).
  4. Delete the associated person and verify cascade deletion.
- **Expected Result:**
  * Direct-line ancestors receive higher scores (`urgent` / `high`) than collateral relatives.
  * Status and notes persist idempotently.
  * `ON DELETE CASCADE` removes tasks completely when the person is deleted.

#### TC-RES-004: Configurable Research Portals & Person-Centered Dossier
- **Traceability:** [REQ-RES-004](./REQ.md#req-res-004-configurable-research-portals--person-centered-research-dossier) -> [SPEC-RES-004](./SPEC.md#spec-res-004---req-res-004)
- **Test Type:** Frontend Component & Composable Test (TypeScript / Vue 3)
- **Objective:** Validate portal configuration (enable/disable, specialization and cost tags), dynamic URL construction, branch filter/dossier badges, and single-click dossier actions.
- **Preconditions:** Frontend initialized with `useResearchPortals` and `ResearchAssistantView.vue`.
- **Test Steps:**
  1. Open portal configuration in Settings; toggle a paid portal (e.g., Archion) and inspect free portal (e.g., FamilySearch).
  2. Select a person with multiple gaps in Research Assistant; confirm portals render once in the dossier header alongside any branch badge.
  3. Click an external portal link and verify properly encoded name/date/place query parameters.
  4. Toggle an individual gap status pill (`Open` -> `Completed`).
  5. Click `Complete all` batch button and verify all open gaps for that person switch to `completed`.
- **Expected Result:**
  * Dynamic portal toggles prevent duplicate links; streamlined 1-click status workflow works inside the compact dossier.

#### TC-RES-005: Isolated Branch Detection, Categorized Heuristics, State Persistence & Island Visualizations
- **Traceability:** [REQ-RES-005](./REQ.md#req-res-005-isolated-branch-detection--analysis-island-finder) -> [SPEC-RES-005](./SPEC.md#spec-res-005---req-res-005)
- **Test Type:** Unit Tests (Rust `research::tests::test_find_isolated_branches`, `test_married_in_spouses_and_true_roots`, `test_duplicate_vs_relationship_phonetic_and_island_to_island`, `test_configured_root_association_and_branch_state_persistence`, `test_scope_person_ancestors_and_descendants`) & Component Integration (Vue 3)
- **Objective:** Verify connected-component decomposition, true apex ancestor vs. married-in spouse separation, secondary configured root protection, categorized connection suggestions (`association` / `duplicate` / `relationship`, main-tree and island-to-island), SQLite branch state persistence, `person_ids` gap scope, and Master-Detail + D3 UI flows.
- **Preconditions:** In-memory SQLite database initialized via `db::init_in_memory_database()` with main tree, multi-generation isolated branch containing a married-in spouse, phonetic duplicate/relationship candidates, explicit `ASSO` record, and a secondary `root_ancestors` entry.
- **Test Steps:**
  1. Invoke `find_isolated_branches(&conn, &persons, Some("I1"))` and verify component metrics, `generation_depth`, `edges`, and true `root_ancestors` vs. `married_in_spouses`.
  2. Verify phonetic surname (`Meier`/`Meyer`/`Maier`) + given-name token + sex/year checks classify true duplicates as `duplicate` (`same_person`) and 18–45 yr gaps as `relationship` (`main_is_parent`/`isolated_is_parent`), plus island-to-island suggestions.
  3. Verify `ASSO` link generates an `association` suggestion, secondary `root_ancestors` component sets `is_configured_tree = true`, and `upsert_isolated_branch_state` persists `status` and `notes`.
  4. Verify `analyze_gaps` with `scope_type = "person_ids"` restricts gaps strictly to the supplied component IDs.
  5. UI verification: Open `Isolated Branches & Islands`, verify 5-column KPI header, collapsible Archipelago Map, layered Mini-Tree, Family-Context Quick-Inspector (Link vs. Merge), Table branch ID-set filter, and Singletons compact table.
- **Expected Result:**
  * All Rust unit tests pass; frontend builds cleanly with 100% locale parity and accurate cross-view filtering/linking.

---

### 2.9 Domain: Embedded MCP Server (MCP)

#### TC-MCP-001: Privacy-by-Design Scoped Data Facade, Security Guards, Staging Queue & Emergency Stop
- **Traceability:** [REQ-MCP-001](./REQ.md#req-mcp-001-privacy-by-design-scoped-data-facade-pstg--5--resn-gatekeeper--audit-log) -> [SPEC-MCP-001](./SPEC.md#spec-mcp-001---req-mcp-001)
- **Test Type:** Unit & HTTP Security Integration Tests (Rust `mcp_config`, `mcp_data_layer`, `mcp_server`, `mcp_analytics`, `mcp_staging`, `mcp_chronicle`)
- **Objective:** Verify default-off loopback-only binding (`127.0.0.1`), constant-time SHA-256 Bearer auth, `Host`/`Origin` CSRF/DNS-rebinding guards, 5-tier allowlist enforcement (`Tier 0`–`Tier 3`), PStG § 5 / `RESN` redaction, Zero-PII canary isolation, `ai_draft` staging queue with `RESN: LOCKED` protection, Tier 3 media hard block for `CloudSafe` profiles, audit logging, `.lgproj` sanitization, and Emergency Stop (*Not-Aus*).
- **Automated Test References:**
  * `mcp_config`: `test_default_config_is_disabled_and_loopback_port`, `test_profile_policy_and_token_auth`, `test_constant_time_eq_and_config_roundtrip`
  * `mcp_data_layer`: `test_zero_pii_and_tier_canary_assertions`, `test_pstg_boundary_and_date_expression_edge_cases`, `test_mcp_token_vault_stability_and_resolution`, `test_audit_log_roundtrip_and_exports`
  * `mcp_server`: `test_default_inactive_no_open_port_and_requires_active_profile`, `test_http_security_guards_auth_origin_tier_and_stop`, `test_stage3_tools_tier_enforcement_and_zero_pii`, `test_stage4_staging_capability_and_ai_draft_queueing`, `test_stage5_tier2b_vs_tier3_media_hard_block`
  * `mcp_analytics`: `test_stage3_zero_pii_canaries_across_all_tools`, `test_research_add_task_advice_appends_with_marker_and_preserves_existing`
  * `mcp_staging`: `test_staging_proposals_never_touch_core_and_enforce_resn_locked`
  * `mcp_chronicle`: `test_chronicle_dossier_tier2b_vs_tier3_and_duplicates`
- **Test Steps:**
  1. Verify default configuration disables the server (`auto_start_on_launch: false`), binds no TCP port, and refuses to start without an active profile.
  2. Test invalid/inactive Bearer tokens (`401 Unauthorized`), foreign `Host`/`Origin` headers (`403 Forbidden`), and constant-time hash comparisons.
  3. Run Zero-PII canary assertions across all Tier 0–2 tools and verify PStG § 5 / `RESN` redaction boundaries (`PRIVACY` / `CONFIDENTIAL` hidden; `Tier 2b` requires explicit opt-in; `media_*` hard-blocked with `403` for `CloudSafe`).
  4. Submit staging proposals (`ai_draft`) and confirm core tables (`individuals`, `families`, `events`, `parent_child`) are untouched until human acceptance; verify `RESN: LOCKED` blocks acceptance and normal acceptance updates `CHAN`.
  5. Verify `mcp_audit_log` roundtrip and JSON/CSV export, `.lgproj` table cleanup (`mcp_token_map`, `mcp_audit_log`, `ai_staging_proposals`), and **Emergency Stop (Not-Aus)** stopping the server and disabling `auto_start_on_launch`.
- **Expected Result:**
  * All 16 Rust MCP unit and HTTP security tests pass; no core mutation occurs without explicit human approval and Emergency Stop closes the port immediately while disabling auto-start.

#### TC-MCP-002: Zero-PII User Guide, Use-Case Playbooks, Troubleshooting & MCP Resources
- **Traceability:** [REQ-MCP-002](./REQ.md#req-mcp-002-zero-pii-documentation-use-case-playbooks--live-capabilities-via-mcp) -> [SPEC-MCP-002](./SPEC.md#spec-mcp-002---req-mcp-002)
- **Test Type:** Unit & HTTP Integration Tests (Rust `mcp_docs`, `mcp_server`)
- **Objective:** Verify `github_slug` parity with the in-app User Guide, integrity of all referenced slugs across `docs/ai-context/*.json` and `USER_GUIDE.{de,en}.md`, search ranking, 24 KiB section capping, `app_get_capabilities` Zero-PII behavior, `Tier 0` access for `CloudSafe` profiles, MCP Resources (`resources/list`, `resources/read`), and `mcp_audit_log` recording.
- **Automated Test References:**
  * `mcp_docs`: `test_github_slug_parity_and_duplicates`, `test_all_ai_context_json_parse_and_guide_slugs_exist`, `test_search_ranking_and_section_fetch`, `test_guidance_and_resources`
  * `mcp_server`: `test_docs_capabilities_and_resources_tier0`
- **Expected Result:**
  * All `mcp_docs` and `mcp_server` tests pass; every JSON playbook/troubleshooting/UI slug resolves cleanly in both `de` and `en`, and all new tools/resources are logged as `tier0_zero_pii`.

---

## Part 3: End-to-End Traceability Matrix (Requirement -> Specification -> Test)

| Domain | REQ-ID | SPEC-ID | TC-ID | Test Type | Coverage |
| :--- | :--- | :--- | :--- | :--- | :---: |
| **TRM** | [REQ-TRM-001](./REQ.md#req-trm-001-multi-tree-management--switching) | [SPEC-TRM-001](./SPEC.md#spec-trm-001---req-trm-001) | **TC-TRM-001** | Integration Test (IPC / State) | 100% |
| **TRM** | [REQ-TRM-002](./REQ.md#req-trm-002-two-step-safe-deletion-with-file-lock-protection) | [SPEC-TRM-002](./SPEC.md#spec-trm-002---req-trm-002) | **TC-TRM-002** | Unit & Integration Test (Rust) | 100% |
| **TRM** | [REQ-TRM-003](./REQ.md#req-trm-003-automatic-fallback--empty-state-handling) | [SPEC-TRM-003](./SPEC.md#spec-trm-003---req-trm-003) | **TC-TRM-003** | Integration Test (UI / State) | 100% |
| **TRM** | [REQ-TRM-004](./REQ.md#req-trm-004-application-updates-version-checks--multilingual-user-guide) | [SPEC-TRM-004](./SPEC.md#spec-trm-004---req-trm-004) | **TC-TRM-004** | Unit & Integration Test (Rust / UI / Guide) | 100% |
| **TRM** | [REQ-TRM-005](./REQ.md#req-trm-005-configurable-storage-location--peer-synchronization) | [SPEC-TRM-005](./SPEC.md#spec-trm-005---req-trm-005) | **TC-TRM-005** | Integration Test (IPC / Storage / Sync) | 100% |
| **TRM** | [REQ-TRM-006](./REQ.md#req-trm-006-local-tree-backups--full-database-archive) | [SPEC-TRM-006](./SPEC.md#spec-trm-006---req-trm-006) | **TC-TRM-006** | Integration Test (IPC / SQLite Backup) | 100% |
| **DAT** | [REQ-DAT-001](./REQ.md#req-dat-001-person-entry--incremental-xref-generation) | [SPEC-DAT-001](./SPEC.md#spec-dat-001---req-dat-001) | **TC-DAT-001** | Unit Test (Rust) | 100% |
| **DAT** | [REQ-DAT-002](./REQ.md#req-dat-002-tabular-batch-editing--validation-engine) | [SPEC-DAT-002](./SPEC.md#spec-dat-002---req-dat-002) | **TC-DAT-002** | Unit & Integration Test (Rust / UI) | 100% |
| **DAT** | [REQ-DAT-003](./REQ.md#req-dat-003-parent-child-linking-with-cycle--recursion-detection) | [SPEC-DAT-003](./SPEC.md#spec-dat-003---req-dat-003) | **TC-DAT-003** | Unit Test (Rust BFS) | 100% |
| **DAT** | [REQ-DAT-004](./REQ.md#req-dat-004-partnership--marriage-data-management) | [SPEC-DAT-004](./SPEC.md#spec-dat-004---req-dat-004) | **TC-DAT-004** | Unit Test (Rust) | 100% |
| **DAT** | [REQ-DAT-005](./REQ.md#req-dat-005-audit--revision-fields-gedcom-chan--uid) | [SPEC-DAT-005](./SPEC.md#spec-dat-005---req-dat-005) | **TC-DAT-005** | Unit Test (Rust) | 100% |
| **DAT** | [REQ-DAT-006](./REQ.md#req-dat-006-single--branch-deletion-with-automatic-backup) | [SPEC-DAT-006](./SPEC.md#spec-dat-006---req-dat-006) | **TC-DAT-006** | Unit & Integration Test (Rust / UI) | 100% |
| **DAT** | [REQ-DAT-007](./REQ.md#req-dat-007-selective-person-merge-with-conflict-resolution) | [SPEC-DAT-007](./SPEC.md#spec-dat-007---req-dat-007) | **TC-DAT-007** | Unit & Integration Test (Rust / UI) | 100% |
| **DAT** | [REQ-DAT-008](./REQ.md#req-dat-008-multilingual-date-normalization--configurable-formatting) | [SPEC-DAT-008](./SPEC.md#spec-dat-008---req-dat-008) | **TC-DAT-008** | Unit & Component Test (Rust / Vue) | 100% |
| **ALG** | [REQ-ALG-001](./REQ.md#req-alg-001-multi-proband-management-multi-root--central-branches) | [SPEC-ALG-001](./SPEC.md#spec-alg-001---req-alg-001) | **TC-ALG-001** | Integration & Unit Test (Backend / DB) | 100% |
| **ALG** | [REQ-ALG-002](./REQ.md#req-alg-002-chronological--patrilinearmatrilinear-henry-code-calculation) | [SPEC-ALG-002](./SPEC.md#spec-alg-002---req-alg-002) | **TC-ALG-002** | Unit Test (Rust Engine) | 100% |
| **ALG** | [REQ-ALG-003](./REQ.md#req-alg-003-shortest-relationship-path-a--bfs-graph-search) | [SPEC-ALG-003](./SPEC.md#spec-alg-003---req-alg-003) | **TC-ALG-003** | Unit & Integration Test (Petgraph & TS) | 100% |
| **UI** | [REQ-UI-001](./REQ.md#req-ui-001-interactive-data-table-with-sorting--multi-filters) | [SPEC-UI-001](./SPEC.md#spec-ui-001---req-ui-001) | **TC-UI-001** | Component Test (Vue TableView) | 100% |
| **UI** | [REQ-UI-002](./REQ.md#req-ui-002-infinite-canvas-family-tree-visualization) | [SPEC-UI-002](./SPEC.md#spec-ui-002---req-ui-002) | **TC-UI-002** | UI / Component Test (TreeCanvas) | 100% |
| **UI** | [REQ-UI-003](./REQ.md#req-ui-003-slide-over-detail-drawer--kinship-inspector) | [SPEC-UI-003](./SPEC.md#spec-ui-003---req-ui-003) | **TC-UI-003** | Component Test (DetailsDrawer) | 100% |
| **UI** | [REQ-UI-004](./REQ.md#req-ui-004-free-quick-query-modal) | [SPEC-UI-004](./SPEC.md#spec-ui-004---req-ui-004) | **TC-UI-004** | Component Test (FreeQueryModal) | 100% |
| **UI** | [REQ-UI-005](./REQ.md#req-ui-005-full-internationalization-de--en--fr--pt) | [SPEC-UI-005](./SPEC.md#spec-ui-005---req-ui-005) | **TC-UI-005** | Component & Build Test (Vue I18n / Guide) | 100% |
| **UI** | [REQ-UI-006](./REQ.md#req-ui-006-genealogical-statistics--analytics-view) | [SPEC-UI-006](./SPEC.md#spec-ui-006---req-ui-006) | **TC-UI-006** | Component & Unit Test (D3 / Vue) | 100% |
| **DSG** | [REQ-DSG-001](./REQ.md#req-dsg-001-automatic-hierarchical-pedigree-layout--growth-direction) | [SPEC-DSG-001](./SPEC.md#spec-dsg-001---req-dsg-001) | **TC-DSG-001** | Unit Test (Contour Layout Engine) | 100% |
| **DSG** | [REQ-DSG-002](./REQ.md#req-dsg-002-orthogonal--organic-edge-routing-track-assignment--line-bridges) | [SPEC-DSG-002](./SPEC.md#spec-dsg-002---req-dsg-002) | **TC-DSG-002** | Unit & Component Test (Edge Router & SVG) | 100% |
| **DSG** | [REQ-DSG-003](./REQ.md#req-dsg-003-fully-configurable-person-cards--density-profiles) | [SPEC-DSG-003](./SPEC.md#spec-dsg-003---req-dsg-003) | **TC-DSG-003** | Component Test (PersonCard) | 100% |
| **DSG** | [REQ-DSG-004](./REQ.md#req-dsg-004-background-styling--media-asset-persistence) | [SPEC-DSG-004](./SPEC.md#spec-dsg-004---req-dsg-004) | **TC-DSG-004** | Integration Test (Media Assets / IO) | 100% |
| **DSG** | [REQ-DSG-005](./REQ.md#req-dsg-005-document-persistence-v2-file-io--undoredo-history) | [SPEC-DSG-005](./SPEC.md#spec-dsg-005---req-dsg-005) | **TC-DSG-005** | Integration Test (History / DB) | 100% |
| **DSG** | [REQ-DSG-006](./REQ.md#req-dsg-006-hierarchical-master--subtree-layouts-subtree-composition) | [SPEC-DSG-006](./SPEC.md#spec-dsg-006---req-dsg-006) | **TC-DSG-006** | Unit & Integration Test (Rust / Vue) | 100% |
| **DSG** | [REQ-DSG-007](./REQ.md#req-dsg-007-encrypted-project-export--import-lgproj) | [SPEC-DSG-007](./SPEC.md#spec-dsg-007---req-dsg-007) | **TC-DSG-007** | Unit & Integration Test (Crypto / DB) | 100% |
| **DSG** | [REQ-DSG-008](./REQ.md#req-dsg-008-zero-pii-ai-layout-exchange--re-hydration-lgaijson) | [SPEC-DSG-008](./SPEC.md#spec-dsg-008---req-dsg-008) | **TC-DSG-008** | Unit & Integration Test (Zero-PII Bridge / DB) | 100% |
| **DSG** | [REQ-DSG-009](./REQ.md#req-dsg-009-strictly-local-direct-ai-layout-execution-hardware-advisor--1-click-setup-127001) | [SPEC-DSG-009](./SPEC.md#spec-dsg-009---req-dsg-009) | **TC-DSG-009** | Unit Test (Loopback Guard / Hardware / Optimizer) | 100% |
| **DSG** | [REQ-DSG-010](./REQ.md#req-dsg-010-poster-board-composer-tafel-composer--detached-stem-panels-master-overview-toggle--qr-anchors) | [SPEC-DSG-010](./SPEC.md#spec-dsg-010---req-dsg-010) | **TC-DSG-010** | Unit & Persistence Test (`design_repo` / `scripts/test-tafel-composer.mjs`) | 100% |
| **IMP** | [REQ-IMP-001](./REQ.md#req-imp-001-atomic-full-gedcom--gedzip-import-55--70x) | [SPEC-IMP-001](./SPEC.md#spec-imp-001---req-imp-001) | **TC-IMP-001** | Unit & Integration Test (Parser / GEDZIP) | 100% |
| **IMP** | [REQ-IMP-002](./REQ.md#req-imp-002-smart-gedcom-staging--matching) | [SPEC-IMP-002](./SPEC.md#spec-imp-002---req-imp-002) | **TC-IMP-002** | Unit Test (Staging Engine) | 100% |
| **IMP** | [REQ-IMP-003](./REQ.md#req-imp-003-differential-3-way-merge-with-conflict-resolution) | [SPEC-IMP-003](./SPEC.md#spec-imp-003---req-imp-003) | **TC-IMP-003** | Unit & Integration Test (Rust Merge / RESN Guard) | 100% |
| **EXP** | [REQ-EXP-001](./REQ.md#req-exp-001-scoped-gedcom-70--gedzip-export) | [SPEC-EXP-001](./SPEC.md#spec-exp-001---req-exp-001) | **TC-EXP-001** | Unit Test (Rust GEDCOM 7.0 / GEDZIP Exporter) | 100% |
| **EXP** | [REQ-EXP-002](./REQ.md#req-exp-002-structured-csv-export) | [SPEC-EXP-002](./SPEC.md#spec-exp-002---req-exp-002) | **TC-EXP-002** | Unit Test (Rust Exporter) | 100% |
| **EXP** | [REQ-EXP-003](./REQ.md#req-exp-003-self-contained-interactive-html-chronicle) | [SPEC-EXP-003](./SPEC.md#spec-exp-003---req-exp-003) | **TC-EXP-003** | Retired (superseded by `TC-EXP-006`) | N/A |
| **EXP** | [REQ-EXP-004](./REQ.md#req-exp-004-high-resolution-image--vector-tree-export) | [SPEC-EXP-004](./SPEC.md#spec-exp-004---req-exp-004) | **TC-EXP-004** | Component Test (Canvas Export) | 100% |
| **EXP** | [REQ-EXP-005](./REQ.md#req-exp-005-21-latex-family-book-ast-masks--protected-book-directory-sync) | [SPEC-EXP-005](./SPEC.md#spec-exp-005---req-exp-005) | **TC-EXP-005** | Unit & Integration Test (2+1 LaTeX / SQLite / `pdflatex` & `lualatex`) | 100% |
| **EXP** | [REQ-EXP-006](./REQ.md#req-exp-006-cross-platform-zero-knowledge-pwa-sharing-lgview--static-web-package) | [SPEC-EXP-006](./SPEC.md#spec-exp-006---req-exp-006) | **TC-EXP-006** | Unit, Build & Cross-Platform PWA Test (Crypto / Privacy / Finder / QR / Stats / Rust ZIP) | 100% |
| **EXP** | [REQ-EXP-007](./REQ.md#req-exp-007-event--printables-export-module-qr-name-badges-table-tents-correction-cards--gap-poster) | [SPEC-EXP-007](./SPEC.md#spec-exp-007---req-exp-007) | **TC-EXP-007** | Unit & QR Round-Trip Test (`scripts/test-event-print.mjs`, `qrcode` + `jsQR`) | 100% |
| **EXP** | [REQ-EXP-008](./REQ.md#req-exp-008-offline-browser-kiosk-5-type-update-tickets-lgpatch--staging-batch-importer) | [SPEC-EXP-008](./SPEC.md#spec-exp-008---req-exp-008) | **TC-EXP-008** | Unit & Integration Test (`LGPATCH1` Codec / Rust Staging Batch Importer / `RESN: LOCKED`) | 100% |
| **RES** | [REQ-RES-001](./REQ.md#req-res-001-rule-based-gap-detection--heuristics) | [SPEC-RES-001](./SPEC.md#spec-res-001---req-res-001) | **TC-RES-001** | Unit Test (Rust Research Engine) | 100% |
| **RES** | [REQ-RES-002](./REQ.md#req-res-002-contextual-research-recommendations--archive-links) | [SPEC-RES-002](./SPEC.md#spec-res-002---req-res-002) | **TC-RES-002** | Unit Test (Rust URL Encoding) | 100% |
| **RES** | [REQ-RES-003](./REQ.md#req-res-003-priority-scoring--persistent-task-management) | [SPEC-RES-003](./SPEC.md#spec-res-003---req-res-003) | **TC-RES-003** | Unit & Integration Test (Rust/SQLite) | 100% |
| **RES** | [REQ-RES-004](./REQ.md#req-res-004-configurable-research-portals--person-centered-research-dossier) | [SPEC-RES-004](./SPEC.md#spec-res-004---req-res-004) | **TC-RES-004** | Component & Composable Test (Vue/TS) | 100% |
| **RES** | [REQ-RES-005](./REQ.md#req-res-005-isolated-branch-detection--analysis-island-finder) | [SPEC-RES-005](./SPEC.md#spec-res-005---req-res-005) | **TC-RES-005** | Unit Test (Rust Graph CC/BFS) & Vue 3 | 100% |
| **MCP** | [REQ-MCP-001](./REQ.md#req-mcp-001-privacy-by-design-scoped-data-facade-pstg--5--resn-gatekeeper--audit-log) | [SPEC-MCP-001](./SPEC.md#spec-mcp-001---req-mcp-001) | **TC-MCP-001** | Unit, Canary, PStG, HTTP Security & `.lgproj` Export Tests (`mcp_*`) | 100% |
| **MCP** | [REQ-MCP-002](./REQ.md#req-mcp-002-zero-pii-documentation-use-case-playbooks--live-capabilities-via-mcp) | [SPEC-MCP-002](./SPEC.md#spec-mcp-002---req-mcp-002) | **TC-MCP-002** | Unit & HTTP Integration Tests (`mcp_docs`, `mcp_server`) | 100% |
