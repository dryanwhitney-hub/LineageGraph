# Technical Specification & Traceability (SPEC)

**System:** LineageGraph  
**Document Version:** 3.5.0  
**Status:** Released Current State  
**Date:** December 29, 2026  
**Referenced Documents:** [REQ.md](./REQ.md), [Architecture.md](./Architecture.md)

---

## 1. Introduction & Traceability

This document translates the functional requirements specified in [REQ.md](./REQ.md) into exact technical specifications. Each `SPEC-ID` maps directly to its corresponding `REQ-ID` and documents the architectural layer, affected source files, and concrete algorithmic and data-model implementation.

---

## 2. Technical Specifications

### 2.1 Domain: Family Tree & Workspace Management (TRM)

#### SPEC-TRM-001 -> REQ-TRM-001
- **Functional Requirement:** Multi-Tree Management & Switching ([REQ-TRM-001](./REQ.md#req-trm-001-multi-tree-management--switching))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`get_trees`, `get_active_tree`, `switch_tree`, `resolve_initial_tree_name`, `persist_last_active_tree`, `StorageConfigFile`)
  - Vue Composable: [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) (`handleTreeSwitch`, `initTrees`, `onImportModalCompleted`)
  - UI Component: [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue)
- **Technical Implementation:**
  `list_tree_names` scans the application data directory (`state.app_dir`), filters `.db` files, and returns a deduplicated, alphabetically sorted list of tree names. `StorageConfigFile` (`storage_config.json` in `default_app_dir`) stores `last_active_tree: Option<String>` alongside `custom_data_dir`. On startup (`run()`), `resolve_initial_tree_name` prefers `last_active_tree` if it exists in `existing_trees` and falls back to `existing_trees.first()`. `switch_tree`, `delete_tree`, `change_storage_directory_internal`, `create_tree_and_import`, `import_gedcom_file`, and `import_encrypted_project` update `last_active_tree` via `persist_last_active_tree` / `save_storage_config`. On the frontend, `initTrees()` queries `get_active_tree` whenever `activeTree` is unset or absent from `trees`, then calls `handleTreeSwitch()` to synchronize all persons, probands, and relations via `usePersons`.

#### SPEC-TRM-002 -> REQ-TRM-002
- **Functional Requirement:** Two-Step Safe Deletion with File-Lock Protection ([REQ-TRM-002](./REQ.md#req-trm-002-two-step-safe-deletion-with-file-lock-protection))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`delete_tree`, `delete_tree_internal`)
  - UI Component: [`src/components/modals/DeleteTreeModal.vue`](../src/components/modals/DeleteTreeModal.vue)
  - Vue Composable: [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) (`startDeleteTree`, `confirmDeleteTree`, `cancelDeleteTree`)
- **Technical Implementation:**
  `delete_tree_internal` flushes the SQLite connection with `PRAGMA wal_checkpoint(TRUNCATE);` and swaps the active database in the mutex to `init_in_memory_database()`, releasing all Windows OS file locks on the physical files. Afterward, `<tree>.db`, `<tree>.db-wal`, `<tree>.db-shm`, `<tree>.db-journal`, and `<tree>.sqlite*` are deleted iteratively using a 5-step retry loop with 100 ms backoff on lock errors. The frontend renders `DeleteTreeModal.vue` at `z-index: 1200` and sets DOM autofocus on the highlighted Cancel button.

#### SPEC-TRM-003 -> REQ-TRM-003
- **Functional Requirement:** Automatic Fallback & Empty State Handling ([REQ-TRM-003](./REQ.md#req-trm-003-automatic-fallback--empty-state-handling))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`create_tree_and_import`)
  - UI Orchestration: [`src/App.vue`](../src/App.vue)
  - UI Component: [`src/components/modals/GedcomImportModal.vue`](../src/components/modals/GedcomImportModal.vue)
- **Technical Implementation:**
  `delete_tree` returns the remaining tree names. If the list is empty, the frontend sets `activeTree = ''`, clears reactive refs (`persons.value = []`, `rootAncestors.value = []`, `selectedPerson.value = null`), and hides the delete button in Settings. Calling `create_tree_and_import` validates the requested tree name, initializes the `.db` file, and imports the GEDCOM stream.

#### SPEC-TRM-004 -> REQ-TRM-004
- **Functional Requirement:** Application Updates, Version Checks & Multilingual User Guide ([REQ-TRM-004](./REQ.md#req-trm-004-application-updates-version-checks--multilingual-user-guide))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`check_internet_connection`, `check_connectivity`, `open_user_guide`, `build_user_guide_url`)
  - Tauri Plugin & Capabilities: [`src-tauri/tauri.conf.json`](../src-tauri/tauri.conf.json), [`src-tauri/capabilities/default.json`](../src-tauri/capabilities/default.json) (`updater:default`, `opener:default`, `@tauri-apps/plugin-updater`, `@tauri-apps/plugin-opener`)
  - Frontend Composable & Utility: [`src/composables/useAppUpdater.ts`](../src/composables/useAppUpdater.ts), [`src/utils/releaseNotes.ts`](../src/utils/releaseNotes.ts) (`renderReleaseNotesHtml`, `formatReleaseDate`)
  - UI Components: [`src/components/modals/UpdateConfirmModal.vue`](../src/components/modals/UpdateConfirmModal.vue), [`src/components/modals/WhatsNewModal.vue`](../src/components/modals/WhatsNewModal.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue), [`src/components/UserGuideWindow.vue`](../src/components/UserGuideWindow.vue), [`src/App.vue`](../src/App.vue)
  - User Guide Build Plugin & Sources: [`scripts/vite-plugin-user-guide.ts`](../scripts/vite-plugin-user-guide.ts), [`docs/user-guide/USER_GUIDE.de.md`](./user-guide/USER_GUIDE.de.md), [`docs/user-guide/USER_GUIDE.en.md`](./user-guide/USER_GUIDE.en.md)
  - License Artifacts: [`license.txt`](../license.txt), [`THIRD_PARTY_LICENSES.txt`](../THIRD_PARTY_LICENSES.txt), [`scripts/generate-third-party-licenses.mjs`](../scripts/generate-third-party-licenses.mjs)
- **Technical Implementation:**
  `check_connectivity` executes non-blocking TCP connection probes via `std::net::TcpStream::connect_timeout` (1500 ms) against DNS/HTTPS endpoints (`1.1.1.1:53`, `8.8.8.8:53`, `github.com:443`) inside `tauri::async_runtime::spawn_blocking`. When online, `useAppUpdater.checkForUpdates` calls `check()` from `@tauri-apps/plugin-updater` to compare release metadata (`latest.json` on GitHub Releases). Startup checks (`onMounted` in `App.vue`) run silently; manual checks in `SettingsModal.vue` ("ℹ️ About LineageGraph") give immediate UI feedback. When an update is available, `UpdateConfirmModal.vue` presents version, release date, and changelog, downloading and running the Windows NSIS installer via `downloadAndInstall` only upon explicit confirmation. After a version upgrade, `WhatsNewModal.vue` displays release notes using `renderReleaseNotesHtml` (XSS-escaped Markdown).
  In "About LineageGraph", users can also inspect the proprietary license (`license.txt`) and third-party notices (`THIRD_PARTY_LICENSES.txt`, generated via `npm run licenses:generate`). For the User Guide, `open_user_guide` opens a standalone Tauri window (`index.html?view=user-guide`, `UserGuideWindow.vue`). `vite-plugin-user-guide.ts` compiles all files matching `docs/user-guide/USER_GUIDE.<locale>.md` into lazy per-locale chunks (`virtual:user-guide`). `UserGuideWindow.vue` opens in `currentAppLocale` with automatic English (`en`) fallback and provides an in-memory, non-persistent language switcher in its toolbar alongside the header `📖 User Guide` button.

#### SPEC-TRM-005 -> REQ-TRM-005
- **Functional Requirement:** Configurable Storage Location & Peer Synchronization ([REQ-TRM-005](./REQ.md#req-trm-005-configurable-storage-location--peer-synchronization))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`get_storage_info`, `inspect_storage_directory`, `change_storage_directory`, `poll_storage_sync_state`, `close_peer_session`, `open_storage_directory`, `StorageInfoDto`, `TargetDirInspectionDto`, `StorageSyncStateDto`), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`is_network_path`)
  - UI Components: [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue), [`src/App.vue`](../src/App.vue)
- **Technical Implementation:**
  `inspect_storage_directory` verifies path existence, write permissions, network-path heuristics (`is_network_path` for UNC paths and mapped drives), and existing `.db` files. `change_storage_directory` flushes the WAL, closes the SQLite connection, moves/copies/switches to the target directory, and persists the path configuration; if unreachable, fallback to `default_data_dir` activates (`is_fallback_active`, `storage_warning`). On network shares, `db.rs` switches SQLite to `PRAGMA journal_mode = DELETE`. At runtime, `App.vue` polls `poll_storage_sync_state`, detecting external edits via `genealogy_fingerprint` and `design_doc_timestamps` (triggering automatic reloads in `DesignTree.vue`), while exchanging active `PeerSessionDto` entries with configurable `peerDisplayName`. `close_peer_session` cleans up the session file on exit.

#### SPEC-TRM-006 -> REQ-TRM-006
- **Functional Requirement:** Local Tree Backups & Full Database Archive ([REQ-TRM-006](./REQ.md#req-trm-006-local-tree-backups--full-database-archive))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`list_tree_backups`, `create_tree_backup`, `restore_tree_backup`, `delete_tree_backup`, `backup_all_databases`, `TreeBackupInfoDto`)
  - UI Component: [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue)
- **Technical Implementation:**
  `create_tree_backup` runs `wal_checkpoint(TRUNCATE)` and saves a timestamped snapshot of the active `.db` file in the backup subfolder. `list_tree_backups` returns metadata (`TreeBackupInfoDto`), `delete_tree_backup` removes snapshots, and `restore_tree_backup` safely detaches the active connection, restores the backup file, and reloads the database. `backup_all_databases` copies all `.db` files in the current storage directory into a chosen target directory.

---

### 2.2 Domain: Person & Relationship Master Data (DAT)

#### SPEC-DAT-001 -> REQ-DAT-001
- **Functional Requirement:** Person Entry & Incremental XREF Generation ([REQ-DAT-001](./REQ.md#req-dat-001-person-entry--incremental-xref-generation))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`get_next_individual_id`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`add_person`, `get_next_person_id`)
  - UI Modal: [`src/components/modals/AddPersonModal.vue`](../src/components/modals/AddPersonModal.vue)
  - Vue Composable: [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) (`handleAddPerson`, `calculateNextIdFromPersons`)
- **Technical Implementation:**
  `get_next_individual_id` parses existing IDs from `individuals`, extracts prefixes and numeric suffixes (`@I12@` → `I`, `12`), and computes the maximum. On creation (`add_person`), the record is inserted into `individuals` (supporting sex `M`, `F`, `X`, `U`), and when a relation (`child`, `parent`, `spouse`, or `unmarried_partner`) is provided, corresponding rows in `families` (with `is_unmarried = 1` / GEDCOM 7.0 `1 NO MARR` for unmarried partners) and `parent_child` are created atomically.

#### SPEC-DAT-002 -> REQ-DAT-002
- **Functional Requirement:** Tabular Batch Editing & Validation Engine ([REQ-DAT-002](./REQ.md#req-dat-002-tabular-batch-editing--validation-engine))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`update_persons_batch`, `update_persons_batch_internal`, `is_valid_gedcom_xref`)
  - Vue Component: [`src/components/table/PersonTableView.vue`](../src/components/table/PersonTableView.vue)
  - Vue Composable: [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) (`saveChanges`, `editedPersons`)
- **Technical Implementation:**
  `PersonTableView` buffers edits in `editedPersons` (blocking inline edits on `RESN: LOCKED` rows unless unlocked in the details drawer) and provides an inline popover (`openAltNamePopover`) for adding/editing `person_names`. Clicking Save sends `updates: Vec<PersonUpdate>` via IPC to `update_persons_batch`. The backend validates target IDs via `is_valid_gedcom_xref`. When `original_id != person.id`, `rename_person_references` cascades the rename across `families` (`husband_id`, `wife_id`), `parent_child` (`child_id`), `events` (`owner_id`), `person_names`, `associations`, `external_ids`, `root_ancestors`, `lineage_branches`, and design tables inside a single transaction.

#### SPEC-DAT-003 -> REQ-DAT-003
- **Functional Requirement:** Parent-Child Linking with Cycle & Recursion Detection ([REQ-DAT-003](./REQ.md#req-dat-003-parent-child-linking-with-cycle--recursion-detection))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`check_parent_recursion`, `update_person_parents`)
  - UI Component: [`src/components/details/PersonDetailsDrawer.vue`](../src/components/details/PersonDetailsDrawer.vue)
  - Vue Composable: [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) (`savePersonParents`)
- **Technical Implementation:**
  `check_parent_recursion` runs an iterative BFS (`VecDeque`) over the proposed parent's ancestors. Reaching the child's ID fails the check (`Err("Recursion detected")`). On success, `update_person_parents` updates or creates the parent family in `parent_child` (preserving GEDCOM 7.0 `pedigree`, `pedigree_phrase`, and `status`) / `families` and triggers `calculate_henry_codes_internal`.

#### SPEC-DAT-004 -> REQ-DAT-004
- **Functional Requirement:** Partnership & Marriage Data Management ([REQ-DAT-004](./REQ.md#req-dat-004-partnership--marriage-data-management))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`update_family_marriage`, `update_family_marriage_internal`, `update_family_partnership_internal`, `link_spouses`, `link_spouses_internal`, `unlink_family`, `add_child_link`, `remove_child_link`)
  - UI Components: [`src/components/details/PersonDetailsDrawer.vue`](../src/components/details/PersonDetailsDrawer.vue), [`src/components/modals/AddPersonModal.vue`](../src/components/modals/AddPersonModal.vue)
- **Technical Implementation:**
  `update_family_partnership_internal` / `update_family_marriage` updates `marriage_date`, `marriage_place`, `marriage_type`, `divorce_date`, `is_divorced`, `is_unmarried` (GEDCOM 7.0 `1 NO MARR`), `is_separated`, `separation_date`, and `restriction` in `families`. Toggling between marriage and unmarried clears incompatible fields automatically while keeping all linked children intact. `link_spouses` allocates a new family ID (`F<Nr>`) linking both partners in either marriage or unmarried mode. `unlink_family` removes the family and its `parent_child` links. `add_child_link` performs cycle detection before inserting into `parent_child`.

#### SPEC-DAT-005 -> REQ-DAT-005
- **Functional Requirement:** Audit & Revision Fields (GEDCOM CHAN / UID) ([REQ-DAT-005](./REQ.md#req-dat-005-audit--revision-fields-gedcom-chan--uid))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`current_gedcom_chan`, `update_person_restriction`, `upsert_person_name`, `delete_person_name`, `upsert_person_event`, `delete_person_event`, `upsert_person_association`, `delete_person_association`, `upsert_person_external_id`, `delete_person_external_id`)
  - Schema Setup: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`ensure_gedcom7_schema`: `person_names`, `associations`, `external_ids`, extended `individuals`/`families`/`parent_child`/`events`)
- **Technical Implementation:**
  `current_gedcom_chan()` generates a standard-compliant JSON object with `DATE` (`DD MMM YYYY`) and `TIME` (`HH:MM:SS`) via `chrono::Local::now()`, stored under `CHAN` in `individuals.json_data`. Missing UIDs are populated using `uuid::Uuid::new_v4()` in `individuals.uid` and `_UID`. `ensure_gedcom7_schema` idempotently migrates the GEDCOM 7.0 tables (`person_names`, `associations`, `external_ids`) and extended columns (`individuals.restriction`, `individuals.uid`, `families.marriage_place`/`marriage_type`/`restriction`/`is_unmarried`/`is_separated`/`separation_date`, `parent_child.pedigree`/`pedigree_phrase`/`status`, and `events.event_kind`/`event_type`/`value_text`/`sort_date`/`date_time`/`place_lat`/`place_lng`/`cause`/`age`/`agency`/`restriction`/`is_primary`/`sort_order`). Dedicated IPC commands manage CRUD operations for privacy restrictions (`RESN`), alternate names, typed events/attributes/negative assertions (`NO`), associations (`ASSO`+`ROLE`), and external IDs (`EXID`/`REFN`).

#### SPEC-DAT-006 -> REQ-DAT-006
- **Functional Requirement:** Single & Branch Deletion with Automatic Backup ([REQ-DAT-006](./REQ.md#req-dat-006-single--branch-deletion-with-automatic-backup))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`backup_current_tree_db`, `delete_person`, `delete_persons_batch`, `delete_persons_batch_internal`)
  - UI Modal: [`src/components/modals/DeletePersonModal.vue`](../src/components/modals/DeletePersonModal.vue)
  - Vue Composable: [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) (`deletePerson`, `deletePersonsBatch`)
  - UI Triggers: [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue), [`src/components/details/PersonDetailsDrawer.vue`](../src/components/details/PersonDetailsDrawer.vue)
- **Technical Implementation:**
  1. `backup_current_tree_db` copies the active SQLite file to `<tree_name>_<action>_<timestamp>.db.bak` before deletion.
  2. `delete_persons_batch_internal` cascades deletes across `research_tasks`, `events`, `person_names`, `associations`, `external_ids`, `parent_child`, nulls/clears spouse refs in `families`, removes orphaned empty families, deletes from `root_ancestors`, `lineage_branches`, and `proband_henry_codes`, and deletes from `individuals`.
  3. Recalculates Henry codes via `calculate_henry_codes_internal`.
  4. `DeletePersonModal` enforces a 2-step confirmation with autofocus on Cancel.

#### SPEC-DAT-007 -> REQ-DAT-007
- **Functional Requirement:** Selective Person Merge with Conflict Resolution ([REQ-DAT-007](./REQ.md#req-dat-007-selective-person-merge-with-conflict-resolution))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`merge_persons`, `merge_persons_internal`, `get_person_events_internal`, `backup_current_tree_db`)
  - UI Modals: [`src/components/modals/PersonMergeModal.vue`](../src/components/modals/PersonMergeModal.vue), `merge-picker-modal` in [`src/App.vue`](../src/App.vue)
  - Vue Composable: [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) (`mergePersons`, `getPersonEvents`)
  - Quick Inspector: [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue)
- **Technical Implementation:**
  1. Automatic `.bak` snapshot via `backup_current_tree_db(..., "merge")`.
  2. `merge_persons_internal` copies selected attributes (`given_name`, `surname`, `sex`, `birth_date`, `birth_place`, `death_date`, `death_place`) to the target record.
  3. Re-points relationships: parent family (`parent_family_source`), children (`parent_child.child_id`), spouses (`families.husband_id`/`wife_id` with merge or separate option), `lineage_branches`/`root_ancestors`, and `research_tasks.person_id`.
  4. Events (`events`): selected source events are reassigned to `target_id`; unselected source events are deleted.
  5. Audit note (`audit_note`) is appended to `json_data.NOTE`; source person is deleted cleanly.
  6. Automatic Henry code recalculation across all probands.

#### SPEC-DAT-008 -> REQ-DAT-008
- **Functional Requirement:** Multilingual Date Normalization & Configurable Formatting ([REQ-DAT-008](./REQ.md#req-dat-008-multilingual-date-normalization--configurable-formatting))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/gedcom_date.rs`](../src-tauri/src/gedcom_date.rs) (`SimpleDate`, `GedcomDateExpr`, `parse_month_token`), [`src-tauri/src/parser.rs`](../src-tauri/src/parser.rs), [`src-tauri/src/gedcom_export.rs`](../src-tauri/src/gedcom_export.rs), [`src-tauri/src/gedcom_import_merge.rs`](../src-tauri/src/gedcom_import_merge.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs)
  - Frontend Composable & Component: [`src/composables/useDateFormat.ts`](../src/composables/useDateFormat.ts) (`useDateFormat`, `formatDisplayDate`, `normalizeDateInputToGedcom`, `resolveEffectiveFormat`), [`src/components/common/DateInput.vue`](../src/components/common/DateInput.vue)
  - UI Integration: [`src/components/modals/AddPersonModal.vue`](../src/components/modals/AddPersonModal.vue), [`src/components/details/PersonDetailsDrawer.vue`](../src/components/details/PersonDetailsDrawer.vue), [`src/components/table/PersonTableView.vue`](../src/components/table/PersonTableView.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue)
- **Technical Implementation:**
  `gedcom_date.rs` parses multilingual month names (DE/EN/FR/PT), numeric date formats, and GEDCOM expressions (`ABT`, `CAL`, `EST`, `BEF`, `AFT`, `BET ... AND ...`, `FROM ... TO ...`, `INT`, phrases) into a structured `GedcomDateExpr` and canonicalizes them via `to_gedcom()` into GEDCOM 5.5.1 / 7.0 (including `DATE` + `PHRASE` support). On the frontend, `DateInput.vue` normalizes user input via `normalizeDateInputToGedcom` and renders values via `formatDisplayDate` according to the `DateFormatOption` (`locale`, `dd.mm.yyyy`, `yyyy-mm-dd`, `dd/mm/yyyy`, `mm/dd/yyyy`, `dd_mmm_yyyy`, `gedcom`) persisted in `localStorage` (`lineagegraph_date_format`).

---

### 2.3 Domain: Genealogical Calculations & Algorithms (ALG)

#### SPEC-ALG-001 -> REQ-ALG-001
- **Functional Requirement:** Multi-Proband Management (Multi-Root) & Central Branches ([REQ-ALG-001](./REQ.md#req-alg-001-multi-proband-management-multi-root--central-branches))
- **Architectural Layer & Component Mapping:**
  - Rust Backend & DB: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`root_ancestors`, `lineage_branches`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`get_root_ancestors`, `add_root_ancestor`, `update_root_ancestor_metadata`, `remove_root_ancestor`, `get_lineage_branches`, `upsert_lineage_branch`, `delete_lineage_branch`, `bulk_create_lineage_branches`, `cleanup_orphaned_lineage_branches`)
  - Frontend Domain & Composable: [`src/domain/lineage/branchHierarchy.ts`](../src/domain/lineage/branchHierarchy.ts) (`resolveLineageBranchIndex`, `LINEAGE_BRANCH_COLOR_PALETTE`, `formatBranchRefLabel`, `formatBranchHeadingTitle`, `matchesLineageBranchFilter`, `formatBranchHierarchyTooltip`), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts) (`useLineageBranches`, `useResolvedBranchIndex`), [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) (`rootAncestors`, `activeProbandTab`)
  - UI Navigation & Settings: [`src/App.vue`](../src/App.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue)
- **Technical Implementation:**
  `root_ancestors` stores `person_id`, `starting_code`, and optional main-branch metadata (`name`, `short_code`, `color`, `notes`). `lineage_branches` manages named branches/sub-branches per (`root_person_id`, `anchor_person_id`) with `ON UPDATE CASCADE ON DELETE CASCADE` foreign keys referencing `individuals(id)`. During person merges (`merge_persons_internal`), `lineage_branches` and `root_ancestors` re-point to the target person. On the frontend, `resolveLineageBranchIndex` reactively computes the hierarchical branch structure (`parentBranchId`, `depth`), propagates branch membership through `personToBranchMap` along the selected `LineagePolicy`, and provides shared helpers for filters, badges, and tooltips across all views. `proband_henry_codes` continues to hold Henry codes and generation numbers per proband.

#### SPEC-ALG-002 -> REQ-ALG-002
- **Functional Requirement:** Chronological & Patrilinear/Matrilinear Henry Code Calculation ([REQ-ALG-002](./REQ.md#req-alg-002-chronological--patrilinearmatrilinear-henry-code-calculation))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`generate_next_henry_code`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`calculate_henry_codes_internal`, `parse_birth_sort_key`)
- **Technical Implementation:**
  `calculate_henry_codes_internal` clears `proband_henry_codes` and runs a BFS queue per configured proband. Children are collected primarily from families where the person is father (`husband_id`), falling back to mother (`wife_id`) when absent or female proband. Siblings are sorted chronologically using `parse_birth_sort_key` (year, month, day; undated individuals ordered by ID). `generate_next_henry_code` formats the hierarchical code without dot separators.

#### SPEC-ALG-003 -> REQ-ALG-003
- **Functional Requirement:** Shortest Relationship Path (A* & BFS Graph Search) ([REQ-ALG-003](./REQ.md#req-alg-003-shortest-relationship-path-a--bfs-graph-search))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`find_relationship_path`)
  - Frontend Composable: [`src/composables/useShortestPath.ts`](../src/composables/useShortestPath.ts) (`findShortestPathWithSpouses`, `buildAncestorPathsMap`)
  - UI Modal: [`src/components/modals/ShortestPathModal.vue`](../src/components/modals/ShortestPathModal.vue)
- **Technical Implementation:**
  The backend constructs a `petgraph::graph::DiGraph` of all persons and edges and computes the shortest path via `petgraph::algo::astar`. On the frontend, `useShortestPath.ts` performs client-side BFS (`findShortestPathWithSpouses`) including affinity links and highlights matching node IDs via `highlightedPathIds`.

---

### 2.4 Domain: User Interface & Views (UI)

#### SPEC-UI-001 -> REQ-UI-001
- **Functional Requirement:** Interactive Data Table with Sorting & Multi-Filters ([REQ-UI-001](./REQ.md#req-ui-001-interactive-data-table-with-sorting--multi-filters))
- **Architectural Layer & Component Mapping:**
  - Vue Components: [`src/components/table/PersonTableView.vue`](../src/components/table/PersonTableView.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue) (`Table View` attribute matrix with Pointer-Events Drag & Drop and `▲`/`▼` reordering), [`src/components/common/GlobalTooltip.vue`](../src/components/common/GlobalTooltip.vue)
  - Vue Composables & Domain: [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) (`filteredPersons`, `branchFilter`, `includeSubBranches`, `sortKey`, `sortAsc`, `columnFilters`, `moveColumn`, `reorderColumn`, `reorderColumnByKey`), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src/domain/lineage/branchHierarchy.ts`](../src/domain/lineage/branchHierarchy.ts) (`matchesLineageBranchFilter`, `BRANCH_FILTER_UNASSIGNED`)
- **Technical Implementation:**
  `PersonTableView` drives a reactive filter pipeline over `usePersons.ts`. Alongside per-column `columnFilters` (text, date popover, and multi-select `selectedValues` for `generation` with dynamic generation counts from the active proband pool), `filteredPersons` evaluates `branchFilter` and `includeSubBranches` via `matchesLineageBranchFilter` when a proband is active and exposes sortable columns for `branch` (color dot + label), `alt_names` (with inline popover editor via `upsert_person_name`), `restriction` (`RESN` badges), and `events_count`. Sorting handles numeric values (generation), dates, and locale-aware string comparisons (`localeCompare`). Column headers (`.th-header`) support Pointer-Events Drag & Drop (6 px movement threshold to preserve click-to-sort, floating ghost preview, left/right drop indicator, horizontal edge auto-scroll, and `Escape` cancellation), emitting `reorder-column` to `reorderColumnByKey` in `usePersons.ts` so hidden columns remain intact and the order stays synchronized with `SettingsModal.vue` and `localStorage` (`stammbaum_columns_config`). In `SettingsModal.vue` (`activeTab === 'table_view'`), attributes can likewise be reordered via Pointer-Events Drag & Drop (6-dot grip handle with floating ghost preview, top/bottom insertion indicator, edge auto-scroll, and `Escape` cancellation) or `▲`/`▼` buttons, invoking `reorderColumn` / `moveColumn`.

#### SPEC-UI-002 -> REQ-UI-002
- **Functional Requirement:** Infinite-Canvas Family Tree Visualization ([REQ-UI-002](./REQ.md#req-ui-002-infinite-canvas-family-tree-visualization))
- **Architectural Layer & Component Mapping:**
  - Vue Components: [`src/components/tree/TreeCanvasView.vue`](../src/components/tree/TreeCanvasView.vue), [`src/components/TreeNode.vue`](../src/components/TreeNode.vue)
  - Branch Index: [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src/domain/lineage/branchHierarchy.ts`](../src/domain/lineage/branchHierarchy.ts) (`formatBranchHierarchyTooltip`)
- **Technical Implementation:**
  `TreeCanvasView` wraps a pan/zoom viewport via CSS `transform: translate(x, y) scale(zoom)`, integrates `useResolvedBranchIndex` when `activeProbandTab` is set, and provides a hierarchical jump menu (`🌿 Jump to Branch…`) to focus `branch.anchor_person_id`. `TreeNode.vue` recursively renders descendants and side clusters, displaying a colored badge (`short_code || name` with hierarchy tooltip) on branch anchors, a left accent stripe (`border-left-color`) on descendants, GEDCOM 7.0 visual indicators (`sex-x-card` for Sex `X`, `pedi-non-birth-card` for non-birth pedigree, `tree-resn-dot` `🔐`/`🔒`, `alt_names_summary`), and distinct partner styling for unmarried/separated partnerships (`⚯`, dashed/dotted connectors) with `GlobalTooltip` tooltips.

#### SPEC-UI-003 -> REQ-UI-003
- **Functional Requirement:** Slide-Over Detail Drawer & Kinship Inspector ([REQ-UI-003](./REQ.md#req-ui-003-slide-over-detail-drawer--kinship-inspector))
- **Architectural Layer & Component Mapping:**
  - Vue Components & Utilities: [`src/components/details/PersonDetailsDrawer.vue`](../src/components/details/PersonDetailsDrawer.vue), [`src/components/details/PersonGedcom7Tabs.vue`](../src/components/details/PersonGedcom7Tabs.vue), [`src/utils/sanitizeGedcomHtml.ts`](../src/utils/sanitizeGedcomHtml.ts) (`sanitizeGedcomHtml`), [`src/components/common/GlobalTooltip.vue`](../src/components/common/GlobalTooltip.vue)
  - Branch Composable & Rust Backend: [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`get_person_details`, `update_person_restriction`, `upsert_person_name`, `delete_person_name`, `upsert_person_event`, `delete_person_event`, `upsert_person_association`, `delete_person_association`, `upsert_person_external_id`, `delete_person_external_id`, `upsert_lineage_branch`, `delete_lineage_branch`)
- **Technical Implementation:**
  `get_person_details` fetches parents (incl. `pedigree`/`status`), siblings, partners (marriages & unmarried partnerships with place/type/separation), children, alternate names (`person_names`), structured `events` (events, attributes, and `NO` negative assertions), `associations`, `external_ids`, notes, and `json_data`. The drawer mounts exclusively in `table` and `tree` views (`0px` when collapsed) across three tabs: **Overview** (`PersonDetailsDrawer.vue`: core vitals, Sex `X`, Other Names editor, `RESN` write-protection banner with temporary per-session unlock, Parents, Partnerships, Children, and Central Branch management), **Timeline** (`PersonGedcom7Tabs.vue` in `timeline` mode: chronological events, facts/attributes, and `NO` assertions), and **Assoc. & Notes** (`PersonGedcom7Tabs.vue` in `notes_asso` mode: `ASSO`+`ROLE` links, `EXID`/`REFN` external IDs, and allowlist-sanitized GEDCOM 7.0 `MIME text/html` notes via `sanitizeGedcomHtml` allowing only `<b>`, `<i>`, `<u>`, `<s>`, `<sup>`, `<sub>`, `<p>`, `<br>` without attributes or scripts). Relative and association cards emit `@jump-to`, and `saveChanges` atomically persists vital data, parents, and partnerships.

#### SPEC-UI-004 -> REQ-UI-004
- **Functional Requirement:** Free Quick Query Modal ([REQ-UI-004](./REQ.md#req-ui-004-free-quick-query-modal))
- **Architectural Layer & Component Mapping:**
  - UI Modal: [`src/components/modals/FreeQueryModal.vue`](../src/components/modals/FreeQueryModal.vue)
- **Technical Implementation:**
  Modal dialog with isolated event bubbling (`@mousedown.stop`, `@wheel.stop`). A combined filter predicate searches surname, given name, birth dates, and ID, returning up to 30 hits for direct selection.

#### SPEC-UI-005 -> REQ-UI-005
- **Functional Requirement:** Full Internationalization (DE / EN / FR / PT) ([REQ-UI-005](./REQ.md#req-ui-005-full-internationalization-de--en--fr--pt))
- **Architectural Layer & Component Mapping:**
  - Frontend Config & Registry: [`src/i18n.ts`](../src/i18n.ts) (`setAppLocale`, `tLocale`), [`src/locales/registry.ts`](../src/locales/registry.ts) (`SUPPORTED_LOCALES`, `resolveLocale`, `getLocaleDefinition`)
  - Locale Files: [`src/locales/de.json`](../src/locales/de.json), [`src/locales/en.json`](../src/locales/en.json), [`src/locales/fr.json`](../src/locales/fr.json), [`src/locales/pt.json`](../src/locales/pt.json)
  - UI Components & Build Checks: [`src/components/common/LanguageSelector.vue`](../src/components/common/LanguageSelector.vue), [`src/components/common/ExportLanguageSelect.vue`](../src/components/common/ExportLanguageSelect.vue), [`src/components/common/GlobalTooltip.vue`](../src/components/common/GlobalTooltip.vue), [`src/components/UserGuideWindow.vue`](../src/components/UserGuideWindow.vue), [`scripts/vite-plugin-user-guide.ts`](../scripts/vite-plugin-user-guide.ts), [`scripts/check-locales.mjs`](../scripts/check-locales.mjs), [`scripts/check-user-guide.mjs`](../scripts/check-user-guide.mjs)
- **Technical Implementation:**
  Uses `vue-i18n` v11 (`useI18n()`). `SUPPORTED_LOCALES` in `registry.ts` registers `de`, `en`, `fr`, and `pt` with endonym, BCP-47 tag, and `latexBabel` mapping. `setAppLocale` persists selection in `localStorage` (`lineagegraph.locale`) and updates `<html lang="...">`. `tLocale` translates export payloads into target languages without mutating global UI state. `GlobalTooltip.vue` (mounted once in `src/App.vue`) intercepts `data-tooltip` hover/focus targets across Table, Tree, Design Studio, Details Drawer, and D3 charts with a 380 ms delay, automatic viewport edge clamping (`8px` margin), and top/bottom/left/right flipping. `npm run check:locales` (`scripts/check-locales.mjs`) enforces 100% key parity before builds, and `npm run check:guide` (`scripts/check-user-guide.mjs`) validates section numbers, glossary anchors, and internal links in `docs/user-guide/USER_GUIDE.<locale>.md`. `UserGuideWindow.vue` opens in `currentAppLocale` (with English fallback) and offers a non-persistent language switcher in its toolbar.

#### SPEC-UI-006 -> REQ-UI-006
- **Functional Requirement:** Genealogical Statistics & Analytics View ([REQ-UI-006](./REQ.md#req-ui-006-genealogical-statistics--analytics-view))
- **Architectural Layer & Component Mapping:**
  - Composables & Date Parser: [`src/composables/useStatistics.ts`](../src/composables/useStatistics.ts), [`src/composables/useVisualStatistics.ts`](../src/composables/useVisualStatistics.ts), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src/domain/lineage/branchHierarchy.ts`](../src/domain/lineage/branchHierarchy.ts), [`src/utils/gedcomDate.ts`](../src/utils/gedcomDate.ts)
  - Main View & 5 Tabs: [`src/components/stats/StatisticsView.vue`](../src/components/stats/StatisticsView.vue), [`src/components/stats/tabs/DemographicsTab.vue`](../src/components/stats/tabs/DemographicsTab.vue), [`src/components/stats/tabs/FamiliesTab.vue`](../src/components/stats/tabs/FamiliesTab.vue), [`src/components/stats/tabs/NamesPlacesTab.vue`](../src/components/stats/tabs/NamesPlacesTab.vue), [`src/components/stats/tabs/QualityStructureTab.vue`](../src/components/stats/tabs/QualityStructureTab.vue), [`src/components/stats/tabs/VisualizationsTab.vue`](../src/components/stats/tabs/VisualizationsTab.vue)
  - D3 Charts: [`src/components/stats/charts/D3BarChart.vue`](../src/components/stats/charts/D3BarChart.vue), [`src/components/stats/charts/D3GroupedBarChart.vue`](../src/components/stats/charts/D3GroupedBarChart.vue), [`src/components/stats/charts/D3LineChart.vue`](../src/components/stats/charts/D3LineChart.vue), [`src/components/stats/charts/D3LivingTimelineChart.vue`](../src/components/stats/charts/D3LivingTimelineChart.vue), [`src/components/stats/charts/D3SunburstChart.vue`](../src/components/stats/charts/D3SunburstChart.vue), [`src/components/stats/charts/D3PolarRoseChart.vue`](../src/components/stats/charts/D3PolarRoseChart.vue), [`src/components/stats/charts/D3HeatmapChart.vue`](../src/components/stats/charts/D3HeatmapChart.vue), [`src/components/stats/charts/D3StreamgraphChart.vue`](../src/components/stats/charts/D3StreamgraphChart.vue), [`src/components/stats/charts/D3SankeyChart.vue`](../src/components/stats/charts/D3SankeyChart.vue), [`src/components/stats/charts/D3ChordChart.vue`](../src/components/stats/charts/D3ChordChart.vue), [`src/components/stats/charts/D3CirclePackChart.vue`](../src/components/stats/charts/D3CirclePackChart.vue), [`src/components/stats/charts/D3ForceNetworkChart.vue`](../src/components/stats/charts/D3ForceNetworkChart.vue)
- **Technical Implementation:**
  `useStatistics.ts` reactively computes metrics, buckets (`StatBucket`, `GroupedSeriesBucket`, `LineSeries`, `ImplexGenerationRow`), Sex `X` demographic shares (`DemographicsTab.vue`), and—when a proband is active—`branchComparison` (`BranchComparisonRow[]` with direct vs. total count, completeness, and average lifespan per branch) from `persons`, `rootAncestors`, and `resolvedBranchIndex` under `StatisticsFilterState` (`probandId`, `branchId`, `includeSubBranches`, `sex`, `yearFrom`, `yearTo`, `onlyExactDates`, `familyGrouping`). `gedcomDate.ts` extracts years, ages (`computeAgeYears`), intervals (`computeIntervalYears`), centuries (`getCentury`), and GEDCOM date bounds (`BEF`/`AFT`/`BET`). For **Living Relatives Over Time** (`D3LivingTimelineChart.vue` in `DemographicsTab.vue`), `useStatistics.ts` computes reference-year series (`LivingPoint[]`) across `1`/`5`/`10`-year steps in `strict` vs. `estimated` mode (supplementing missing dates via century adult lifespan averages, event brackets, GEDCOM bounds, and `< 100 yrs` assumed-alive), stacks by `total` (Verified vs. Estimated), `sex`, `age` (`<15`, `15–64`, `65+`), or `branch`, optionally scopes contemporaries around a selected focus person across BFS kinship degrees `1–5` (with `includeSpouses`), and supplies per-year/focus/excluded drilldown lists with age and estimation metadata. `useVisualStatistics.ts` powers the 5th **Visual Analytics** tab (`VisualizationsTab.vue`) with 8 interactive D3 charts (Sunburst, Polar Rose, Heatmap, Streamgraph, Sankey, Chord, Circle Packing, Force Network). D3 charts integrate `GlobalTooltip` for hover readouts; clicking any chart element, implex row, or branch comparison row opens the drilldown panel in `StatisticsView.vue` with jump actions (`select-person`, `open-in-table`).

---

### 2.5 Domain: Family Tree Design Studio (DSG)

#### SPEC-DSG-001 -> REQ-DSG-001
- **Functional Requirement:** Automatic Hierarchical Pedigree Layout & Growth Direction ([REQ-DSG-001](./REQ.md#req-dsg-001-automatic-hierarchical-pedigree-layout--growth-direction))
- **Architectural Layer & Component Mapping:**
  - Domain Layout Engine & Backend Solver: [`src/domain/design/contourLayoutEngine.ts`](../src/domain/design/contourLayoutEngine.ts), [`src/domain/design/lineageResolver.ts`](../src/domain/design/lineageResolver.ts) (`resolveGenealogyTree`), [`src/domain/design/sceneGraphBuilder.ts`](../src/domain/design/sceneGraphBuilder.ts) (`buildDesignSceneGraph`), [`src/domain/design/groupWrapper.ts`](../src/domain/design/groupWrapper.ts), [`src/domain/design/affineTransform.ts`](../src/domain/design/affineTransform.ts), [`src-tauri/src/design_solver.rs`](../src-tauri/src/design_solver.rs)
  - State Store & UI: [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/composables/useDesignNavigation.ts`](../src/composables/useDesignNavigation.ts), [`src/components/DesignTree.vue`](../src/components/DesignTree.vue), [`src/components/design/DesignCanvas.vue`](../src/components/design/DesignCanvas.vue)
- **Technical Implementation:**
  `lineageResolver.ts` resolves the genealogy tree from `rootPersonId` according to `LineagePolicy` (`patrilinear`, `matrilinear`, `oldest_branch`). `contourLayoutEngine.ts` computes collision-free horizontal coordinates for partner and sibling groups using contour placement (`BRANCH_GAP_X`, `DOCKED_GROUP_GAP_X`), arranges generations per `GrowthDirection` (`bottom_up` or `top_down`), and applies `GroupDesignRule` (`maxColumnsPerRow`, `relativeDeltaX`, `dockTargetGroupKey`, `levelOverride`). `sceneGraphBuilder.ts` outputs the complete `DesignSceneGraph`.

#### SPEC-DSG-002 -> REQ-DSG-002
- **Functional Requirement:** Orthogonal & Organic Edge Routing, Track Assignment & Line Bridges ([REQ-DSG-002](./REQ.md#req-dsg-002-orthogonal--organic-edge-routing-track-assignment--line-bridges))
- **Architectural Layer & Component Mapping:**
  - Domain & Backend Edge Router: [`src/domain/design/edgeRouter.ts`](../src/domain/design/edgeRouter.ts), [`src-tauri/src/design_router.rs`](../src-tauri/src/design_router.rs) (orthogonal A* corridor routing, OBB avoidance & generalized 2D line-bridge detection)
  - Export Utility: [`src/utils/designSceneExport.ts`](../src/utils/designSceneExport.ts)
  - Vue Component: [`src/components/design/DesignConnectorLayer.vue`](../src/components/design/DesignConnectorLayer.vue)
- **Technical Implementation:**
  1. **Parent Resolution & Child Groupings:** `lineageResolver.ts` and `edgeRouter.ts` determine the active parent link per visible card according to `lineagePolicy` or explicit `implexActiveParentId` (`PersonDesignRule`). Children of the same parent on a level merge into contiguous child groupings.
  2. **Routing Modes & Track Assignment (`edgeRouter.ts`):** Supports `orthogonal_bus` (greedy track assignment preventing horizontal interval overlaps and vertical drop crossings) and `organic_bezier` (curved Bezier paths). Manual adjustments apply via `EdgeWaypointRule` (`laneOffsetDelta`, `verticalChannelDeltaX`).
  3. **Line Bridges (`enableLineBridges`):** Remaining crossings between horizontal and vertical segments insert SVG semicircular arc commands (`A radius radius ...`).

#### SPEC-DSG-003 -> REQ-DSG-003
- **Functional Requirement:** Fully Configurable Person Cards & Density Profiles ([REQ-DSG-003](./REQ.md#req-dsg-003-fully-configurable-person-cards--density-profiles))
- **Architectural Layer & Component Mapping:**
  - Domain & Types: [`src/domain/design/cardMetrics.ts`](../src/domain/design/cardMetrics.ts), [`src/domain/design/sceneTypes.ts`](../src/domain/design/sceneTypes.ts) (`CardDensityProfile`), [`src/types/design.ts`](../src/types/design.ts)
  - Vue Components: [`src/components/design/DesignPersonCard.vue`](../src/components/design/DesignPersonCard.vue), [`src/components/design/DesignSidebar.vue`](../src/components/design/DesignSidebar.vue), [`src/components/design/DesignCanvas.vue`](../src/components/design/DesignCanvas.vue)
- **Technical Implementation:**
  `cardMetrics.ts` calculates dynamic card dimensions and row contents from `CardDensityProfile` (`detail`, `standard`, `compact_years`, `narrow`) and `DesignCardConfig`. `DesignPersonCard.vue` renders cards cleanly including `sex-x` styling for `X` and distinct partner symbols (`⚯` for unmarried partnerships vs. `⚭`/`⚮` for marriages/divorces). `DesignSidebar.vue` configures rows, colors, density profiles, and routing/bridge options with live canvas preview, while contextual card/group actions live in the floating HUD inside `DesignCanvas.vue` with `GlobalTooltip` hints.

#### SPEC-DSG-004 -> REQ-DSG-004
- **Functional Requirement:** Background Styling & Media Asset Persistence ([REQ-DSG-004](./REQ.md#req-dsg-004-background-styling--media-asset-persistence))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`upload_design_media_asset`, `get_design_media_asset`)
  - SQLite Schema: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`media_assets`)
  - Frontend Store & UI: [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/components/design/DesignSidebar.vue`](../src/components/design/DesignSidebar.vue)
- **Technical Implementation:**
  Background images (PNG, JPG, SVG) are stored via `upload_design_media_asset` in `media_assets` (with `sha256` deduplication, MIME type, dimensions, and binary payload) and referenced via `bg_asset_id` on `DesignDocumentModel`. `get_design_media_asset` serves data URLs to the frontend. Opacity (0–100%), positioning, and scale are configured via `DesignBackgroundConfig`.

#### SPEC-DSG-005 -> REQ-DSG-005
- **Functional Requirement:** Document Persistence (v2), File I/O & Undo/Redo History ([REQ-DSG-005](./REQ.md#req-dsg-005-document-persistence-v2-file-io--undoredo-history))
- **Architectural Layer & Component Mapping:**
  - Frontend Store & Views: [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/components/design/DesignSidebar.vue`](../src/components/design/DesignSidebar.vue), [`src/components/design/DesignCanvas.vue`](../src/components/design/DesignCanvas.vue)
  - Rust Backend: [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`list_design_documents`, `load_design_tree_bundle`, `save_design_document_v2`, `delete_design_document_v2`, `read_design_file`, `save_design_file`, and legacy `save_design_layout`, `get_design_layouts`, `delete_design_layout`)
  - SQLite Schema: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`design_documents`, `design_person_rules`, `design_group_rules`, `design_subtree_mounts`, `design_edge_waypoints`, `design_layouts`)
- **Technical Implementation:**
  `useDesignStudioStore.ts` manages the active `DesignDocumentModel`, Undo/Redo stacks, and backend persistence via `design_repo.rs`. Documents persist relationally across `design_documents` and rule tables (`design_person_rules`, `design_group_rules`, `design_subtree_mounts`, `design_edge_waypoints`). `list_design_documents` filters strictly by `root_person_id`, while `read_design_file` and `save_design_file` handle JSON file import/export via native dialogs.

#### SPEC-DSG-006 -> REQ-DSG-006
- **Functional Requirement:** Hierarchical Master & Subtree Layouts (Subtree Composition) ([REQ-DSG-006](./REQ.md#req-dsg-006-hierarchical-master--subtree-layouts-subtree-composition))
- **Architectural Layer & Component Mapping:**
  - Domain & Types: [`src/domain/design/sceneTypes.ts`](../src/domain/design/sceneTypes.ts) (`SubtreeMountRule`, `SubtreeDisplayMode`, `DesignTreeBundle`), [`src/domain/design/sceneGraphBuilder.ts`](../src/domain/design/sceneGraphBuilder.ts), [`src/domain/design/contourLayoutEngine.ts`](../src/domain/design/contourLayoutEngine.ts)
  - Frontend Store & UI: [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts), [`src/components/DesignTree.vue`](../src/components/DesignTree.vue), [`src/components/design/DesignSidebar.vue`](../src/components/design/DesignSidebar.vue), [`src/components/design/DesignCanvas.vue`](../src/components/design/DesignCanvas.vue), [`src/components/design/DesignSubtreeLayer.vue`](../src/components/design/DesignSubtreeLayer.vue), [`src/components/design/DesignInspectorDock.vue`](../src/components/design/DesignInspectorDock.vue), [`src/components/design/DesignPersonCard.vue`](../src/components/design/DesignPersonCard.vue)
  - Rust Backend: [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`design_documents`, `design_subtree_mounts`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`load_design_tree_bundle`, `save_design_document_v2`)
- **Technical Implementation:**
  1. **Backend & Persistence:** Subtree documents (`document_kind = 'subtree'`) bind to a master document via `design_subtree_mounts` (`anchor_person_id`, `sub_document_id`, `display_mode`: `'inline' | 'capsule'`, `relative_delta_x`). `load_design_tree_bundle` loads the master document plus all recursively mounted `subDocuments`, `mediaAssets`, and `mediaMetas` in a single call.
  2. **Scene Composition & Outward Push:** `sceneGraphBuilder.ts` and `contourLayoutEngine.ts` isolate anchor nodes, embed the subtree relative to its anchor (`inline` full or `capsule` summary), and push neighboring master groups outward without collisions.
  3. **Local Backgrounds & Read-Only Isolation:** Subtree `bg_asset_id` assets render anchored to the subtree region. Embedded subtree cards are read-only in the master view; "Edit Branch" switches cleanly to the subtree document and back.
  4. **Bidirectional Branch Sync (`useLineageBranches`):** `useDesignStudioStore.ts` resolves `resolvedBranchIndex` for `activeDocument.rootPersonId`. In `DesignSidebar.vue`, central branches can be exported individually or in bulk (`createAndMountSubtree(anchorPersonId, branch.name)`), and `saveSubtreeAnchorAsCentralBranch` promotes unregistered subtree anchors into `lineage_branches`. `unmountSubtree` removes only the `subtreeMount`, preserving central branch definitions. `DesignPersonCard.vue` optionally displays anchor badges and left accent stripes.

#### SPEC-DSG-007 -> REQ-DSG-007
- **Functional Requirement:** Encrypted Project Export & Import (.lgproj) ([REQ-DSG-007](./REQ.md#req-dsg-007-encrypted-project-export--import-lgproj))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs) (`LGPROJ_MAGIC`, `PBKDF2_ITERS`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`export_encrypted_project`, `import_encrypted_project`)
  - Cryptography Crates: `aes-gcm`, `pbkdf2`, `hmac`, `sha2`, `rand`, `base64` ([`src-tauri/Cargo.toml`](../src-tauri/Cargo.toml))
  - Frontend Store: [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts)
- **Technical Implementation:**
  `export_encrypted_project` serializes the full design bundle (documents, rules, subtree mounts, media assets) to JSON, derives a 256-bit key from the user password and random salt via `PBKDF2-HMAC-SHA256` (`100_000` iterations), and encrypts payloads with `Aes256Gcm` prefixed by the 8-byte header `LGPROJ01`. Local `design_ai_token_map` rows are deleted and vacuumed from the temporary snapshot before encryption so pseudonym tables never leave the local machine. `import_encrypted_project` verifies the header, authenticates decryption, and imports documents and media assets transactionally into the active SQLite database.

#### SPEC-DSG-008 -> REQ-DSG-008
- **Functional Requirement:** Zero-PII AI Layout Exchange & Re-Hydration (`.lgai.json`) ([REQ-DSG-008](./REQ.md#req-dsg-008-zero-pii-ai-layout-exchange--re-hydration-lgaijson))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/design_ai_bridge.rs`](../src-tauri/src/design_ai_bridge.rs), [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`design_ai_token_map`), [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs) (`.lgproj` stripping & XREF/merge sync), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`build_design_ai_envelope`, `preview_design_ai_import`, `apply_design_ai_import`, `reset_design_ai_tokens`)
  - Frontend Domain & Store: [`src/domain/design/aiLayoutContract.ts`](../src/domain/design/aiLayoutContract.ts) (`LgAiEnvelopeV1`, `generateAnonymizedWireframeSvg`, `renderAnonymizedWireframePng`, `generateCompanionAiPrompt`), [`src/domain/design/pngMaskToPolygon.ts`](../src/domain/design/pngMaskToPolygon.ts) (`binarizeRgbaToMask`, `extractNormalizedPolygonFromMask`, `extractPolygonFromPngFile`), [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts)
  - Frontend UI & Locales: [`src/components/modals/AiLayoutExchangeModal.vue`](../src/components/modals/AiLayoutExchangeModal.vue), [`src/components/design/DesignInspectorDock.vue`](../src/components/design/DesignInspectorDock.vue), [`src/components/DesignTree.vue`](../src/components/DesignTree.vue), `src/locales/{de,en,fr,pt}.json`
  - Reference Optimizer: [`scripts/ai-layout-optimizer/optimize_lgai.py`](../scripts/ai-layout-optimizer/optimize_lgai.py)
- **Technical Implementation:**
  1. **Allowlist Envelope Export (`build_design_ai_envelope`):** `useDesignStudioStore.ts` collects locally measured card and group bounding boxes from `sceneGraph` (`cardMetrics.ts`) and submits them to Rust. `design_ai_bridge.rs` assigns persistent document-scoped tokens (`doc_*`, `n1..nN`, `g1..gM`, `st1..stK`, `z1..zZ`, `e1..eE`) stored in `design_ai_token_map`, optionally rounds dimensions to a 4/8 px grid, and strips all text labels in `zero_pii` mode. Companion `.lgai.wireframe.png` (client-rasterized via `renderSceneSvgToRaster` with longest edge capped at `1400 px`, white background, persisted via `save_binary_file`), `.lgai.wireframe.svg`, and `.lgai.prompt.md` files are generated strictly from the sanitized envelope.
  2. **Validation & Re-Hydration (`preview_design_ai_import` / `apply_design_ai_import`):** Parses `.lgai.json`, verifies `format` and `documentToken`, enforces `is_pinned` protection and upright `0°` rules, computes pairwise AABB overlaps, point-in-polygon outer-shape containment (supporting `polygon`, `circle_sector`, and sampled `svg_path`), and segment-intersection crossing estimates. On apply, writes re-hydrated zones, detached group transforms, relative person slot offsets, edge waypoints, and validated PNG image `dataUrl` backgrounds into `media_assets` atomically, marks newly added unplaced persons with `needs_review = true`, and triggers `runGlobalRoutingNow()` as a live fallback.
  3. **Modular Subtree Building-Block Support:** `contourLayoutEngine.ts` exposes `embeddedContourShiftByDocId` on `ContourLayoutOutput`, and `edgeRouter.ts` shifts subtree-owned `customWaypoints` by `(dx, dy)` in both global and local routing paths so individually optimized subtree lines stay aligned when embedded into a master chart. `LgAiEnvelopeV1` carries `rules.treatSubtreesAsRigidBlocks` and per-subtree `localBox`/`pivot`; when enabled, `design_ai_bridge.rs` skips any internal subtree mutations (`skippedRigidSubtreeItems`) and applies only `solution.subtreePlacements` to `design_subtree_mounts`, while both `design_ai_local.rs` and `scripts/ai-layout-optimizer/optimize_lgai.py` place rigid subtrees as intact blocks via `subtreePlacements`.
  4. **Local PNG Contour Mask Vectorization & Lossless Print Separation:** `pngMaskToPolygon.ts` analyzes imported PNG silhouettes locally on an HTML5 `<canvas>` (auto-detecting alpha transparency or light/dark border contrast), isolates the largest connected foreground component, traces the outer boundary with Moore-Neighbor tracing, simplifies via closed-loop Douglas-Peucker (targeting 24–120 vertices for curves, exact vertices for polygons), and creates a normalized `[u, v]` `DesignTargetZone` (`shape.kind === 'polygon'`). **Strict format separation:** Raster PNG is used exclusively for Ollama Vision / external AI exchange and optional backgrounds, whereas the Design Studio print/graphic exporter (`generateSceneGraphSvg` in `src/utils/designSceneExport.ts`, `DesignImageExportPane.vue`) remains 100 % lossless vector SVG for arbitrary large-format printing (e.g., A0 posters).

#### SPEC-DSG-009 -> REQ-DSG-009
- **Functional Requirement:** Strictly Local Direct AI Layout Execution, Hardware Advisor & 1-Click Setup (127.0.0.1) ([REQ-DSG-009](./REQ.md#req-dsg-009-strictly-local-direct-ai-layout-execution-hardware-advisor--1-click-setup-127001))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/design_ai_local.rs`](../src-tauri/src/design_ai_local.rs), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`detect_local_ai_hardware`, `check_local_ai_engine`, `install_or_start_local_ai_engine`, `pull_local_ai_model`, `cancel_local_ai_pull`, `delete_local_ai_model`, `run_local_ai_layout_pass`), [`src-tauri/Cargo.toml`](../src-tauri/Cargo.toml) (`reqwest` HTTP-only no-TLS, `futures-util`, `url`, `sysinfo`, Windows `windows` DXGI)
  - Frontend Store & UI: [`src/composables/useLocalAiSettings.ts`](../src/composables/useLocalAiSettings.ts), [`src/components/common/OriginFlagIcon.vue`](../src/components/common/OriginFlagIcon.vue), [`src/components/modals/LocalAiSettingsPane.vue`](../src/components/modals/LocalAiSettingsPane.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue), [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts), [`src/components/design/DesignInspectorDock.vue`](../src/components/design/DesignInspectorDock.vue), [`src/components/DesignTree.vue`](../src/components/DesignTree.vue), [`src/App.vue`](../src/App.vue)
- **Technical Implementation:**
  1. **Defense-in-Depth Loopback Guard:** `validate_loopback_endpoint` permits only `http` with `127.0.0.1`, `[::1]`, or `localhost` and rejects userinfo/non-loopback hosts; `reqwest` is compiled without TLS features and built with `.no_proxy()`.
  2. **Hardware Advisor, Grouped Families & Inline-SVG Origin Flags:** `detect_local_ai_hardware` queries `IDXGIFactory1::EnumAdapters1` (`DedicatedVideoMemory`) on Windows with `nvidia-smi` fallback, `sysinfo` for RAM/CPU/disk, and computes tier-based recommendations across curated EU/US families: Mistral Small 3.1 (`24B`, EU), Devstral (`24B`, EU), Mistral (`7B`, EU), Phi-4 (`14B`, US), and **Gemma 4** (`E2B`, `E4B`, `12B`, `26B`, US). `LocalAiSettingsPane.vue` groups variants per family with pill selectors and renders crisp cross-platform inline-SVG flags (`OriginFlagIcon.vue`: EU flag for Mistral, US flag for Google/Microsoft, optional CN warning icon) to avoid Windows WebView2 emoji-to-letter fallbacks.
  3. **Ollama-Only Discovery, Dynamic Installed List & Streaming Pull:** `check_local_ai_engine` exclusively probes Ollama's native `GET /api/tags` (`engine_kind`: `"ollama"` | `"none"`), enriches every installed model with `supports_vision` (`CURATED_EU_US_MODELS` or `POST /api/show`) and `origin_code`, and `resolve_ollama_binary()` checks `PATH` plus `%LOCALAPPDATA%\Programs\Ollama\ollama.exe` on Windows. `pull_local_ai_model` validates tags (`validate_ollama_model_tag`), enforces free disk space (`size_gb + 2.0 GB` for curated models, `2.0 GB` minimum buffer for custom tags), streams NDJSON from `POST /api/pull`, and honors `cancel_local_ai_pull`. Model removal uses inline confirmation before calling `DELETE /api/delete`, automatically falling back to the next remaining installed model (or `""`). The decoupled `.lgai.json` contract (`SPEC-DSG-008`) remains engine-agnostic.
  4. **Local Vision/Text Agent & Native Rust Optimizer Loop:** `run_local_ai_layout_pass` builds `LgAiEnvelopeV1`, validates an optional strictly Zero-PII `wireframe_png_data_url` (`validate_wireframe_png_data_url`: `data:image/png;base64,` prefix, PNG magic header, `<= 6 MB`), detects Vision support via `CURATED_EU_US_MODELS` or Ollama `POST /api/show` (`capabilities` containing `"vision"`), sends a multimodal `image_url` user message on Vision models (with automatic text-only retry fallback if Ollama rejects multimodal input), executes `optimize_envelope_native_rust` with up to 3 automatic validation/expansion iterations via `design_ai_bridge::preview_design_ai_import`, and persists atomically via `apply_design_ai_import`.

#### SPEC-DSG-010 -> REQ-DSG-010
- **Functional Requirement:** Poster Board Composer (`Tafel-Composer`) ([REQ-DSG-010](./REQ.md#req-dsg-010-poster-board-composer-tafel-composer--detached-stem-panels-master-overview-toggle--qr-anchors))
- **Architectural Layer & Component Mapping:**
  - SQLite Schema & Persistence: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`design_documents.show_master_root_tree INTEGER NOT NULL DEFAULT 1` + auto-migration), [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs) (`DesignDocumentDto.show_master_root_tree`, `PlacementSettingsDto.show_panel_qr_codes`, `panel_qr_base_url`, `display_mode = "detached_panel"`)
  - Frontend Domain & Auto-Grid: [`src/domain/design/sceneTypes.ts`](../src/domain/design/sceneTypes.ts), [`src/domain/design/tafelComposer.ts`](../src/domain/design/tafelComposer.ts) (`computeAutoGridPlacements`, `extractNestedQrParts`), [`src/domain/design/contourLayoutEngine.ts`](../src/domain/design/contourLayoutEngine.ts) (`personCardByDocAndId`, independent detached panel layout pass, offline SVG QR anchor generation), [`src/domain/design/edgeRouter.ts`](../src/domain/design/edgeRouter.ts) (scoped card lookup), [`src/domain/design/sceneGraphBuilder.ts`](../src/domain/design/sceneGraphBuilder.ts)
  - Store, UI & Export: [`src/composables/useDesignStudioStore.ts`](../src/composables/useDesignStudioStore.ts) (`setShowMasterRootTree`, `setShowPanelQrCodes`, `setAllSubtreesDisplayMode`, `autoArrangeDetachedPanelsGrid`), [`src/components/design/DesignSubtreeLayer.vue`](../src/components/design/DesignSubtreeLayer.vue), [`src/components/design/DesignPersonCard.vue`](../src/components/design/DesignPersonCard.vue), [`src/components/design/DesignCanvas.vue`](../src/components/design/DesignCanvas.vue), [`src/components/design/DesignSidebar.vue`](../src/components/design/DesignSidebar.vue), [`src/utils/designSceneExport.ts`](../src/utils/designSceneExport.ts)

---

### 2.6 Domain: Import & Differential Data Reconciliation (IMP)

#### SPEC-IMP-001 -> REQ-IMP-001
- **Functional Requirement:** Atomic Full GEDCOM & GEDZIP Import (5.5 – 7.0.x) ([REQ-IMP-001](./REQ.md#req-imp-001-atomic-full-gedcom--gedzip-import-55--70x))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/gedcom_core.rs`](../src-tauri/src/gedcom_core.rs) (`parse_gedcom_file`), [`src-tauri/src/parser.rs`](../src-tauri/src/parser.rs) (`import_gedcom`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`import_gedcom_file`, `create_tree_and_import`)
- **Technical Implementation:**
  `gedcom_core::parse_gedcom_file` handles `.ged`, `.gedcom`, and `.gdz` (GEDZIP) inputs, decodes UTF-8/BOM, UTF-16 LE/BE, Windows-1252, and ANSEL with automatic fallback, detects `HEAD.GEDC.VERS` (5.5, 5.5.1, 5.5EL, 5.5.5, 7.0.x), rejects GEDCOM 6.0 XML, and extracts structured GEDCOM 7.0 entities (`ParsedName`, `ParsedEvent`, `ParsedAssociation`, `ParsedFamcLink`, `ParsedExternalId`, `RESN`, `SEX X`, `NO MARR` & legacy unmarried fallbacks, `CONT`/`CONC`, `@`-escaping, `@VOID@`, `_LOC`, `SNOTE`/`NOTE`, and `DATE`+`PHRASE`). `parser::import_gedcom` clears existing tables and inserts `individuals`, `families`, `parent_child`, `events`, `person_names`, `associations`, and `external_ids` inside a single transaction.

#### SPEC-IMP-002 -> REQ-IMP-002
- **Functional Requirement:** Smart GEDCOM Staging & Matching ([REQ-IMP-002](./REQ.md#req-imp-002-smart-gedcom-staging--matching))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/gedcom_import_merge.rs`](../src-tauri/src/gedcom_import_merge.rs) (`stage_gedcom_for_merge`)
- **Technical Implementation:**
  `stage_gedcom_for_merge` loads the GEDCOM file into memory (`StagedGedcomData`) and scores matches against `individuals` (identical XREF = 100 pts, exact name + dates = 80 pts, phonetic/partial matches = 50–70 pts), returning a `GedcomMergePlan` to the frontend.

#### SPEC-IMP-003 -> REQ-IMP-003
- **Functional Requirement:** Differential 3-Way Merge with Conflict Resolution ([REQ-IMP-003](./REQ.md#req-imp-003-differential-3-way-merge-with-conflict-resolution))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/gedcom_import_merge.rs`](../src-tauri/src/gedcom_import_merge.rs) (`apply_gedcom_merge`)
  - UI Modal: [`src/components/modals/GedcomImportModal.vue`](../src/components/modals/GedcomImportModal.vue)
- **Technical Implementation:**
  `GedcomImportModal.vue` offers `new`, `replace`, and `merge` modes. In merge mode, a side-by-side diff lets the user choose per field (`fieldChoices`) and per record which value wins; records marked `RESN: LOCKED` in the database default all fields to DB and are skipped by bulk *"Adopt All Import Values"*. `apply_gedcom_merge` applies instructions atomically in SQLite and returns `MergeResultStats`.

---

### 2.7 Domain: Multi-Format Export & Chronicle Generation (EXP)

#### SPEC-EXP-001 -> REQ-EXP-001
- **Functional Requirement:** Scoped GEDCOM 7.0 & GEDZIP Export ([REQ-EXP-001](./REQ.md#req-exp-001-scoped-gedcom-70--gedzip-export))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/gedcom_export.rs`](../src-tauri/src/gedcom_export.rs) (`generate_gedcom`, `build_gedzip_bytes`, `resolve_scope_person_ids`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`preview_gedcom_export`, `export_gedcom_to_file`, `export_gedzip_bytes`)
  - UI Component: [`src/components/export/GedcomExportPane.vue`](../src/components/export/GedcomExportPane.vue)
- **Technical Implementation:**
  `resolve_scope_person_ids` computes the target person set via BFS according to scope (`All`, `Descendants`, `Ancestors`, `SpecificList`). `generate_gedcom` emits a GEDCOM 7.0 file (`2 VERS 7.0`, `1 SCHMA` for extension tags, `CONT`-only line wrapping, `PHRASE` date substructures, `UID`, `RESN`, `SEX X`, `person_names`, structured `events`/`FACT`/`NO`, `ASSO`/`ROLE`, `EXID`/`REFN`, `PEDI`/`STAT`, `1 NO MARR` for unmarried partnerships, `0 TRLR`). `export_gedcom_to_file` writes `.ged` directly or packages `gedcom.ged` into a `.gdz` GEDZIP archive.

#### SPEC-EXP-002 -> REQ-EXP-002
- **Functional Requirement:** Structured CSV Export ([REQ-EXP-002](./REQ.md#req-exp-002-structured-csv-export))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/csv_export.rs`](../src-tauri/src/csv_export.rs) (`generate_csv`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`preview_csv_export`, `export_csv_to_file`)
  - UI Component: [`src/components/export/CsvExportPane.vue`](../src/components/export/CsvExportPane.vue)
- **Technical Implementation:**
  `generate_csv` filters persons by scope, resolves father and mother full names via an in-memory map, escapes fields (`escape_csv_field`), and prepends UTF-8 BOM `\u{FEFF}` when `include_bom` is enabled. `CsvExportPane.vue` switches between rendered table preview (`parsedCsvTable`) and raw `.csv` text.

#### SPEC-EXP-003 -> REQ-EXP-003
- **Status:** **Retired / Removed (WP 0).** Superseded by [SPEC-EXP-006](./SPEC.md#spec-exp-006---req-exp-006).
- **Functional Requirement:** Self-Contained Interactive HTML Chronicle ([REQ-EXP-003](./REQ.md#req-exp-003-self-contained-interactive-html-chronicle))
- **Removal Summary:**
  - Deleted obsolete files: `src/components/export/HtmlExportPane.vue`, `src/utils/htmlExport.ts`, and `src/assets/vendor/d3.v7.min.ts`.
  - Removed the `'html'` tab from [`src/components/ExportView.vue`](../src/components/ExportView.vue) and dead `html_export` / `export_html_*` / `export_panel_*` keys from all four locale JSON files (`de`, `en`, `fr`, `pt`); generalized `export_save_error`.
  - Extracted the shared pure TypeScript types and Henry-code tree builder (`ExportSpouseConnection`, `ExportPersonInput`, `ExportSpouseNode`, `ExportBranchSummary`, `ExportLinkedChild`, `ExportTreeNode`, `ExportStats`, `parseBirthSortKey`, `generateNextHenryCode`, `buildInteractiveExportTree`) into [`src/utils/exportTreeBuilder.ts`](../src/utils/exportTreeBuilder.ts).

#### SPEC-EXP-004 -> REQ-EXP-004
- **Functional Requirement:** High-Resolution Image & Vector Tree Export ([REQ-EXP-004](./REQ.md#req-exp-004-high-resolution-image--vector-tree-export))
- **Architectural Layer & Component Mapping:**
  - Frontend Utility: [`src/utils/designSceneExport.ts`](../src/utils/designSceneExport.ts)
  - UI Component: [`src/components/export/DesignImageExportPane.vue`](../src/components/export/DesignImageExportPane.vue)
- **Technical Implementation:**
  `designSceneExport.ts` renders the computed `DesignSceneGraph` (cards, orthogonal/organic connectors, line bridges, and embedded background images) directly into sanitized SVG XML. For PNG/JPG output, the SVG is rasterized onto an offscreen HTML5 `<canvas>` at the requested scale factor (e.g., 1x or 2x) via `canvas.toBlob(...)`.

#### SPEC-EXP-005 -> REQ-EXP-005
- **Functional Requirement:** 2+1 LaTeX Family Book, AST Masks & Protected Book Directory Sync ([REQ-EXP-005](./REQ.md#req-exp-005-21-latex-family-book-ast-masks--protected-book-directory-sync))
- **Architectural Layer & Component Mapping:**
  - Frontend Domain & Utilities: [`src/domain/lineage/nameNormalization.ts`](../src/domain/lineage/nameNormalization.ts) (`normalizePersonNames`, `normalizeNameToken`), [`src/utils/latexExport.ts`](../src/utils/latexExport.ts) (`generateLatexExport`, `generateStarterMainTex`, `compileStandardOptionsToMasks`, `resolveIntroPathForPerson`, `LatexStandardStyleOptions`), [`src/utils/latexAst.ts`](../src/utils/latexAst.ts) (`AstNode`, `KNOWN_LATEX_VAR_NAMES` including `eltern_hinweis`, `stamm_kuerzel`, `stamm_name`, `trennung`, `trennungsdatum`, `parseMaskAst`, `evaluateMaskAst`, `evaluateConditionExpr`)
  - Rust Backend & DB: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`latex_export_templates`, `latex_book_configs`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`inspect_latex_book_directory`, `detect_latex_master_files`, `is_latex_master_file_candidate`, `validate_latex_master_filename`, `sync_latex_export_directory`, `init_latex_starter_project`, `create_or_open_latex_intro_file`, `export_latex_one_shot_bundle`, `get_latex_book_config`, `save_latex_book_config`, `validate_latex_export_subpath`, `validate_latex_intro_subpath`, `extract_latex_intro_anchor`)
  - UI Components: [`src/components/export/LatexExportPane.vue`](../src/components/export/LatexExportPane.vue), [`src/components/export/LatexConfigModal.vue`](../src/components/export/LatexConfigModal.vue), [`src/components/export/LatexStarterProjectModal.vue`](../src/components/export/LatexStarterProjectModal.vue)
- **Technical Implementation:**
  - **2+1 File Model & Sync:** `generateLatexExport` emits `export/lineagegraph-format.tex` (conflict-free `\providecommand` macros and documented spacing multipliers `\lgSepDeeperFactor`, `\lgSepSameFactor`, `\lgSepShallowerFactor`, `\lgSepMarriageFactor`, `stammEinleitung`, `\lgAfterIntroSep`, `\lgBranchHeading`), `export/stammfolge.tex` (chapter sequence, optional branch overview table, `\lgLoadIntroIfExists{texte/intros/...}`, and flat `\input{export/stammbaum/...}`), and modular branch files `export/stammbaum/stamm_*.tex` (`stamm_vorfahren.tex`, `stamm_hauptstamm.tex`, `stamm_<code_slug>.tex`). `sync_latex_export_directory` validates paths strictly via `validate_latex_export_subpath` (`export/` only) and optionally removes obsolete `export/stammbaum/stamm_*.tex` files (`pruneObsoleteFiles`), leaving master `.tex` files and `texte/intros/*.tex` untouched.
  - **Stable Intro Anchors (`% lg-anchor:`):** `create_or_open_latex_intro_file` (`ensure_latex_intro_file_impl`) creates missing intro files at `texte/intros/intro_<branch-name>.tex` (fallback `intro_<henry>_<name>.tex`, guarded by `validate_latex_intro_subpath`) with `% lg-anchor: <person_id>` on line 1. `inspect_latex_book_directory` extracts `existing_intro_anchors` so `resolveIntroPathForPerson` preserves bindings even after branch renames.
  - **Renamed Master File Detection, Starter Project & Persistence:** `detect_latex_master_files` / `is_latex_master_file_candidate` scans the target book directory for any `.tex` file containing `\documentclass` and `\input{export/...}` (stripping comments via `strip_latex_line_comment`), recognizing renamed master files (e.g., `family_book.tex`), displaying multi-master warnings, and protecting existing master files by default. `LatexStarterProjectModal.vue` lets users specify a custom filename (`validate_latex_master_filename`, default `main.tex`) and triggers `generateStarterMainTex` + `init_latex_starter_project` (`pdflatex` vs. `lualatex`, `scrbook`/`scrartcl`/`article`, paper size, font size, margins, optional `imakeidx` index). `get_latex_book_config` and `save_latex_book_config` persist settings per proband in `latex_book_configs`.
  - **Genealogical Name Normalization & AST Masks (Standard vs. Expert Mode):** `nameNormalization.ts` (`normalizePersonNames`) extracts canonical birth/maiden anchors, deduplicated married names, `genanntName`/farm names, `SPFX`, and `NICK` from `individuals` + `person_names`. `LatexConfigModal.vue` compiles Standard Mode options (`parentHintMode`: `'none' | 'disambiguate' | 'all'`, `showAlternateNames`, `explicitNameMode`, `showSeparationDetails`, `useDivorceLeadingSymbol`, `showBranchShortCode`, `introBreakStyle`: `'page_break' | 'flow'`) via `compileStandardOptionsToMasks` supporting marriages (`⚭`/`⚮`) and unmarried partnerships (`⚯`); Expert Mode enables direct editing with `@if` conditionals, conditional wrappers (`{, ?scheidung}`, `{, ?trennung}`), and variables (`{eltern_hinweis}`, `{stamm_kuerzel}`, `{stamm_name}`, `{trennung}`, `{trennungsdatum}`).

#### SPEC-EXP-006 -> REQ-EXP-006
- **Functional Requirement:** Cross-Platform Zero-Knowledge PWA Sharing (.lgview & Static Web Package) ([REQ-EXP-006](./REQ.md#req-exp-006-cross-platform-zero-knowledge-pwa-sharing-lgview--static-web-package))
- **Architectural Layer & Component Mapping:**
  - Shared Format, Crypto, Privacy, Tree Builder & Algorithms: [`src/utils/exportTreeBuilder.ts`](../src/utils/exportTreeBuilder.ts) (`buildInteractiveExportTree`, `ExportTreeNode`, `ExportPersonInput`), [`src/viewer/shared/lgviewFormat.ts`](../src/viewer/shared/lgviewFormat.ts) (`LGVIEW1`, `encryptLgviewPayload`, `decryptLgviewEnvelope`, `decryptLgviewWithKey`, `generateStrongPassphrase`), [`src/viewer/shared/privacyFilter.ts`](../src/viewer/shared/privacyFilter.ts) (`applyPrivacyFilter`, `isPotentiallyLiving`), [`src/viewer/shared/relationshipFinder.ts`](../src/viewer/shared/relationshipFinder.ts) (`findRelationship`, `describeBloodRelationship`), [`src/viewer/shared/dateFormat.ts`](../src/viewer/shared/dateFormat.ts), [`src/viewer/shared/viewerI18n.ts`](../src/viewer/shared/viewerI18n.ts)
  - Standalone PWA Viewer & Build: [`src/viewer/ViewerApp.vue`](../src/viewer/ViewerApp.vue), [`src/viewer/main.ts`](../src/viewer/main.ts), [`src/viewer/storage.ts`](../src/viewer/storage.ts), [`src/viewer/qrScanner.ts`](../src/viewer/qrScanner.ts) (`jsqr` + native `BarcodeDetector`), [`viewer/index.html`](../viewer/index.html), [`viewer/public/manifest.webmanifest`](../viewer/public/manifest.webmanifest), [`viewer/public/sw.js`](../viewer/public/sw.js), [`vite.config.viewer.ts`](../vite.config.viewer.ts), [`scripts/sync-viewer-bundle.mjs`](../scripts/sync-viewer-bundle.mjs), [`.github/workflows/deploy-viewer.yml`](../.github/workflows/deploy-viewer.yml)
  - Desktop Export UI & Rust Backend: [`src/components/export/MobileShareExportPane.vue`](../src/components/export/MobileShareExportPane.vue), [`src/components/ExportView.vue`](../src/components/ExportView.vue), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`save_binary_file` with `.lgview`, `export_web_viewer_zip`)
- **Technical Implementation:**
  - **`.lgview` Container & WebCrypto:** `encryptLgviewPayload` compresses JSON payloads via `CompressionStream('gzip')` (with fallback) and encrypts with AES-256-GCM using PBKDF2-SHA256 (`310,000` iterations, 16-byte salt, 12-byte IV). `storage.ts` stores encrypted envelopes and optional non-extractable `CryptoKey` objects per `treeId` in `IndexedDB` (`lineagegraph_viewer_v1`) plus a `shared_files` handoff store for Android `share_target` POSTs intercepted by `sw.js`.
  - **Viewer Build & 1-Click `.zip` Bundling:** `npm run build:viewer` builds `dist-viewer/` via `vite.config.viewer.ts` (`base: './'`) and mirrors all assets plus `bundle-manifest.json` into `public/viewer-bundle/`. `MobileShareExportPane.vue` fetches those bundled assets at export time, appends the encrypted `tree.lgview`, and invokes `export_web_viewer_zip` (validating relative archive paths against traversal).
  - **D3 Tree, Branch Colors & Interactions:** `MobileShareExportPane.vue` passes `resolvedBranchIndex` (`useLineageBranches`) into `buildInteractiveExportTree`. `ViewerApp.vue` collapses `depth >= 1` by default, measures `.viewer-text-group` widths via `getBBox()` so outgoing links start to the right of parent names (`posX + 12 + width + 10`), colors links/dots/anchors with `lineage_branch_color`, expands collapsed nodes on name click, and toggles collapse exclusively on the left dot.
  - **2-Stage QR Scanner, Kinship Card & Deep-Links (`WP 2`):** `qrScanner.ts` constructs/parses `<Base-URL>#rel=<Henry-Code>` (plus `?rel=`, `LG:`, bare codes), clears handled `#rel=`/`?rel=` URL parameters via `clearDeepLinkUrlHash` (`history.replaceState`) so reloads do not re-open stale overlays while new scans still trigger `hashchange`, uses `facingMode: { ideal: 'environment' }`, runs hardware-accelerated `BarcodeDetector` on Android Chrome/Edge with `jsQR` fallback on iOS Safari/Firefox. `src/viewer/shared/qrWorkflow.ts` (`evaluateQrScanOutcome`) classifies scans into `unknown`, `prompt_my_start` (no *My Start* set yet), `self_scan`, or `kinship_card` (computing kinship across descendant and partner codes via `findRelationship`). `ViewerApp.vue` renders a compact floating result card with 1-tap *Save as My Start*, *Highlight path*, *Person details*, and *Scan next QR*.
  - **Event Deployment, Expiration & RAM-Only Enforcement (`WP 1`):** `lgviewFormat.ts` adds `LgviewCachePolicy` (`'persistent' | 'until_expiry' | 'ram_only'`), `expiresAtIso`, and `eventModeLabel` to both the encrypted `LgviewMeta` and the unencrypted `LgviewEnvelope` header, plus `normalizeCachePolicy`, `isLgviewExpired`, `resolveEffectiveCachePolicy`, and `resolveEffectiveExpiresAt` (preventing header tampering from downgrading policy or extending expiry). `storage.ts` adds `purgeExpiredStoredTrees`, `clearCachedHostedTreeFromSwCache`, and non-PII `localStorage` `myHenryCode` helpers (`getSavedMyStart`/`setSavedMyStart`/`clearSavedMyStart`). `viewer/public/sw.js` (`lineagegraph-viewer-v3`) fetches `tree.lgview` network-first and refuses to cache responses declaring `"cachePolicy":"ram_only"`. `ViewerApp.vue` enforces expiry before decrypt, after decrypt, and on a 30s active-session timer, showing an expiry card with a `cache: 'no-store'` reload button for hosted packages. `MobileShareExportPane.vue` exposes the Event Deployment controls, validates future expiry timestamps, and recommends `until_expiry` when `privacyLevel === 'full'`.
  - **Privacy-Safe Statistics & Facts Dashboard (`WP 3`):** `src/viewer/shared/viewerStatistics.ts` (`computeViewerStatistics`, `LgviewStatistics`) computes KPIs, 5/10-year living relatives timeline, branch sizes, Top-5 oldest persons and largest families, and Top-10 given names/surnames/places strictly from the already privacy-filtered `ExportTreeNode` tree. `MobileShareExportPane.vue` attaches `statistics` inside the encrypted `LgviewPayload` (with lazy fallback in `ViewerApp.vue` for legacy `.lgview` files). `src/viewer/components/ViewerStatsPanel.vue` renders a responsive 2×2 dashboard (1-column on mobile) with a D3 area/line chart (`ResizeObserver` + tooltip), clickable branch/record jump links, and tabbed names/places rankings.

#### SPEC-EXP-007 -> REQ-EXP-007
- **Functional Requirement:** Event & Printables Export Module ([REQ-EXP-007](./REQ.md#req-exp-007-event--printables-export-module-qr-name-badges-table-tents-correction-cards--gap-poster))
- **Architectural Layer & Component Mapping:**
  - Pure Export Engine & Offline QR: [`src/utils/eventPrintExport.ts`](../src/utils/eventPrintExport.ts) (`createQrMatrix`, `generateQrSvg`, `extractEventBadgeCandidates`, `matchGuestListCsv`, `generateBadgesCsv`, `generateBadgesPrintHtml`, `generateTableTentsPrintHtml`, `generateCorrectionCardsPrintHtml`, `generateResearchPosterPrintHtml`, `escapeHtml`) using `qrcode` (MIT, bundled offline)
  - Desktop Export UI: [`src/components/export/EventPrintExportPane.vue`](../src/components/export/EventPrintExportPane.vue), [`src/components/ExportView.vue`](../src/components/ExportView.vue) (`event_print` tab)
  - Reused Helpers & Backend IPC: [`src/utils/exportTreeBuilder.ts`](../src/utils/exportTreeBuilder.ts), [`src/viewer/shared/privacyFilter.ts`](../src/viewer/shared/privacyFilter.ts) (`isPotentiallyLiving`), [`src/viewer/shared/qrScanner.ts`](../src/viewer/shared/qrScanner.ts) (`buildQrTargetUrl`), `analyze_research_gaps`, `save_design_file`
- **Technical Implementation:**
  - Generates deterministic single-`<path>` inline SVG QR codes synchronously (`QRCode.create(..., { errorCorrectionLevel: 'M' })`), keeping print documents fully self-contained and crisp at any DPI.
  - Shares `lineagegraph_share_viewer_url` with `MobileShareExportPane.vue`; never persists the optional table-tent event password in `localStorage`.
  - Uses explicit `.ts` relative value imports inside `eventPrintExport.ts` so `scripts/test-event-print.mjs` runs natively in Node ESM and verifies QR scannability via `jsQR`.

#### SPEC-EXP-008 -> REQ-EXP-008
- **Functional Requirement:** Offline Browser-Kiosk, 5-Type Update Tickets (`.lgpatch`) & Staging Batch Importer ([REQ-EXP-008](./REQ.md#req-exp-008-offline-browser-kiosk-5-type-update-tickets-lgpatch--staging-batch-importer))
- **Architectural Layer & Component Mapping:**
  - Shared Patch Format & Crypto: [`src/viewer/shared/patchFormat.ts`](../src/viewer/shared/patchFormat.ts) (`LGPATCH1`, `UpdateTicket`, `LgPatchBundle`, `computeTicketSnapshotHash`, `sha256Hex`, `encodePatchBlock`, `decodePatchBlocks`, `serializePatchBundle`, `parsePatchInput`)
  - Viewer Storage & SW: [`src/viewer/storage.ts`](../src/viewer/storage.ts) (`DB_VERSION = 2`, `STORE_TICKETS`, `saveKioskTicket`/`listKioskTickets`/`deleteKioskTicket`/`clearKioskTickets`), [`viewer/public/sw.js`](../viewer/public/sw.js) (`lineagegraph-viewer-v4`, IDB v2 schema)
  - Viewer Kiosk & Export UI: [`src/viewer/ViewerApp.vue`](../src/viewer/ViewerApp.vue), [`src/viewer/shared/lgviewFormat.ts`](../src/viewer/shared/lgviewFormat.ts) (`LgviewKioskConfig` encrypted in `LgviewMeta`), [`src/components/export/MobileShareExportPane.vue`](../src/components/export/MobileShareExportPane.vue) (Kiosk toggle, Admin PIN hash, inactivity timeout, `kiosk-data.js`, `Start-Kiosk.bat`, `Start-Kiosk.command`, `KIOSK-README.txt`)
  - Rust Staging Importer & Desktop Inbox: [`src-tauri/src/mcp_staging.rs`](../src-tauri/src/mcp_staging.rs) (`parse_guest_tickets_from_input`, `import_guest_patch_input`, `accept_proposal` handlers for `guest_person_update`, `guest_spouse_update`, `guest_child_add`, `guest_parents_add`, `guest_note`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`import_guest_patch_input` IPC command), [`src/components/modals/AiStagingReviewModal.vue`](../src/components/modals/AiStagingReviewModal.vue), [`src/App.vue`](../src/App.vue)

---

### 2.8 Domain: Research Assistant & Genealogical Gap Finder (RES)

#### SPEC-RES-001 -> REQ-RES-001
- **Functional Requirement:** Rule-Based Gap Detection & Heuristics ([REQ-RES-001](./REQ.md#req-res-001-rule-based-gap-detection--heuristics))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/research.rs`](../src-tauri/src/research.rs) (`analyze_gaps`, `extract_year`, `parse_date_fractional_year`)
  - Tauri Command: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`analyze_research_gaps`, `get_research_statistics`)
  - Types & Composables: [`src/types/research.ts`](../src/types/research.ts), [`src/composables/useResearchAssistant.ts`](../src/composables/useResearchAssistant.ts), [`src/composables/useLineageBranches.ts`](../src/composables/useLineageBranches.ts)
- **Technical Implementation:**
  `analyze_gaps` iterates over the scoped person set running four deterministic heuristics:
  1. `MISSING_PARENTS`: checks missing `father_id` / `mother_id` (line dead ends or single unknown parent).
  2. `MISSING_DEATH`: checks missing `death_date` when birth year exceeds `max_age_years` (default: 110).
  3. `MISSING_PLACE`: checks missing `birth_place` or `death_place` when the corresponding date exists.
  4. `CHILD_GAP`: checks sequential sibling intervals via `parse_date_fractional_year` flagging gaps `>= child_gap_years` (default: 3.5 years).
  On the frontend, `useResearchAssistant.ts` supports branch filtering (`selectedBranchId`, `includeSubBranches`) via `matchesLineageBranchFilter` when `scopeType === 'proband'` and renders branch badges on dossiers in `ResearchAssistantView.vue`.

#### SPEC-RES-002 -> REQ-RES-002
- **Functional Requirement:** Contextual Research Recommendations & Archive Links ([REQ-RES-002](./REQ.md#req-res-002-contextual-research-recommendations--archive-links))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/research.rs`](../src-tauri/src/research.rs) (`generate_archive_links`, `url_encode`)
  - UI Component: [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue)
- **Technical Implementation:**
  `generate_archive_links` builds URL-encoded queries for FamilySearch (`q.givenName`, `q.surname`, `q.birthLikePlace`, `[year-2, year+2]`), Matricula Online, Archion, and Meyers Gazetteer, opened via `@tauri-apps/plugin-opener`. Contextual hints differentiate civil registry vs. parish record eras (e.g., 1874/1876 cutoff in Germany).

#### SPEC-RES-003 -> REQ-RES-003
- **Functional Requirement:** Priority Scoring & Persistent Task Management ([REQ-RES-003](./REQ.md#req-res-003-priority-scoring--persistent-task-management))
- **Architectural Layer & Component Mapping:**
  - SQLite Schema: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`research_tasks` table and indexes)
  - Rust Backend: [`src-tauri/src/research.rs`](../src-tauri/src/research.rs) (`calculate_priority_score`, `upsert_task_status`, `load_persisted_tasks`)
  - Tauri Command: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`update_research_task_status`)
  - Frontend View & Navigation: [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue), [`src/App.vue`](../src/App.vue)
- **Technical Implementation:**
  - **Scoring:** Base score by gap type (`MISSING_PARENTS`: 70, `CHILD_GAP`: 55, `MISSING_DEATH`: 50, `MISSING_PLACE`: 40), boosted for direct ancestral lines (+20) and context availability (+10). Tiers: `>= 85` (Urgent), `65–84` (High), `45–64` (Medium), `< 45` (Low).
  - **Persistence & Cascades:** `research_tasks` enforces `FOREIGN KEY(person_id) REFERENCES individuals(id) ON DELETE CASCADE` and upserts via `ON CONFLICT(id) DO UPDATE`.
  - **Hybrid Completion:** Tasks omitted in subsequent scans automatically resolve to `completed`, paired with manual status updates and notes.

#### SPEC-RES-004 -> REQ-RES-004
- **Functional Requirement:** Configurable Research Portals & Person-Centered Research Dossier ([REQ-RES-004](./REQ.md#req-res-004-configurable-research-portals--person-centered-research-dossier))
- **Architectural Layer & Component Mapping:**
  - Types: [`src/types/research.ts`](../src/types/research.ts) (`ResearchPortalConfig`, `PortalAccessType`, `ResearchSettings`)
  - Composable: [`src/composables/useResearchPortals.ts`](../src/composables/useResearchPortals.ts) (`generatePortalUrl`, `loadStoredPortals`, `savePortals`, `resetToDefaults`)
  - Settings: [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue) (`Research Assistant` tab → portal catalog)
  - UI Dossier & Gap Matrix: [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue)
- **Technical Implementation:**
  - **Portal Configuration:** 9 preconfigured portals (`familysearch`, `matricula`, `archion`, `ancestry`, `myheritage`, `compgen_gedbas`, `meyers`, `findagrave`, `geneanet`) with access badges (`free`, `free_registration`, `subscription`, `freemium`); paid portals default to disabled.
  - **URL Interpolation:** `generatePortalUrl` interpolates URL-encoded placeholders (`{given}`, `{surname}`, `{place}`, `{birth_place}`, `{death_place}`, `{birth_year}`, `{death_year}`, `{birth_from}`, `{birth_to}`) and strips empty parameters.
  - **Person-Centered Dossier:** Centralized portal bar per person header, compact checklist rows with 1-click status pill, expandable advice/notes accordion, batch action `Mark All Completed`, `Hide Completed` filter, and 1-click navigation (`navigate-tree`, `navigate-table`, `open-details`).

#### SPEC-RES-005 -> REQ-RES-005
- **Functional Requirement:** Isolated Branch Detection & Analysis (Island Finder) ([REQ-RES-005](./REQ.md#req-res-005-isolated-branch-detection--analysis-island-finder))
- **Architectural Layer & Component Mapping:**
  - SQLite Persistence: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`isolated_branch_states` table)
  - Rust Backend: [`src-tauri/src/research.rs`](../src-tauri/src/research.rs) (`find_isolated_branches`, `upsert_isolated_branch_state`, `evaluate_pair_suggestion`, `phonetic_surname_key`, `analyze_gaps` `person_ids` scope)
  - Tauri Commands: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`get_isolated_branches`, `update_isolated_branch_state`)
  - Types: [`src/types/research.ts`](../src/types/research.ts) (`IsolatedBranchesResultDto`, `IsolatedBranchDto`, `BranchPersonSummary`, `BranchEdgeDto`, `MatchReasonItem`, `SuggestedConnection`)
  - Composables: [`src/composables/useResearchAssistant.ts`](../src/composables/useResearchAssistant.ts) (`isolatedBranchesData`, `loadIsolatedBranches`, `updateIsolatedBranchState`, `setPersonIdsScope`), [`src/composables/usePersons.ts`](../src/composables/usePersons.ts) (`tablePersonIdsFilter`)
  - UI Components: [`src/components/research/ResearchAssistantView.vue`](../src/components/research/ResearchAssistantView.vue), [`src/components/research/IsolatedBranchesPane.vue`](../src/components/research/IsolatedBranchesPane.vue), [`src/components/research/IsolatedArchipelagoMap.vue`](../src/components/research/IsolatedArchipelagoMap.vue), [`src/components/research/IsolatedBranchMiniGraph.vue`](../src/components/research/IsolatedBranchMiniGraph.vue), [`src/components/table/PersonTableView.vue`](../src/components/table/PersonTableView.vue)
- **Technical Implementation:**
  - **Graph Connectivity & Topological Generations:** Models undirected adjacency over `parent_ids`, `father_id`, `mother_id`, `children_ids`, and `spouses` for BFS component decomposition; cycle-safe relaxation computes `generation_in_branch`, separates true `root_ancestors` from `married_in_spouses`, and exports deduplicated `edges` (`parent_child` / `spouse`).
  - **Main Tree & Secondary Configured Trees:** Component containing `active_proband_id` (or largest component) is the Main Tree; non-main components containing any `root_ancestors` entry are flagged with `is_configured_tree = true` and `configured_root_ids`.
  - **Categorized Connection Heuristics:** Uses umlaut/prefix/phonetic surname indexing (including `alt_names`), given-name token overlap, sex compatibility, place matching, and explicit SQLite `associations` to classify suggestions into `association`, `duplicate` (`same_person`), and `relationship` (`main_is_parent`, `isolated_is_parent`, `sibling_or_spouse`) across both `main_tree` (up to 4) and `isolated_branch` (up to 2) targets with structured `reason_items`.
  - **Persistence & Cross-View Actions:** Persists branch `status` (`open`/`separate`/`ignored`) and `notes` keyed by canonical `anchor_person_id` in `isolated_branch_states`; table jump sets `tablePersonIdsFilter` (switching proband scope when needed); gap analysis uses `ResearchScope { scope_type: "person_ids", person_ids }`; direct relationship linking invokes `add_child_link` / `link_spouses`.
  - **Visualizations & Master-Detail UI:** 5-column KPI dashboard (including clickable *With Suggestions* filter), collapsible D3 Archipelago Overview Map with dashed bridge lines, Master-Detail list with mini-timelines, D3 layered family Mini-Tree with couple bars and candidate highlight, 1-hop family-context Quick-Inspector, and compact Singletons Table with multi-select batch deletion.

---

### 2.9 Domain: Embedded GDPR- & PStG-Compliant MCP Server (MCP)

#### SPEC-MCP-001 -> REQ-MCP-001
- **Functional Requirement:** Embedded GDPR- & PStG-Compliant MCP Server ([REQ-MCP-001](./REQ.md#req-mcp-001-privacy-by-design-scoped-data-facade-pstg--5--resn-gatekeeper--audit-log))
- **Architectural Layer & Component Mapping:**
  - SQLite Schema & Export Sanitization: [`src-tauri/src/db.rs`](../src-tauri/src/db.rs) (`mcp_token_map`, `mcp_audit_log`, `ai_staging_proposals`), [`src-tauri/src/design_repo.rs`](../src-tauri/src/design_repo.rs) (token sync on rename/merge & `.lgproj` table cleanup)
  - Rust Backend: [`src-tauri/src/mcp_data_layer.rs`](../src-tauri/src/mcp_data_layer.rs) (`ScopedDataFacade`, `McpAccessTier`, `PrivacyClassification`, PStG/RESN gatekeeper, audit helpers), [`src-tauri/src/mcp_config.rs`](../src-tauri/src/mcp_config.rs) (`mcp_config.json`, SHA-256 profiles, constant-time auth), [`src-tauri/src/mcp_server.rs`](../src-tauri/src/mcp_server.rs) (`axum` 0.8 + `tokio` Streamable HTTP on `127.0.0.1`), [`src-tauri/src/mcp_analytics.rs`](../src-tauri/src/mcp_analytics.rs) (UC-2/UC-3 Tier 1–2 tools), [`src-tauri/src/mcp_staging.rs`](../src-tauri/src/mcp_staging.rs) (`ai_draft` staging queue & `RESN: LOCKED` accept guard), [`src-tauri/src/mcp_chronicle.rs`](../src-tauri/src/mcp_chronicle.rs) (UC-4 chronicle, duplicates, Tier 3 local media)
  - Tauri Commands: [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (server lifecycle including `emergency_stop_mcp_server` Not-Aus which stops the listener and sets `auto_start_on_launch = false`, profile CRUD, audit log export/clear, `sync_design_live_metrics`, staging review commands)
  - UI Components: [`src/components/modals/McpSettingsPane.vue`](../src/components/modals/McpSettingsPane.vue), [`src/components/modals/AiStagingReviewModal.vue`](../src/components/modals/AiStagingReviewModal.vue), [`src/components/modals/SettingsModal.vue`](../src/components/modals/SettingsModal.vue), [`src/components/DesignTree.vue`](../src/components/DesignTree.vue), [`src/App.vue`](../src/App.vue)
- **MCP Tool Surface (21 Tools across Tiers 0–3):**
  - *Tier 0 (UC-1 Design Studio):* `design_list_documents`, `design_get_layout_envelope`, `design_get_wireframe_svg`, `design_preview_layout_solution`, `design_apply_layout_solution`
  - *Tier 1–2 (UC-2/UC-3):* `tree_get_anonymized_overview`, `research_list_gaps`, `research_list_islands`, `research_add_task_advice`, `quality_scan_plausibility`, `graph_find_kinship_path`
  - *Staging (`ai_draft`, requires `allow_staging_proposals`):* `staging_propose_extracted_records`, `staging_propose_anomaly_fix`, `staging_propose_duplicate_pair`, `staging_list_proposals`
  - *Tier 2b/3 (UC-4/UC-3):* `chronicle_list_branches`, `chronicle_get_branch_dossier`, `chronicle_propose_chapter_draft`, `quality_find_name_duplicates`
  - *Tier 3 strictly (`LocalOnlyOllama` + `allow_local_media`):* `media_list_local_assets`, `media_get_local_asset_base64`

#### SPEC-MCP-002 -> REQ-MCP-002
- **Functional Requirement:** Zero-PII Documentation, Use-Case Playbooks & Live Capabilities via MCP ([REQ-MCP-002](./REQ.md#req-mcp-002-zero-pii-documentation-use-case-playbooks--live-capabilities-via-mcp))
- **Architectural Layer & Component Mapping:**
  - Rust Backend: [`src-tauri/src/mcp_docs.rs`](../src-tauri/src/mcp_docs.rs) (`include_str!` embedding, `OnceLock` lazy index, `github_slug` parity with `scripts/vite-plugin-user-guide.ts`, weighted snippet search, 24 KiB capped section reader, guidance & resource provider), [`src-tauri/src/mcp_server.rs`](../src-tauri/src/mcp_server.rs) (`initialize` advertising `resources`, `resources/list`, `resources/read`, and 5 `Tier 0` tool handlers with `audit_log_safe`), [`src-tauri/src/lib.rs`](../src-tauri/src/lib.rs) (`pub mod mcp_docs;`).
  - Embedded Knowledge Package: [`docs/ai-context/use_cases.json`](../docs/ai-context/use_cases.json) (13 lean routing playbooks across 6 domains), [`docs/ai-context/app_troubleshooting.json`](../docs/ai-context/app_troubleshooting.json) (7 app-specific diagnostic clusters + `external_knowledge_policy`), [`docs/ai-context/ui_glossary.json`](../docs/ai-context/ui_glossary.json) (UI map, UI-vs-MCP capability matrix, core app terms).
- **MCP Tool & Resource Surface (Tier 0, Zero-PII, Read-Only):**
  - *Tools (5 new, 26 total):* `app_get_capabilities`, `docs_get_toc`, `docs_search`, `docs_get_section`, `docs_get_guidance`.
  - *Resources:* `lineagegraph://docs/user-guide/de`, `lineagegraph://docs/user-guide/en`, `lineagegraph://docs/use-cases`, `lineagegraph://docs/troubleshooting`, `lineagegraph://docs/ui-glossary`.
- **Slug & Context Guarantees:** `github_slug` preserves Unicode letters (including `äöüß`), spaces→`-`, duplicate suffixes (`-1`, `-2`), strips HTML tags and static TOC blocks, and resolves `<a id="glossar-...">` anchors. Unit tests assert that every `user_guide_sections` / `related_guide_sections` / `guide_section` reference exists in both `USER_GUIDE.de.md` and `USER_GUIDE.en.md`.
