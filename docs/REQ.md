# Functional Requirements Specification (REQ)

**System:** LineageGraph  
**Document Version:** 3.5.0  
**Status:** Released Current State  
**Date:** December 29, 2026  
**Referenced Documents:** [SPEC.md](./SPEC.md), [Architecture.md](./Architecture.md)

---

## 1. Introduction & Objectives

This document defines all functional requirements for the **LineageGraph** (*stammbaum*) system. It describes the functional scope, business value, and binding acceptance criteria and business rules.

Each requirement carries a unique identifier (`REQ-<DOMAIN>-<NR>`) that is traced end-to-end across the technical specification ([SPEC.md](./SPEC.md)) and the traceability matrix ([Architecture.md](./Architecture.md)).

```mermaid
graph TD
    classDef req fill:#e1f5fe,stroke:#0288d1,stroke-width:1.5px,color:#01579b;
    classDef cat fill:#f3e5f5,stroke:#7b1fa2,stroke-width:2px,color:#4a148c;

    CAT_TRM["1. Tree & Workspace Management (TRM)"]:::cat
    CAT_DAT["2. Person & Relationship Data (DAT)"]:::cat
    CAT_ALG["3. Genealogical Algorithms (ALG)"]:::cat
    CAT_UI["4. User Interface & Views (UI)"]:::cat
    CAT_DSG["5. Design Studio & Layout (DSG)"]:::cat
    CAT_IMP["6. Import & Merge System (IMP)"]:::cat
    CAT_EXP["7. Export & Publishing (EXP)"]:::cat
    CAT_RES["8. Research Assistant (RES)"]:::cat

    CAT_TRM --> REQ_TRM_001["REQ-TRM-001: Multi-Tree Management"]:::req
    CAT_TRM --> REQ_TRM_002["REQ-TRM-002: Two-Step Safe Deletion"]:::req
    CAT_TRM --> REQ_TRM_003["REQ-TRM-003: Empty State & Fallback"]:::req
    CAT_TRM --> REQ_TRM_004["REQ-TRM-004: App Updates & User Guide"]:::req
    CAT_TRM --> REQ_TRM_005["REQ-TRM-005: Storage Path & Peer Sync"]:::req
    CAT_TRM --> REQ_TRM_006["REQ-TRM-006: Tree Backups & Recovery"]:::req

    CAT_DAT --> REQ_DAT_001["REQ-DAT-001: Person Entry & XREF Gen"]:::req
    CAT_DAT --> REQ_DAT_002["REQ-DAT-002: Batch Editing & Validation"]:::req
    CAT_DAT --> REQ_DAT_003["REQ-DAT-003: Parent-Child & Cycle Check"]:::req
    CAT_DAT --> REQ_DAT_004["REQ-DAT-004: Marriage & Partnership Lifecycle"]:::req
    CAT_DAT --> REQ_DAT_005["REQ-DAT-005: Audit Fields (CHAN / UID)"]:::req
    CAT_DAT --> REQ_DAT_006["REQ-DAT-006: Single & Branch Deletion w/ Backup"]:::req
    CAT_DAT --> REQ_DAT_007["REQ-DAT-007: Selective Person Merge"]:::req
    CAT_DAT --> REQ_DAT_008["REQ-DAT-008: Date Normalization & Formatting"]:::req

    CAT_ALG --> REQ_ALG_001["REQ-ALG-001: Multi-Proband & Central Branches"]:::req
    CAT_ALG --> REQ_ALG_002["REQ-ALG-002: Henry Code Calculation"]:::req
    CAT_ALG --> REQ_ALG_003["REQ-ALG-003: Shortest Relationship Path (A*)"]:::req

    CAT_UI --> REQ_UI_001["REQ-UI-001: Interactive Data Table"]:::req
    CAT_UI --> REQ_UI_002["REQ-UI-002: Infinite-Canvas Family Tree"]:::req
    CAT_UI --> REQ_UI_003["REQ-UI-003: Detail Drawer & Inspector"]:::req
    CAT_UI --> REQ_UI_004["REQ-UI-004: Free Quick Query"]:::req
    CAT_UI --> REQ_UI_005["REQ-UI-005: Internationalization (DE/EN/FR/PT)"]:::req
    CAT_UI --> REQ_UI_006["REQ-UI-006: Statistics & Analytics View"]:::req

    CAT_DSG --> REQ_DSG_001["REQ-DSG-001: Automatic Pedigree Layout"]:::req
    CAT_DSG --> REQ_DSG_002["REQ-DSG-002: Orthogonal Routing & Bridges"]:::req
    CAT_DSG --> REQ_DSG_003["REQ-DSG-003: Person Card Customization"]:::req
    CAT_DSG --> REQ_DSG_004["REQ-DSG-004: Background & Media Persistence"]:::req
    CAT_DSG --> REQ_DSG_005["REQ-DSG-005: Document Persistence & Undo/Redo"]:::req
    CAT_DSG --> REQ_DSG_006["REQ-DSG-006: Hierarchical Master/Subtree Layouts"]:::req
    CAT_DSG --> REQ_DSG_007["REQ-DSG-007: Encrypted Project Export/Import"]:::req
    CAT_DSG --> REQ_DSG_008["REQ-DSG-008: Zero-PII AI Layout Exchange (.lgai.json)"]:::req
    CAT_DSG --> REQ_DSG_009["REQ-DSG-009: Strictly Local Direct AI Execution (127.0.0.1)"]:::req
    CAT_DSG --> REQ_DSG_010["REQ-DSG-010: Poster Board Composer (Detached Stem Panels & QR Anchors)"]:::req

    CAT_IMP --> REQ_IMP_001["REQ-IMP-001: Atomic GEDCOM Full Import"]:::req
    CAT_IMP --> REQ_IMP_002["REQ-IMP-002: GEDCOM Staging & Matching"]:::req
    CAT_IMP --> REQ_IMP_003["REQ-IMP-003: Differential 3-Way Merge"]:::req

    CAT_EXP --> REQ_EXP_001["REQ-EXP-001: Scoped GEDCOM Export"]:::req
    CAT_EXP --> REQ_EXP_002["REQ-EXP-002: Structured CSV Export"]:::req
    CAT_EXP --> REQ_EXP_003["REQ-EXP-003: Legacy HTML Chronicle (Removed)"]:::req
    CAT_EXP --> REQ_EXP_004["REQ-EXP-004: High-Res Image/Vector Export"]:::req
    CAT_EXP --> REQ_EXP_005["REQ-EXP-005: 2+1 LaTeX Chronicle & Book Sync"]:::req
    CAT_EXP --> REQ_EXP_006["REQ-EXP-006: Zero-Knowledge PWA Sharing (.lgview & Web ZIP)"]:::req
    CAT_EXP --> REQ_EXP_008["REQ-EXP-008: Offline Browser-Kiosk, .lgpatch Tickets & Staging Importer"]:::req

    CAT_RES --> REQ_RES_001["REQ-RES-001: Rule-Based Gap Detection"]:::req
    CAT_RES --> REQ_RES_002["REQ-RES-002: Contextual Research Links"]:::req
    CAT_RES --> REQ_RES_003["REQ-RES-003: Priority Scoring & Task State"]:::req
    CAT_RES --> REQ_RES_004["REQ-RES-004: Configurable Portals & Dossiers"]:::req
    CAT_RES --> REQ_RES_005["REQ-RES-005: Isolated Branch (Island) Finder"]:::req
```

---

## 2. Functional Requirements by Domain

### 2.1 Family Tree & Workspace Management (TRM)

#### REQ-TRM-001: Multi-Tree Management & Switching
- **Title & Summary:** Management of completely isolated family trees with seamless runtime switching.
- **Business Value:** Enables genealogists to work on different family lines or research snapshots in parallel without mixing datasets.
- **Acceptance Criteria & Business Rules:**
  1. All family trees must be stored as independent `.db` files in the configured application data directory.
  2. The UI must present a selection list of all available family trees.
  3. When switching, creating, or importing the active tree, the SQLite connection pool in the backend must switch transparently without restarting the desktop application and persist the selected tree as `last_active_tree` in `storage_config.json`.
  4. On application restart, the previously active family tree (`last_active_tree`) must automatically be reopened whenever it exists in the active storage directory (falling back to the lexicographically first tree only if no prior selection exists or the tree was removed).
  5. After switching, all frontend state (person list, probands, filters, history) must reload synchronously.
- **Technical Specification:** See [SPEC-TRM-001 in SPEC.md](./SPEC.md#spec-trm-001---req-trm-001)

#### REQ-TRM-002: Two-Step Safe Deletion with File-Lock Protection
- **Title & Summary:** Physical, residue-free deletion of a family tree with two-step confirmation and OS file-lock release.
- **Business Value:** Prevents catastrophic data loss from accidental clicks and guarantees clean file removal on Windows.
- **Acceptance Criteria & Business Rules:**
  1. Deletion requires two consecutive modal confirmation steps.
  2. In the dialog, the "Cancel" button must be visually prioritized and receive default keyboard focus (autofocus).
  3. Before deletion, the active SQLite connection must be flushed (`wal_checkpoint(TRUNCATE)`), closed, and swapped to an in-memory instance to release Windows file locks (`ERROR_SHARING_VIOLATION`).
  4. All associated file artifacts (`.db`, `.db-wal`, `.db-shm`, `.db-journal`, `.sqlite*`) must be physically removed; if locked, a retry loop with backoff applies.
  5. Other family trees must never be touched under any circumstances.
- **Technical Specification:** See [SPEC-TRM-002 in SPEC.md](./SPEC.md#spec-trm-002---req-trm-002)

#### REQ-TRM-003: Automatic Fallback & Empty State Handling
- **Title & Summary:** State handling when deleting the last active family tree and auto-creating a tree upon GEDCOM import.
- **Business Value:** Protects application stability against null-reference states and guides users smoothly through creating a new project.
- **Acceptance Criteria & Business Rules:**
  1. If additional trees remain after deletion, the lexicographically next tree is opened automatically.
  2. If the deleted tree was the last one, the application enters a consistent empty state: `activeTree = ''`, deletion controls disabled, guidance banners displayed.
  3. When importing a GEDCOM file in the empty state, a new family tree based on the file name must be created automatically.
- **Technical Specification:** See [SPEC-TRM-003 in SPEC.md](./SPEC.md#spec-trm-003---req-trm-003)

#### REQ-TRM-004: Application Updates, Version Checks & Multilingual User Guide
- **Title & Summary:** Integrated check for new software versions on startup, manual update check in Settings with confirmation dialog, and an integrated multilingual User Guide window.
- **Business Value:** Ensures users stay informed about improvements, bug fixes, and new genealogical tools, can install signed updates via one-click confirmation, and can always access localized documentation offline.
- **Acceptance Criteria & Business Rules:**
  1. On desktop startup, background connectivity must be probed via a low-level TCP ping.
  2. Only when online is the update endpoint (GitHub Releases / Tauri Updater) queried. When offline, the app runs silently without blocking error dialogs.
  3. In Settings (`⚙️ Settings` → `ℹ️ About LineageGraph`) and in the top header bar, the user can open the multilingual User Guide (`docs/user-guide/USER_GUIDE.<locale>.md`, at least `de` and `en`) in the built-in guide window (`UserGuideWindow.vue`), manually check for updates, and view app metadata (logo, developer & contact, version, tech stack, proprietary license in `license.txt`, 100% local storage) as well as third-party licenses (`THIRD_PARTY_LICENSES.txt`). Upon opening, the guide starts in `currentAppLocale` with English (`en`) as fallback; a non-persistent language switcher is available inside the guide window toolbar.
  4. When a newer version is found (either at startup or manually), a confirmation dialog displays the version number, optional release notes, and actions to install immediately (`✨ Update Now`) or defer (`Remind Me Later`).
  5. Only after explicit user confirmation is the installer downloaded and launched. After upgrading, a "What's New" dialog (`WhatsNewModal.vue`) can present XSS-sanitized Markdown release notes via `releaseNotes.ts`.
- **Technical Specification:** See [SPEC-TRM-004 in SPEC.md](./SPEC.md#spec-trm-004---req-trm-004)

#### REQ-TRM-005: Configurable Storage Location & Peer Synchronization
- **Title & Summary:** Relocation of the database directory (e.g., to a mapped network drive, UNC share, or cloud-sync folder) including pre-inspection, automatic network detection, and multi-user peer polling.
- **Business Value:** Enables collaborative work on shared family tree folders or local networks with transparent visibility of active sessions and automatic reloads on external changes.
- **Acceptance Criteria & Business Rules:**
  1. Users can inspect the target directory in Settings (`⚙️ Settings` → `Storage & Data`) via `inspect_storage_directory` before switching (`change_storage_directory`) with transfer modes (`move`, `copy`, `switch`).
  2. If the configured custom path is unreachable, the app safely falls back to the local default directory and surfaces `is_fallback_active` and `storage_warning`.
  3. Via `poll_storage_sync_state`, external changes to trees (`genealogy_fingerprint`) and design documents (`design_doc_timestamps`) as well as active peer sessions (with configurable display name) are detected; sessions deregister cleanly on exit via `close_peer_session`.
  4. On mapped network drives and UNC paths (`is_network_path`), SQLite automatically switches to Rollback Journal mode (`PRAGMA journal_mode = DELETE`) for safe SMB operation.
- **Technical Specification:** See [SPEC-TRM-005 in SPEC.md](./SPEC.md#spec-trm-005---req-trm-005)

#### REQ-TRM-006: Local Tree Backups & Full Database Archive
- **Title & Summary:** Creating, listing, restoring, and deleting snapshots of individual family trees, plus exporting a combined backup of all databases.
- **Business Value:** Gives end users direct, self-service data protection and point-in-time recovery without manually manipulating SQLite files on disk.
- **Acceptance Criteria & Business Rules:**
  1. Manual backups of the active tree can be created (`create_tree_backup`), listed (`list_tree_backups`), restored (`restore_tree_backup`), and deleted (`delete_tree_backup`) at any time.
  2. When restoring a backup, the active SQLite connection is safely closed, the file is restored, and frontend state is reloaded.
  3. `backup_all_databases` copies all tree databases in the current storage directory into a chosen destination folder.
- **Technical Specification:** See [SPEC-TRM-006 in SPEC.md](./SPEC.md#spec-trm-006---req-trm-006)

---

### 2.2 Person & Relationship Master Data (DAT)

#### REQ-DAT-001: Person Entry & Incremental XREF Generation
- **Title & Summary:** Creation of individuals (standalone or linked) with automatic assignment of unique GEDCOM-compliant XREF identifiers.
- **Business Value:** Guarantees consistent normalization and GEDCOM compatibility without manual ID collision checks.
- **Acceptance Criteria & Business Rules:**
  1. Supports creation as an independent person, child of a couple, parent, spouse, or **unmarried partner** (`1 NO MARR` in GEDCOM 7.0) of an existing person.
  2. The backend determines the next available numeric ID in `@I<Nr>@` format (e.g., `I1`, `I245`).
  3. Captures given name, surname, sex (`M`, `F`, `X` for Other/Non-binary, `U`), birth date, birth place, death date, and death place.
- **Technical Specification:** See [SPEC-DAT-001 in SPEC.md](./SPEC.md#spec-dat-001---req-dat-001)

#### REQ-DAT-002: Tabular Batch Editing & Validation Engine
- **Title & Summary:** Direct inline editing of person records in Table View with validation checks and atomic persistence.
- **Business Value:** Enables rapid bulk corrections and data entry across large genealogical datasets with immediate error feedback.
- **Acceptance Criteria & Business Rules:**
  1. Modified cells are buffered as a working draft in the frontend; rows flagged as write-protected (`RESN: LOCKED`) block inline edits until temporarily unlocked in the details drawer.
  2. IDs must strictly match valid GEDCOM XREFs (regex: `^@?[A-Za-z0-9_:-]+@?$`).
  3. When an ID changes, all relational foreign keys (`families`, `parent_child`, `events`, `person_names`, `associations`, `external_ids`, `root_ancestors`, `lineage_branches`, `proband_henry_codes`, `design_*`) are renamed in a consistent cascade.
  4. All edits are persisted atomically within a single database transaction; alternate names (`person_names`) can additionally be added or edited inline via the `alt_names` column popover.
- **Technical Specification:** See [SPEC-DAT-002 in SPEC.md](./SPEC.md#spec-dat-002---req-dat-002)

#### REQ-DAT-003: Parent-Child Linking with Cycle & Recursion Detection
- **Title & Summary:** Assigning and modifying father and mother links with pre-save validation against genealogical loops.
- **Business Value:** Protects database integrity against biologically and logically impossible cycles (e.g., a person becoming their own grandparent).
- **Acceptance Criteria & Business Rules:**
  1. Before saving, a graph traversal checks whether the child already appears in the proposed parent's ancestry.
  2. Self-references (`child == parent`) are rejected immediately.
  3. If a recursion is detected, the operation aborts with an error message and the database remains unchanged.
  4. Parent-child rows (`parent_child`) preserve GEDCOM 7.0 pedigree linkage (`pedigree`: `BIRTH`, `ADOPTED`, `FOSTER`, `SEALING`, `OTHER` + `pedigree_phrase`) and certainty status (`status`: `CHALLENGED`, `DISPROVEN`, `PROVEN`).
  5. After successful modification, Henry codes for all active probands are recalculated automatically.
- **Technical Specification:** See [SPEC-DAT-003 in SPEC.md](./SPEC.md#spec-dat-003---req-dat-003)

#### REQ-DAT-004: Partnership & Marriage Data Management
- **Title & Summary:** Linking, editing, and dissolving marriages and **unmarried partnerships** (`NO MARR`, symbol `⚯`) including marriage place/type, divorce status, separation status/date, and privacy restriction.
- **Business Value:** Complete, GEDCOM 7.0-compliant representation of married and unmarried family structures across multiple generations and branches.
- **Acceptance Criteria & Business Rules:**
  1. Partnerships can be created or toggled between **Marriage** (symbol `⚭`, with `marriage_date`, `marriage_place`, `marriage_type`, `divorce_date`, `is_divorced` / `⚮`) and **Unmarried partnership** (symbol `⚯`, GEDCOM 7.0 `1 NO MARR`, `is_unmarried`, with `is_separated` and `separation_date`), plus optional family `restriction`.
  2. Switching between unmarried and married automatically clears incompatible fields (marriage/divorce vs. separation) on save while preserving all linked children.
  3. Partners can be linked interactively, creating a new family record; unlinking (`unlink_family`) removes the partnership while preserving both individuals.
  4. Children can be added to or removed from a family directly.
- **Technical Specification:** See [SPEC-DAT-004 in SPEC.md](./SPEC.md#spec-dat-004---req-dat-004)

#### REQ-DAT-005: Audit & Revision Fields (GEDCOM CHAN / UID)
- **Title & Summary:** Automatic maintenance of modification timestamps (`CHAN`), unique identifiers (`UID`/`_UID`), privacy/write-protection flags (`RESN`), and structured GEDCOM 7.0 master records (`person_names`, `events`, `associations`, `external_ids`).
- **Business Value:** Audit traceability, data protection against accidental edits, and lossless GEDCOM 7.0 round-tripping.
- **Acceptance Criteria & Business Rules:**
  1. When creating a person without a UID, a UUID v4 is automatically persisted in `individuals.uid` and `_UID`.
  2. Every modification updates the `CHAN` tag with current date and time in `DD MMM YYYY / HH:MM:SS` format.
  3. Privacy & Write Protection (`RESN`: `LOCKED`, `CONFIDENTIAL`, `PRIVACY`) can be managed per person (`update_person_restriction`), protecting `LOCKED` records from accidental edits in table, drawer, and GEDCOM merge until explicitly unlocked for the session.
  4. Structured GEDCOM 7.0 entities — alternate names (`person_names`: `MAIDEN`, `MARRIED`, `BIRTH`, `AKA`, `PROFESSIONAL`, `IMMIGRANT`, `OTHER + PHRASE`, `NICK`, `SPFX`), typed events/facts/negative assertions (`events` with `event_kind`: `event` | `attribute` | `non_event` e.g. `NO MARR`/`NO CHIL`, `sort_date`, `date_time`, `place_lat`/`place_lng`, `cause`, `age`, `agency`, `restriction`), associations (`associations`: `ASSO` + `ROLE`), and external IDs (`external_ids`: `EXID`/`REFN`) — are persisted relationally with full CRUD support.
- **Technical Specification:** See [SPEC-DAT-005 in SPEC.md](./SPEC.md#spec-dat-005---req-dat-005)

#### REQ-DAT-006: Single & Branch Deletion with Automatic Backup
- **Title & Summary:** Complete deletion of individual persons or entire isolated family branches from the database including automatic `.bak` snapshot creation and relational cascade cleanup.
- **Business Value:** Safe removal of erroneous or irrelevant datasets without risk of data loss or orphaned family/relationship fragments.
- **Acceptance Criteria & Business Rules:**
  1. Before executing any deletion, a backup snapshot of the active `.db` file (`<treename>_<action>_<timestamp>.db.bak`) must be created automatically in the database directory.
  2. Cascading cleanup of all dependent records: `parent_child`, `families`, `events`, `person_names`, `associations`, `external_ids`, `research_tasks`, `root_ancestors`, `lineage_branches`, and `proband_henry_codes`.
  3. Families left without partners or children after removal are deleted automatically.
  4. The UI enforces a 2-step confirmation dialog with default focus on Cancel.
- **Technical Specification:** See [SPEC-DAT-006 in SPEC.md](./SPEC.md#spec-dat-006---req-dat-006)

#### REQ-DAT-007: Selective Person Merge with Conflict Resolution
- **Title & Summary:** Interactive consolidation of two person records (target and source) via a comparison modal with field-level attribute selection, parent/spouse resolution, and automatic revision note.
- **Business Value:** Deduplication and consolidation of isolated fragments into the main tree with full control over diverging fields.
- **Acceptance Criteria & Business Rules:**
  1. The UI provides a two-column comparison between Target (retained) and Source (dissolved) with a role-swap control (`⇄`).
  2. Selective adoption via radio pills for given name, surname, sex, birth date/place, and death date/place.
  3. Configurable parent adoption (`target`, `source`, `none`) and resolution of shared spouses (`merge` vs. `keep_separate`).
  4. Checklist selection of events (`events`) to transfer and automatic generation of a revision note documenting the source ID and discarded values.
  5. Atomic transaction with automatic `.bak` backup and Henry code recalculation.
- **Technical Specification:** See [SPEC-DAT-007 in SPEC.md](./SPEC.md#spec-dat-007---req-dat-007)

#### REQ-DAT-008: Multilingual Date Normalization & Configurable Formatting
- **Title & Summary:** Tolerant date entry and multilingual parsing across frontend and backend, canonical storage in GEDCOM 5.5.1 / 7.0 format (including `PHRASE`), and user-configurable display formatting.
- **Business Value:** Prevents inconsistent date strings across international users, ensures full GEDCOM compliance on import/export, and lets each user pick their preferred display format.
- **Acceptance Criteria & Business Rules:**
  1. Inputs in date fields (`DateInput.vue`) accept localized month names (DE, EN, FR, PT), numeric formats (`DD.MM.YYYY`, `YYYY-MM-DD`, `DD/MM/YYYY`, `MM/DD/YYYY`), and GEDCOM qualifiers (`ABT`, `CAL`, `EST`, `BEF`, `AFT`, `BET ... AND ...`, `FROM ... TO ...`, `INT`, parenthesized phrases).
  2. On blur as well as during GEDCOM import/export and database writes, valid date expressions normalize to canonical GEDCOM format (uppercase 3-letter English months, e.g., `14 NOV 2026`) via `gedcom_date.rs` and `useDateFormat.ts`.
  3. In Settings, users can choose between locale-adaptive (`locale`) and explicit formats (`dd.mm.yyyy`, `yyyy-mm-dd`, `dd/mm/yyyy`, `mm/dd/yyyy`, `dd_mmm_yyyy`, `gedcom`).
- **Technical Specification:** See [SPEC-DAT-008 in SPEC.md](./SPEC.md#spec-dat-008---req-dat-008)

---

### 2.3 Genealogical Calculations & Algorithms (ALG)

#### REQ-ALG-001: Multi-Proband Management (Multi-Root) & Central Branches
- **Title & Summary:** Parallel definition of multiple root ancestors (probands) with custom starting codes and metadata, plus central management of named, hierarchical **Branches & Sub-Branches** (`lineage_branches`).
- **Business Value:** Enables simultaneous analysis of multiple family lines within a single tree and consistent naming, color-coding, and short codes for branches across all views and exports.
- **Acceptance Criteria & Business Rules:**
  1. Any number of persons can be declared as root ancestors in `root_ancestors`, each with a `starting_code` and optional main-branch metadata (`name`, `short_code`, `color`, `notes`).
  2. Any number of named branches/sub-branches per root ancestor can be maintained in `lineage_branches` (`root_person_id`, `anchor_person_id`, `name`, `short_code`, `color`, `notes`), enforced by `UNIQUE(root_person_id, anchor_person_id)`.
  3. Hierarchy and lineage resolution run centrally via `resolveLineageBranchIndex` (`src/domain/lineage/branchHierarchy.ts`) according to the active lineage policy (`patrilinear` / `matrilinear` / `oldest_branch`), inheriting branch membership down to descendants until a deeper sub-branch is reached.
  4. The UI renders probands as switchable tabs in the top navigation bar and cascades person renames, merges, and deletions consistently across `root_ancestors` and `lineage_branches`.
- **Technical Specification:** See [SPEC-ALG-001 in SPEC.md](./SPEC.md#spec-alg-001---req-alg-001)

#### REQ-ALG-002: Chronological & Patrilinear/Matrilinear Henry Code Calculation
- **Title & Summary:** Automatic assignment of Henry codes along the descent line with cycle protection and chronological sibling sorting.
- **Business Value:** Standardized genealogical ordering for unambiguous hierarchical identification of every descendant relative to the root ancestor.
- **Acceptance Criteria & Business Rules:**
  1. Default patrilinear inheritance via the father (`husband_id`).
  2. Matrilinear fallback via the mother (`wife_id`) if the father is absent from the tree or the proband is female.
  3. Siblings within a family are sorted chronologically by birth date (year, month, day) before assigning code suffixes.
  4. Code suffixes: children 1–9 receive `1`–`9`, child 10 receives `A`, child 11 `B` through child 20 `K`; from 21 onward `X<Nr>`.
  5. Previously visited persons are never traversed again (strict cycle guard).
- **Technical Specification:** See [SPEC-ALG-002 in SPEC.md](./SPEC.md#spec-alg-002---req-alg-002)

#### REQ-ALG-003: Shortest Relationship Path (A* & BFS Graph Search)
- **Title & Summary:** Calculation and visualization of the shortest kinship path between any two individuals in the family tree.
- **Business Value:** Provides immediate proof of how any two people are related by blood or marriage.
- **Acceptance Criteria & Business Rules:**
  1. Graph traversal across parent, child, and optional spouse edges.
  2. Backend: A* algorithm via `petgraph` for deterministic shortest-path computation.
  3. Frontend: Breadth-first search with interactive click navigation and color highlighting in the canvas tree.
- **Technical Specification:** See [SPEC-ALG-003 in SPEC.md](./SPEC.md#spec-alg-003---req-alg-003)

---

### 2.4 User Interface & Views (UI)

#### REQ-UI-001: Interactive Data Table with Sorting & Multi-Filters
- **Title & Summary:** High-performance full-viewport table view with global quick search, column text and popover date filtering, central branch filter/column, sorting, and a direct 2-column attribute matrix in Settings.
- **Business Value:** Fast discovery, comparison, and selection across large datasets (> 10,000 records) with maximum horizontal and vertical space efficiency.
- **Acceptance Criteria & Business Rules:**
  1. Columns for ID, surname, given name, alt. names/nickname (`alt_names` with interactive inline popover editor), sex (`M`/`F`/`X`/`U`), birth date/place, death date/place, restriction (`RESN`), events count (`events_count`), branch (`branch`), Henry code, and generation inside a `100vh` desktop shell with sticky header, viewport-aware global tooltips (`GlobalTooltip.vue`), and pinned pagination bar.
  2. Global quick search (`tableQuickSearch`), optional branch filter (including *Include sub-branches* and *Pre-branch only*) when a proband is active, a multi-select popover filter for `generation` (with per-generation person counts, Select All / None, and automatic reset on proband switch), and a reset-all-filters button; date filters (exact, before, after, between) are encapsulated in compact header popovers.
  3. Settings controls visibility and order via a 2-column matrix (`In Table` | `In Details` | `Order`) supporting both direct Drag & Drop row reordering and step-wise `▲`/`▼` buttons; additionally, columns can be reordered directly in the table by dragging column headers, immediately updating the Settings order and local configuration.
  4. Clicking a column header cycles through ascending, descending, and default sort order (including the Branch column with color dot and short code).
- **Technical Specification:** See [SPEC-UI-001 in SPEC.md](./SPEC.md#spec-ui-001---req-ui-001)

#### REQ-UI-002: Infinite-Canvas Family Tree Visualization
- **Title & Summary:** Interactive graphical family tree with smooth zoom, panning, branch quick-jump, and collapsible side-branch clusters.
- **Business Value:** Intuitive visual exploration from ancestors to descendants with immediate orientation across defined family branches.
- **Acceptance Criteria & Business Rules:**
  1. Smooth zoom range from 20% to 250% via mouse wheel or floating toolbar controls.
  2. Side branches (spouses, parents) can be expanded and collapsed.
  3. Controls to load parents at the tree root, recenter on the root ancestor, and jump directly to central branches (`🌿 Jump to Branch…`).
  4. Branch anchor nodes display a colored badge (`short_code || name` with hierarchy tooltip); descendants inside a branch receive a subtle colored left accent strip (`branch.color`).
  5. Distinct GEDCOM 7.0 visual indicators on `TreeNode` cards: `sex-x-card` styling for `X`, `pedi-non-birth-card` styling for non-birth pedigrees (`ADOPTED`/`FOSTER`/etc.), `RESN` indicators (`🔐`/`🔒`), alternate-name summary, unmarried partnerships (`⚯` with dashed/dotted connectors and separation text), and viewport-aware `GlobalTooltip` hints.
- **Technical Specification:** See [SPEC-UI-002 in SPEC.md](./SPEC.md#spec-ui-002---req-ui-002)

#### REQ-UI-003: Slide-Over Detail Drawer & Kinship Inspector
- **Title & Summary:** Collapsible 3-tab right-hand inspector sidebar (**Overview**, **Timeline**, **Assoc. & Notes**) exclusively in Table and Tree views showing all attributes, alternate names, privacy/write protection (`RESN`), parents (`PEDI`/`STAT`), marriages & unmarried partnerships, children, branch management, structured events/facts/negative assertions (`NO`), associations (`ASSO`), external IDs (`EXID`/`REFN`), sanitized HTML notes, and raw GEDCOM data.
- **Business Value:** Rapid access to complete GEDCOM 7.0 genealogical context and branch assignment for a selected person without leaving the active view and with zero wasted space when collapsed (`0px` width).
- **Acceptance Criteria & Business Rules:**
  1. Rendered exclusively in Table and Family Tree views (not in Design Studio or Export), consuming `0px` when collapsed or with no selection.
  2. Organized into three tabs (`PersonDetailsDrawer.vue` + `PersonGedcom7Tabs.vue`): **Overview** (core vitals, Sex `X`, Other Names `person_names`, `RESN` write-protection banner with temporary per-session unlock, Parents, Marriages & Unmarried Partnerships, Children, Central Branches), **Timeline** (chronological events, facts/attributes, and `NO` negative assertions), and **Assoc. & Notes** (linked/unlinked `ASSO` + `ROLE` entries, `EXID`/`REFN` external IDs, and XSS-safe GEDCOM 7.0 `MIME text/html` notes via `sanitizeGedcomHtml.ts`).
  3. Quick jump (`@jump-to`) when clicking relatives (parents, partners, children, associated persons) or inherited/defined branch anchors in read mode.
  4. Direct central branch management in the drawer: for the active root ancestor, the selected person can be defined, edited (name, short code, color, notes), or removed as a branch/sub-branch.
  5. Edit mode provides searchable pickers (`.searchable-picker`) for father, mother, partners (Marriage vs. Unmarried), and children, plus **a single central save button** (`Save All Changes`) in the pinned footer persisting vital data, parents, and partnerships atomically.
- **Technical Specification:** See [SPEC-UI-003 in SPEC.md](./SPEC.md#spec-ui-003---req-ui-003)

#### REQ-UI-004: Free Quick Query Modal
- **Title & Summary:** Keyboard-friendly quick search dialog for combined queries across surname, given name, birth data, and ID.
- **Business Value:** Instant navigation to any searched person in the tree.
- **Acceptance Criteria & Business Rules:**
  1. Live filtering as the user types.
  2. Clicking a search hit selects the person and centers the visualization.
- **Technical Specification:** See [SPEC-UI-004 in SPEC.md](./SPEC.md#spec-ui-004---req-ui-004)

#### REQ-UI-005: Full Internationalization (DE / EN / FR / PT)
- **Title & Summary:** Runtime-switchable localization for German, English, French, and Portuguese across all UI elements, date displays, exports, user guide, and error messages.
- **Business Value:** Accessibility for international researchers and family members across German, English, French, and Portuguese speaking regions.
- **Acceptance Criteria & Business Rules:**
  1. Central locale registry (`src/locales/registry.ts`) supporting `de`, `en`, `fr`, and `pt` with BCP-47 tags and LaTeX babel mappings.
  2. Switchable in Settings or via `LanguageSelector` with immediate effect without reload and persistence in `localStorage`.
  3. Complete translation of all labels, dialogs, badges, and tooltips (rendered consistently via the global viewport-aware `GlobalTooltip.vue` component on `data-tooltip` elements across views and D3 charts) with automated build-time key parity verification (`npm run check:locales`).
  4. Multilingual in-app User Guide (`docs/user-guide/USER_GUIDE.de.md`, `USER_GUIDE.en.md`, optionally additional locales) automatically opening in `currentAppLocale` with English (`en`) fallback for untranslated locales, a non-persistent language switcher in the guide toolbar, and build-time consistency verification (`npm run check:guide`).
- **Technical Specification:** See [SPEC-UI-005 in SPEC.md](./SPEC.md#spec-ui-005---req-ui-005)

#### REQ-UI-006: Genealogical Statistics & Analytics View
- **Title & Summary:** Interactive 5-tab analytics view with D3.js visualizations for demographics (including Living Relatives Over Time), family structures, names & places, data quality & implex analysis, and advanced visual analytics.
- **Business Value:** Gives genealogists quantitative insights into life expectancy, simultaneous living contemporaries across history, family sizes, migration/name/place distributions, and data completeness with direct drilldown to affected individuals.
- **Acceptance Criteria & Business Rules:**
  1. Global filter bar by proband (`probandId`), optional branch (`branchId` including *Include sub-branches* and *Pre-branch only*), sex (`all` / `M` / `F` / `X`), period (`yearFrom` / `yearTo`), exact dates (`onlyExactDates`), and family grouping (`couple` / `person`).
  2. Five structured tabs: **Demographics** (`DemographicsTab.vue`, including **Living Relatives Over Time** via `D3LivingTimelineChart.vue` with configurable sampling step `1`/`5`/`10` yrs, **Strict** vs. **Estimated** mode using century adult lifespan averages, event brackets, GEDCOM `BEF`/`AFT`/`BET` bounds, and `< 100 yrs` assumed-alive heuristic, stacking by **Total** [Verified/Estimated], **Sex**, **Age** [`<15` / `15–64` / `65+`], or **Branch**, optional **Focus Person** contemporaries filter across kinship degrees `1–5` with optional `incl. spouses`, and KPI cards for Peak/Verified/Estimated/Excluded/Contemporaries), **Families** (`FamiliesTab.vue`), **Names & Places** (`NamesPlacesTab.vue`), **Quality & Structure** (`QualityStructureTab.vue`, including pedigree collapse/implex analysis and a **Branch Comparison Table** showing direct vs. total counts, completeness, and average lifespan per branch), and **Visual Analytics** (`VisualizationsTab.vue` with 8 interactive D3 charts: Sunburst, Seasonality Polar Rose, Lifespan Heatmap, Name & Place Streamgraph, Migration & Occupation Sankey, Marriage Alliances Chord, Hierarchical Circle Packing, and Family Cluster Force Network, linked via contextual cross-links from the other tabs).
  3. Interactive D3 charts (`D3BarChart`, `D3GroupedBarChart`, `D3LineChart`, `D3LivingTimelineChart`, and the 8 `VisualizationsTab` charts) and branch comparison rows support click drilldown into a person list (including age and estimation context for Living Relatives) with direct jumps to the details drawer or data table.
- **Technical Specification:** See [SPEC-UI-006 in SPEC.md](./SPEC.md#spec-ui-006---req-ui-006)

---

### 2.5 Family Tree Design Studio (DSG)

#### REQ-DSG-001: Automatic Hierarchical Pedigree Layout & Growth Direction
- **Title & Summary:** Calculation of aesthetic, collision-free contour layouts with configurable growth direction (`bottom_up` / `top_down`) and lineage policy (`patrilinear` / `matrilinear` / `oldest_branch`).
- **Business Value:** Creation of print-ready family tree charts without tedious manual card placement.
- **Acceptance Criteria & Business Rules:**
  1. Grouping of siblings and spouses in shared horizontal generation bands.
  2. Automatic contour and sub-lane calculation (`contourLayoutEngine.ts`) to eliminate overlaps in dense branches.
  3. Configurable growth direction (`bottom_up` or `top_down`), lineage policy (`patrilinear`, `matrilinear`, `oldest_branch`), and adjustable spacing.
- **Technical Specification:** See [SPEC-DSG-001 in SPEC.md](./SPEC.md#spec-dsg-001---req-dsg-001)

#### REQ-DSG-002: Orthogonal & Organic Edge Routing, Track Assignment & Line Bridges
- **Title & Summary:** Orthogonal (`orthogonal_bus`) or curved (`organic_bezier`) SVG connector routing with track assignment, implex resolution, waypoint adjustments, and optional line bridges.
- **Business Value:** Clear, crossing-minimized traceability of descent lines between parent cards and child groupings in Design Studio and image/vector exports.
- **Acceptance Criteria & Business Rules:**
  1. Connects parent entries with their children or contiguous child groupings via orthogonal bus segments (`orthogonal_bus`) or organic Bezier curves (`organic_bezier`).
  2. In implex cases, exactly one active parent line is routed according to `lineagePolicy` (default: `patrilinear`) or explicit `implexActiveParentId` rules.
  3. **Track Assignment:**
     - Each horizontal segment `C` defines a padded interval `[min(x_start, x_end) - PADDING, max(x_start, x_end) + PADDING]`.
     - Edges in a corridor are sorted descending by horizontal span `abs(x_start - x_end)`.
     - Greedy track assignment prevents horizontal interval overlaps (**Condition A**) and crossings with vertical child drops (**Condition B**). Manual adjustments are persisted as `EdgeWaypointRule`.
  4. Unavoidable intersections between horizontal and vertical segments render as semicircular bridge arcs (`bridgeRadius`) when `enableLineBridges` is enabled.
- **Technical Specification:** See [SPEC-DSG-002 in SPEC.md](./SPEC.md#spec-dsg-002---req-dsg-002)

#### REQ-DSG-003: Fully Configurable Person Cards & Density Profiles
- **Title & Summary:** Detailed customization of card width, density profiles (`detail`, `standard`, `compact_years`, `narrow`), typography, border colors, shadows, and displayed fields with live preview.
- **Business Value:** Visual customization with instant live feedback directly on the chart without cluttering the Design Studio workspace.
- **Acceptance Criteria & Business Rules:**
  1. Separate color configuration for male (`M`), female (`F`), non-binary/other (`X`), and neutral persons; selection among four preset density profiles (`detail`, `standard`, `compact_years`, `narrow`).
  2. Optional display of birth/death dates, lifespan, partner lines (distinguishing marriages `⚭` / divorce `⚮` from unmarried partnerships `⚯`), Henry code, and generation directly from the studio panel with live canvas preview.
  3. Contextual card and group actions are consolidated into a floating HUD above the selected card/group with viewport-aware `GlobalTooltip` hints.
- **Technical Specification:** See [SPEC-DSG-003 in SPEC.md](./SPEC.md#spec-dsg-003---req-dsg-003)

#### REQ-DSG-004: Background Styling & Media Asset Persistence
- **Title & Summary:** Embedding colors, gradients, or family crests/background images with opacity and scaling controls plus dedicated media asset management.
- **Business Value:** High-quality visual presentation for family reunions and chronicles without duplicating large image binaries.
- **Acceptance Criteria & Business Rules:**
  1. Import of local image files (PNG, JPG, SVG).
  2. Persistent, deduplicated binary storage in the SQLite `media_assets` table referenced via `bg_asset_id` on the design document.
  3. Freely adjustable opacity, scaling, and positioning.
- **Technical Specification:** See [SPEC-DSG-004 in SPEC.md](./SPEC.md#spec-dsg-004---req-dsg-004)

#### REQ-DSG-005: Document Persistence (v2), File I/O & Undo/Redo History
- **Title & Summary:** Saving any number of structured design documents (`design_documents` with rule tables) per proband in SQLite, creating new designs, opening/exporting external JSON files, and full undo/redo history.
- **Business Value:** Safe experimentation with visual layouts without data loss, structured rule persistence, and easy file exchange.
- **Acceptance Criteria & Business Rules:**
  1. Saving and loading structured design documents in `design_documents` together with `design_person_rules`, `design_group_rules`, `design_subtree_mounts`, and `design_edge_waypoints` (with legacy compatibility for `design_layouts`).
  2. Creating a new draft ("New Design") with free root ancestor selection and unsaved-changes warning.
  3. Switching root ancestors strictly loads only documents belonging to that root ancestor or generates an initial layout.
  4. Direct opening and exporting of external `.json` design files via native OS file dialogs (`read_design_file`, `save_design_file`).
  5. Undo/Redo stack in `useDesignStudioStore` for rule, position, and style edits.
- **Technical Specification:** See [SPEC-DSG-005 in SPEC.md](./SPEC.md#spec-dsg-005---req-dsg-005)

#### REQ-DSG-006: Hierarchical Master & Subtree Layouts (Subtree Composition)
- **Title & Summary:** Modular, isolated design and storage of descendant subtrees (`document_kind = 'subtree'`) and dynamic embedding into a parent master chart in `inline` or `capsule` display mode.
- **Business Value:** Enables incremental, modular maintenance of large family trees by designing complex branches independently and reusing them consistently inside the master chart.
- **Acceptance Criteria & Business Rules:**
  1. **Subtree Layouts:** Any descendant subtree can be saved and managed as an independent subtree design (`document_kind = 'subtree'`) with its own root anchor (`anchor_person_id`), layout rules, and local background image.
  2. **Master Mounting:** Via `design_subtree_mounts`, a saved subtree can be mounted onto an anchor person in `inline` (fully embedded) or `capsule` (compact summary) mode.
  3. **Dynamic Embedding & Outward Push:** Scene graph composition (`sceneGraphBuilder.ts`, `contourLayoutEngine.ts`) computes mounted subtree geometry and pushes adjacent master branches outward without collisions.
  4. **Local Crests/Backgrounds:** Subtree `bg_asset_id` images render anchored to the mounted subtree region.
  5. **Read-Only Isolation in Master:** Mounted subtree cards are read-only in the master view; clicking "Edit Branch" switches seamlessly into the subtree document.
  6. **Bidirectional Sync with Central Branches (`lineage_branches`):** Central branches can be exported individually or in bulk as subtree documents (preserving branch names), and unregistered subtree anchors can be promoted to central branches. Unmounting a `subtreeMount` removes only the layout link while keeping the central branch definition intact. Anchor and descendant cards display subtle branch color accents.
- **Technical Specification:** See [SPEC-DSG-006 in SPEC.md](./SPEC.md#spec-dsg-006---req-dsg-006)

#### REQ-DSG-007: Encrypted Project Export & Import (.lgproj)
- **Title & Summary:** Password-protected export and import of complete design project bundles (master document, linked subtree documents, embedded media assets, and person references) as encrypted `.lgproj` files.
- **Business Value:** Enables secure exchange of complete styled family tree projects including crests and images over untrusted channels (email, cloud storage).
- **Acceptance Criteria & Business Rules:**
  1. The user supplies a password on export; payloads are encrypted using **AES-256-GCM** with a key derived via **PBKDF2-HMAC-SHA256** (100,000 iterations) and random salt.
  2. Binary files start with the magic header `LGPROJ01` followed by salt, nonce, and ciphertext.
  3. On import (`import_encrypted_project`), the password is verified, decryption is authenticated, and the design bundle (including media assets) is imported atomically into the active tree's database.
- **Technical Specification:** See [SPEC-DSG-007 in SPEC.md](./SPEC.md#spec-dsg-007---req-dsg-007)

#### REQ-DSG-008: Zero-PII AI Layout Exchange & Re-Hydration (.lgai.json)
- **Title & Summary:** Privacy-preserving export of anonymized family tree layout packages (`.lgai.json`, optional anonymized wireframe PNG and SVG, and companion prompt) for external or local AI optimization inside predefined or AI-generated outer shapes (e.g., tree silhouettes), followed by validated local re-hydration with real person data, plus local PNG contour mask vectorization into scalable target zones.
- **Business Value:** Enables high-readability placement of very large family trees (300–1,000+ persons) into custom outer contours with minimal edge crossings without exposing personal data (PII) to external AI services, supports multimodal Vision and image-AI PNG workflows, and preserves full manual post-editing, lossless vector SVG print export, and `.lgproj` sharing.
- **Acceptance Criteria & Business Rules:**
  1. **Strict Zero-PII Default (`zero_pii`):** Exports use an allowlist contract (`lineagegraph-ai-layout-v1`) containing only locally measured card dimensions (optionally rounded to a 4/8 px anti-fingerprinting grid), graph topology, outer target shapes, placement rules, and opaque document-scoped tokens (`n1`, `g1`, `st1`, `z1`, `e1`). No names, dates, places, notes, Henry codes, XREFs, custom group keys, document names, or filenames appear in the output.
  2. **Optional Local Full-Context Mode (`local_full`):** Opt-in mode with an explicit privacy warning for strictly offline local AI pipelines.
  3. **Stable Local Token Vault (`design_ai_token_map`):** Document-scoped pseudonym mappings persist locally in SQLite across iterative export/import passes (with an explicit token-rotation option) and are automatically stripped from `.lgproj` exports so mappings never leave the local database.
  4. **Validated Re-Hydration & Pin Protection:** Before applying an imported `.lgai.json`, LineageGraph runs a dry-run validation reporting document match, card overlaps, outer-shape boundary violations, estimated edge crossings, protected `isPinned` elements, optional AI-supplied background images (`dataUrl` PNG), and newly added persons flagged with `needs_review = true`.
  5. **Undo & Live Edge Fallback:** Applying an AI layout creates an Undo snapshot, writes positions/zones/waypoints/backgrounds into standard Design Studio tables (fully shareable via `.lgproj`), and keeps the built-in edge router active as a live fallback for subsequent manual edits or newly added descendants.
  6. **Modular Building-Block Workflow (Subtree → Master):** Individual branches (subtree documents) can be AI-optimized in isolation; when mounted into a master chart, their local `edgeWaypoints` automatically align via `embeddedContourShiftByDocId`. Exporting or running local AI on the master supports `treatSubtreesAsRigidBlocks` (preserving each embedded subtree's internal card positions and waypoints while allowing AI placement/scaling solely via `solution.subtreePlacements` using `localBox` and `pivot`).
  7. **Bidirectional PNG Exchange & Print Vector Separation:** Exports optionally include a strictly Zero-PII raster wireframe PNG (`.lgai.wireframe.png`, max edge `1400 px`, white background) alongside `.lgai.wireframe.svg`. Imported PNG contour masks (alpha transparency or light/dark silhouettes) are vectorized locally into normalized `[u, v]` polygon target zones, while the Design Studio graphic/print exporter (`generateSceneGraphSvg`) remains strictly lossless vector SVG for large-format posters (e.g., A0).
- **Technical Specification:** See [SPEC-DSG-008 in SPEC.md](./SPEC.md#spec-dsg-008---req-dsg-008)

#### REQ-DSG-009: Strictly Local Direct AI Layout Execution, Hardware Advisor & 1-Click Setup (127.0.0.1)
- **Title & Summary:** Optional direct AI layout assistant inside Design Studio backed strictly by a local **Ollama** loopback instance (`127.0.0.1:11434` default, custom local port configurable), featuring automatic hardware detection, a curated European & US model catalog (excluding Chinese models), 1-click Ollama setup and model management, optional multimodal Vision wireframe PNG input, and an iterative native Rust tree-silhouette optimizer. The decoupled `.lgai.json` workflow (`REQ-DSG-008`) remains completely engine-independent.
- **Business Value:** Allows power users and privacy-conscious genealogists to refine large tree layouts via natural-language prompts directly inside LineageGraph without ever sending data over the internet or LAN and without requiring external Python setup.
- **Acceptance Criteria & Business Rules:**
  1. **Strict Loopback Enforcement:** Every HTTP request in the local AI client is validated against `http://127.0.0.1`, `http://[::1]`, or `http://localhost` (no proxy, no HTTPS/cloud endpoints, no LAN IPs).
  2. **Hardware Detection & Curated EU/US Catalog:** Detects GPU & exact VRAM (DXGI on Windows without 4 GB WMI cap, `nvidia-smi` fallback, Apple Unified Memory on macOS), system RAM, CPU cores, and free disk space at the model directory, grouping curated European (Mistral AI) and US (Google Gemma 4, Microsoft Phi-4) models by family with variant selectors, inline-SVG origin flags (EU/US), and a minimum 2 GB disk-space buffer check.
  3. **Guided Ollama & Model Management:** Detects Ollama natively via `/api/tags` (with Windows PATH + `%LOCALAPPDATA%\Programs\Ollama\ollama.exe` binary resolution so `winget`-installed Ollama works immediately without restarting LineageGraph), dynamically lists all locally installed models with Vision status (`POST /api/show`), supports starting Ollama locally (`ollama serve`), optional winget installation on user confirmation, streaming 1-click pull for curated variants or custom tags (with a non-blocking origin warning for non-EU/US tags), and safe model deletion with inline confirmation (`DELETE /api/delete`).
  4. **Direct Prompt Execution, Vision Wireframe PNG & Auto-Validation:** Unlocks a prompt card in the Design Studio `zones` tab (**✨ Layout & AI**) only when Ollama and a model are ready; for Vision-capable models (detected via the curated catalog or Ollama `POST /api/show`), optionally attaches a strictly validated Zero-PII wireframe PNG (`data:image/png;base64,...`, `<= 6 MB`) with automatic text-only fallback on Vision errors; runs up to 3 iterations of the native Rust contour/tree-silhouette optimizer validated through `design_ai_bridge`, respects `isPinned` elements, and creates an Undo snapshot before applying.
- **Technical Specification:** See [SPEC-DSG-009 in SPEC.md](./SPEC.md#spec-dsg-009---req-dsg-009)

#### REQ-DSG-010: Poster Board Composer ("Tafel-Composer" — Detached Stem Panels, Master Overview Toggle & QR Anchors)
- **Title & Summary:** Extends Design Studio with a multi-stem poster composition mode (`SubtreeDisplayMode = 'detached_panel'`), a toggleable master overview tree (`show_master_root_tree`), independent panel layouts with zero cross-poster edges, optional offline SVG QR anchors (`#rel=<Henry-Code>`), a 1-click Auto-Grid arrangement, and single-file poster export (SVG/PNG/JPG/PDF).
- **Business Value:** Enables genealogists to arrange large trees (~1,800 individuals across multiple branches) on a single printable A0/wall poster with crisp QR anchors linking straight into each branch in the mobile PWA viewer.
- **Acceptance Criteria & Business Rules:**
  1. **`detached_panel` Display Mode:** Branch anchors render simultaneously as compact blue reference capsules in the master overview tree (when visible) AND as independent framed stem panels with zero cross-poster connector lines.
  2. **Master Overview Toggle & Legacy Compatibility:** `show_master_root_tree` persists in SQLite (`design_documents`, default `1`) and `.lgproj` exports; legacy files lacking the field deserialize cleanly to `true`.
  3. **Scoped Identity & Independent Levels:** Cards and groups use scoped keys (`ownerDocumentId::personId`, `subDocumentId::groupKey`), so anchor capsules and detached panel root cards never collide, and each panel computes independent level bands.
  4. **Offline QR Anchors & Auto-Grid:** Optionally renders crisp inline vector SVG QR codes (`#rel=<Henry-Code>`) on panel headers (URL synced with *Share & Mobile*) and arranges all unpinned detached panels into a balanced collision-free multi-column grid with 1 click.
  5. **Unified Poster Export:** SVG/PNG/JPG/PDF exports render detached panel frames, branch accents, headers, and nested scannable vector QR codes cleanly.
- **Technical Specification:** See [SPEC-DSG-010 in SPEC.md](./SPEC.md#spec-dsg-010---req-dsg-010)

---

### 2.6 Import & Differential Data Reconciliation (IMP)

#### REQ-IMP-001: Atomic Full GEDCOM & GEDZIP Import (5.5 – 7.0.x)
- **Title & Summary:** Robust import of full GEDCOM (`.ged`/`.gedcom`) and GEDZIP (`.gdz`) files across versions 5.5, 5.5.1, 5.5EL, 5.5.5, and 7.0.x with transactional replacement of the active tree.
- **Business Value:** Fast migration of existing family trees from third-party genealogy software (e.g., Ahnenblatt, Ancestry, FamilySearch) across legacy and modern GEDCOM standards.
- **Acceptance Criteria & Business Rules:**
  1. Supports GEDCOM 5.5, 5.5.1, 5.5EL (`_LOC`), 5.5.5, and 7.0.x (`INDI`, `FAM`, `CHIL`, `FAMC`/`PEDI`/`STAT`, `FAMS`, `MARR`+`PLAC`/`TYPE`, `DIV`, `NO MARR` / legacy unmarried fallbacks, `NAME`/`TYPE`/`NPFX`/`NICK`/`SPFX`/`NSFX`, `EVEN`/`FACT`/`NO`, `ASSO`/`ROLE`, `EXID`/`REFN`, `RESN`, `SEX X`, `SNOTE`, `PHRASE`, `UID`, `@VOID@`, `CONT`/`CONC`) as well as GEDZIP `.gdz` archives.
  2. Automatically decodes UTF-8 (with/without BOM), UTF-16 LE/BE, Windows-1252/Latin-1, and ANSEL, and rejects GEDCOM 6.0 XML with a clear message.
  3. Clears previous records of the active tree atomically within a single transaction before importing and persists all structured GEDCOM 7.0 entities (`individuals`, `families`, `parent_child`, `events`, `person_names`, `associations`, `external_ids`) plus additional tags in `json_data`.
- **Technical Specification:** See [SPEC-IMP-001 in SPEC.md](./SPEC.md#spec-imp-001---req-imp-001)

#### REQ-IMP-002: Smart GEDCOM Staging & Matching
- **Title & Summary:** Pre-analysis of a GEDCOM file against the existing database without modifying persisted records.
- **Business Value:** Detection of duplicates and differences prior to committing a merge.
- **Acceptance Criteria & Business Rules:**
  1. Computes a match confidence score from XREF equality, name similarity, and birth/death date matching.
  2. Classifies individuals into "Mapped" and "New Persons".
- **Technical Specification:** See [SPEC-IMP-002 in SPEC.md](./SPEC.md#spec-imp-002---req-imp-002)

#### REQ-IMP-003: Differential 3-Way Merge with Conflict Resolution
- **Title & Summary:** Field-by-field comparison and interactive selection of target values (database vs. import file).
- **Business Value:** Targeted maintenance and enrichment of existing records without accidentally overwriting validated research.
- **Acceptance Criteria & Business Rules:**
  1. Visualizes fields as "Identical", "Addition", or "Conflict".
  2. Allows per-field selection between the DB value and the imported value; records marked `RESN: LOCKED` in the database default all fields to DB and are automatically skipped by bulk *"Adopt All Import Values"* actions.
  3. Cascading reconciliation of family and parent-child relationships.
- **Technical Specification:** See [SPEC-IMP-003 in SPEC.md](./SPEC.md#spec-imp-003---req-imp-003)

---

### 2.7 Multi-Format Export & Chronicle Generation (EXP)

#### REQ-EXP-001: Scoped GEDCOM 7.0 & GEDZIP Export
- **Title & Summary:** Export of standard-compliant GEDCOM 7.0 files (`.ged` or `.gdz` GEDZIP archive) with configurable scope (All, Descendants, Ancestors, SpecificList).
- **Business Value:** Modern, lossless data sharing following GEDCOM 7.0 (`UTF-8`, `CONT`, `PHRASE`, `UID`, `SCHMA`) while protecting unrelated branches.
- **Acceptance Criteria & Business Rules:**
  1. Scopes: `All`, `Descendants`, `Ancestors`, `SpecificList`, plus option to include spouses.
  2. Emits strictly GEDCOM 7.0 (`2 VERS 7.0`, no `CHAR`/`FORM`/`CONC`, `PHRASE` subtags for free-text dates, `SCHMA` for extension tags) including all structured entities (`person_names`, `events`/`FACT`/`NO`, `ASSO`/`ROLE`, `EXID`/`REFN`, `RESN`, `PEDI`/`STAT`, `SEX X`, and `1 NO MARR` for unmarried partnerships).
  3. Supports `.ged` text output and `.gdz` GEDZIP archive packaging (`gedcom.ged`).
- **Technical Specification:** See [SPEC-EXP-001 in SPEC.md](./SPEC.md#spec-exp-001---req-exp-001)

#### REQ-EXP-002: Structured CSV Export
- **Title & Summary:** Tabular export with configurable delimiters, optional UTF-8 BOM for Microsoft Excel, and toggleable table/raw preview.
- **Business Value:** Downstream analysis in spreadsheet and statistics tools with instant visual inspection before saving.
- **Acceptance Criteria & Business Rules:**
  1. Configurable delimiters: comma, semicolon, tab.
  2. Optional Byte Order Mark (`\u{FEFF}`) for native UTF-8 detection in Excel.
  3. Full plain-text name resolution for father and mother instead of raw IDs, plus toggle between rendered table preview and `.csv` raw text.
- **Technical Specification:** See [SPEC-EXP-002 in SPEC.md](./SPEC.md#spec-exp-002---req-exp-002)

#### REQ-EXP-003: Self-Contained Interactive HTML Chronicle *(Removed / Superseded)*
- **Status:** **Retired and removed in WP 0.** Superseded by Cross-Platform Zero-Knowledge PWA Sharing (`REQ-EXP-006`).
- **Title & Summary:** The legacy single-file interactive HTML chronicle exporter (`HtmlExportPane.vue`, `htmlExport.ts`, bundled `d3.v7.min.ts`) has been completely removed from the UI, codebase, and locales because local `.html` files are blocked from running JavaScript in iOS Quick Look and lacked encryption/privacy controls. The shared Henry-code tree builder (`ExportPersonInput`, `ExportTreeNode`, `buildInteractiveExportTree`) was extracted into `src/utils/exportTreeBuilder.ts` for reuse by `REQ-EXP-006` and other export panes.
- **Technical Specification:** See [SPEC-EXP-003 in SPEC.md](./SPEC.md#spec-exp-003---req-exp-003)

#### REQ-EXP-004: High-Resolution Image & Vector Tree Export
- **Title & Summary:** Export of the styled Design Studio tree as SVG or high-resolution PNG/JPG.
- **Business Value:** Print-ready artwork for posters and wall charts.
- **Acceptance Criteria & Business Rules:**
  1. Selectable resolution scaling factor (e.g., 1x, 2x) for crisp raster exports.
  2. Vector-based SVG export for lossless editing in vector graphics applications.
- **Technical Specification:** See [SPEC-EXP-004 in SPEC.md](./SPEC.md#spec-exp-004---req-exp-004)

#### REQ-EXP-005: 2+1 LaTeX Family Book, AST Masks & Protected Book Directory Sync
- **Title & Summary:** Modular 2+1 LaTeX book architecture (`export/lineagegraph-format.tex`, `export/stammfolge.tex`, `export/stammbaum/stamm_*.tex`), complemented by a write-protected starter project (`main.tex`), anchor-tracked intro files (`texte/intros/intro_*.tex` with `% lg-anchor:`), AST mask engine (Standard & Expert modes), and persisted book configurations (`latex_book_configs`).
- **Business Value:** Enables continuously updatable family books in professional typesetting (`pdflatex` / `lualatex`): generated code under `export/` can be re-synced safely at any time while `main.tex` and manually authored chapter introductions under `texte/intros/` remain untouched.
- **Acceptance Criteria & Business Rules:**
  1. **2+1 Book Structure (`export/`):**
     - `export/lineagegraph-format.tex`: Conflict-free `\providecommand` macros including documented spacing multipliers (`\lgSepDeeperFactor`, `\lgSepSameFactor`, `\lgSepShallowerFactor`, `\lgSepMarriageFactor`), `stammEinleitung`, `\lgAfterIntroSep`, and `\lgBranchHeading`.
     - `export/stammfolge.tex`: Chapter sequence (optional ancestors chapter, optional branch overview table, conditional intro inclusion via `\lgLoadIntroIfExists{texte/intros/...}`, and flat `\input{export/stammbaum/...}` without nested recursive `\input` chains).
     - `export/stammbaum/stamm_*.tex`: Modular chapter files (`stamm_vorfahren.tex`, `stamm_hauptstamm.tex`, `stamm_<code_slug>.tex`) with generation indentation, genealogical symbols, and person/place index (`\index` / `imakeidx`).
  2. **Intro Files with Stable Person Anchor (`% lg-anchor:`):** Intro files are created as `texte/intros/intro_<branch-name>.tex` (fallback: `intro_<henry>_<name>.tex`) with `% lg-anchor: <person_id>` on the first line. Even if a branch is renamed later, `inspect_latex_book_directory` continues resolving the existing intro file via this anchor; post-intro transitions support `page_break` or `flow`.
  3. **Data Source, Lineage Policy & Branch Slicing:** Choice between **Root Ancestor**, **Design Studio** (adopting subtree splits), or **Other Line**, with lineage policy (`patrilinear`, `matrilinear`, `oldest_branch`), selectable/excludable central branches (`lineage_branches` / `excludedBranchIds`), persisted per proband in `latex_book_configs`.
  4. **AST Mask Engine & Genealogical Name Normalization (Standard & Expert Modes):** `nameNormalization.ts` normalizes primary and alternate names (`person_names`) into canonical birth/maiden anchors, deduplicated married names, `genanntName`/farm names, `SPFX`, and `NICK`. `latexAst.ts` supports variables (`{stamm_kuerzel}`, `{stamm_name}`, `{eltern_hinweis}`, `{trennung}`, `{trennungsdatum}`, etc.) and `@if` / conditional tokens (`{, ?scheidung}`, `{, ?trennung}`). **Standard Mode** compiles typographic switches (`parentHintMode`: `'none' | 'disambiguate' | 'all'`, `showAlternateNames`, `explicitNameMode`, `showSeparationDetails`, `useDivorceLeadingSymbol`, `showBranchShortCode`, `introBreakStyle`, etc.) into validated masks supporting both marriages (`⚭`/`⚮`) and unmarried partnerships (`⚯`); **Expert Mode** allows direct template editing. Custom templates persist in `latex_export_templates`.
  5. **Starter Project, Renamed Master File Detection & Protected Sync:** `inspect_latex_book_directory` automatically detects existing renamed master `.tex` files (scanning for `\documentclass` / `\input{export/...}` while ignoring comments), protects all detected master files, and displays multi-master hints. `init_latex_starter_project` generates a ready-to-compile master `.tex` file with a configurable filename (default `main.tex`, `pdfLaTeX` or `LuaLaTeX`, `scrbook`/`scrartcl`/`article`, margins, `imakeidx`), while `sync_latex_export_directory` writes exclusively under `export/` and optionally prunes obsolete `export/stammbaum/stamm_*.tex` files (`pruneObsoleteFiles`). One-shot bundle export (`export_latex_one_shot_bundle`) remains available.
- **Technical Specification:** See [SPEC-EXP-005 in SPEC.md](./SPEC.md#spec-exp-005---req-exp-005)

#### REQ-EXP-006: Cross-Platform Zero-Knowledge PWA Sharing (.lgview & Static Web Package)
- **Title & Summary:** Privacy-compliant, cross-platform interactive tree sharing for iOS (Safari), Android (Chrome/Edge/Samsung Internet/Firefox), and Desktop via client-side AES-256-GCM encrypted `.lgview` files (opened in a stateless Zero-Knowledge Viewer PWA) and 1-click self-hostable static `.zip` web packages.
- **Business Value:** Overcomes the iOS Quick Look JavaScript block for local HTML files, protects living relatives' personal data in large family circles (GDPR), enables offline usage at family reunions, and adds interactive discovery features (*My Start*, *Relationship Finder*, *2D QR Code Scanner*).
- **Acceptance Criteria & Business Rules:**
  1. **Zero-Knowledge Encryption (`LGVIEW1`):** Client-side AES-256-GCM encryption with PBKDF2-SHA256 (`310,000` iterations) and optional Gzip compression via WebCrypto API. Password is never placed in URL fragments (`#key=...`); optional device memory persists only a non-extractable `CryptoKey` (`extractable: false`) in `IndexedDB` with a Lock/Clear action. Passphrase generator uses strictly international pure-ASCII words (no umlauts/diacritics).
  2. **Configurable Privacy Levels for Living Persons:** Export UI offers 3 levels (`living_minimal` [default], `living_redacted`, `full`) with a live counter of protected living individuals (< 100 years without death entry). Creator metadata (name, optional mobile/messenger number, optional email, viewer base URL) is stored encrypted inside `.lgview` `payload.meta`, never as URL query parameters.
  3. **2-Stage Export UX & Neutral Distribution:** Preview-affecting settings (root ancestor, privacy level, titles, optional background image + opacity) live in the left sidebar alongside the live interactive preview; password and creator/contact details appear in a dedicated Export Modal upon saving `.lgview` or `.zip`. Labels and copyable sharing instructions remain channel-neutral (messenger, email, cloud).
  4. **Offline PWA, Multi-Tree Storage & Android/iOS Compatibility:** Service Worker caches the Viewer shell for offline usage; `IndexedDB` stores multiple separate `.lgview` trees isolated by `treeId`; Android `manifest.webmanifest` registers `share_target` and avoids restrictive file-picker MIME filters; static `.zip` bundles auto-load `./tree.lgview` via relative paths for multi-folder self-hosting.
  5. **Tree UX, My Start, Relationship Finder, 2-Stage QR Scanner & Hybrid Feedback:** Default view expands only the root ancestor + 1 descendant generation; branch colors apply to connector lines, dots, and branch anchors; outgoing connectors anchor cleanly to the right of names; clicking a name selects and expands collapsed children while only clicking the left dot collapses. Includes *My Start*, *Relationship Finder* (LCA + localized kinship labels + visual path highlight), **2-stage *2D QR Code Scanner*** (deterministic open format `<Base-URL>#rel=<Henry-Code>`, Android `BarcodeDetector` + iOS `jsQR`, deep-link URL hash hygiene; 1st scan without *My Start* prompts 1-tap *Save as My Start*, subsequent scans of other guests—including married-in partner codes—immediately display the *How are we related?* card with 1-tap path highlight, details, and *Scan next QR*), and serverless hybrid feedback (`wa.me`, `mailto:`, clipboard).
  6. **Event Deployment, Expiration (`expiresAtIso`) & RAM-Only Mode:** Exports support three configurable storage policies (`persistent` [default], `until_expiry` with ISO expiration timestamp and optional `eventModeLabel`, and strict `ram_only`). Both `until_expiry` and `ram_only` are encrypted inside `payload.meta` (so header edits cannot bypass enforcement) and mirrored on the envelope header for pre-decrypt checks. Expired records and `CryptoKey` entries are automatically purged from `IndexedDB` and hosted Service Worker cache (while keeping the non-PII `myHenryCode` anchor across re-deploys); `ram_only` skips `IndexedDB` and SW caching entirely.
  7. **Privacy-Safe Statistics & Facts Dashboard:** Viewer exports embed precomputed, GDPR-safe statistics derived strictly from the privacy-filtered tree (`totalPersons`, `totalFamilies`, `maxGenerations`, living relatives timeline + peak year, branch comparison bars with click-to-jump, Top-5 oldest persons and largest families, and Top-10 given names, surnames & places). Under `living_minimal`/`living_redacted`, no living dates, ages, or places ever leak into statistics.
- **Technical Specification:** See [SPEC-EXP-006 in SPEC.md](./SPEC.md#spec-exp-006---req-exp-006)

#### REQ-EXP-007: Event & Printables Export Module (QR Name Badges, Table Tents, Correction Cards & Gap Poster)
- **Title & Summary:** Dedicated export tab producing print-ready A4/A3 HTML sheets and Excel/Canva CSV exports with offline inline vector SVG QR codes (`qrcode`, MIT): personalized guest QR name badges (`#rel=<Henry-Code>` + branch color), foldable table tents, dropbox correction cards aligned with the 5 update ticket types, and a prioritized research gap poster.
- **Business Value:** Connects physical reunion materials seamlessly with the digital PWA viewer and post-event review inbox so ~300 guests can discover kinship instantaneously with zero external SaaS or printing-service dependencies.
- **Acceptance Criteria & Business Rules:**
  1. **Offline Vector QR Generation:** Uses the local MIT-licensed `qrcode` package to generate crisp single-`<path>` inline `<svg>` QR codes with zero network calls or external APIs.
  2. **QR Name Badges & Registration CSV Matching:** Extracts descendants and optionally married-in partners (inheriting branch color & name, skipping implex duplicates), filters by living status, branch, and generation, supports matching an uploaded registration list CSV (`First, Last[, Birth Year / Henry Code]`), exports UTF-8-BOM CSV (`person_id, henry_code, full_name, given_name, surname, branch_name, branch_short_code, branch_color_hex, generation, is_partner, qr_url`), and renders A4 badge sheets (`90×54`, `85×55`, `105×74 mm`) plus blank guest cards with general Event QR.
  3. **Table Tents (`A5` / `A6` foldable):** Printable double-sided tents with event title, large Event-PWA QR, 3-step scan guide, and optional event password (never persisted to `localStorage`).
  4. **Correction Cards (4 per A4 landscape):** Printable A6 slips matching the 5 `LGPATCH1` ticket types (*Person data*, *Spouse/Partner*, *Add child*, *Parents/Gap*, *Note*) for the physical dropbox.
  5. **Research Gap Poster (`A3` / `A4`):** Pulls open prioritized tasks from `analyze_research_gaps`, groups them by `GapType`, displays branch color accents, Henry codes, prompts, and write-in space.
  6. **XSS-Safe Print HTML:** All user-supplied and DB-supplied strings are HTML-escaped inside generated print documents.
- **Technical Specification:** See [SPEC-EXP-007 in SPEC.md](./SPEC.md#spec-exp-007---req-exp-007)

#### REQ-EXP-008: Offline Browser-Kiosk, 5-Type Update Tickets (`.lgpatch`) & Staging Batch Importer
- **Title & Summary:** Zero-install Browser Kiosk mode for on-site event displays bundled with local loopback launchers (`Start-Kiosk.bat`, `Start-Kiosk.command`), unified 5-type Update Tickets (`LGPATCH1`: `person`, `spouse`, `child`, `parents_gap`, `note`), and a universal Desktop Staging Batch Importer feeding directly into the existing review inbox (`ai_staging_proposals`, `provenance_flag = 'guest_ticket'`).
- **Business Value:** Eliminates live editing risks on the master database during large family reunions (~300 guests), captures structured corrections from both guest smartphones (WhatsApp/Email/`.lgpatch`) and on-site displays, and lets the genealogist review and accept every change with `RESN: LOCKED` protection and side-by-side diffs after the event.
- **Acceptance Criteria & Business Rules:**
  1. **Unified `LGPATCH1` Format:** Mobile feedback embeds a compact UTF-8 Base64URL block (`--- LGPATCH1-BEGIN --- ... --- LGPATCH1-END ---`) plus optional `.lgpatch` file download; Kiosk displays save tickets locally in `IndexedDB` (`tickets` store, `localStorage` fallback).
  2. **5 Ticket Types:** *Person Data*, *Spouse / Partner*, *Add Child*, *Parents / Gap* (for research-gap walls), and *General Note*, each anchored by stable `targetPersonId` (`XREF`), `targetHenryCode`, and `targetSnapshotHash`.
  3. **Browser Kiosk Mode:** Enabled inside `MobileShareExportPane.vue` with SHA-256-hashed Admin PIN (encrypted in `payload.meta.kiosk`), configurable inactivity auto-reset countdown (paused during form input), *Next Guest* button, PIN-protected ticket queue management/export (`.lgpatch` bundle), and offline loopback launchers (`127.0.0.1:8787`) so WebCrypto & IndexedDB run offline with zero extra installs.
  4. **Staging Batch Importer & Atomic Apply:** `import_guest_patch_input` parses `.lgpatch` JSON bundles and multi-message pasted WhatsApp/Email texts, deduplicates by `ticketId`, resolves target person IDs, and inserts `pending` rows into `ai_staging_proposals`. `accept_proposal` applies all 5 types atomically with strict `RESN: LOCKED` enforcement and `CHAN` updates.
  5. **Universal Review Inbox:** `AiStagingReviewModal.vue` is always reachable from the main navbar (even with MCP disabled) with provenance filters (`All | Guest Tickets | AI Drafts`), file picker, multi-message paste importer, and side-by-side DB diff.
- **Technical Specification:** See [SPEC-EXP-008 in SPEC.md](./SPEC.md#spec-exp-008---req-exp-008)

---

### 2.8 Research Assistant & Genealogical Gap Finder (RES)

#### REQ-RES-001: Rule-Based Gap Detection & Heuristics
- **Title & Summary:** Automatic identification of incomplete ancestral lines (missing parents), incomplete vital data (missing death entry for birth year > 110 years ago), missing places (birth/death), and notable sibling intervals (> 3.5 years).
- **Business Value:** Gives genealogists instant visibility into the highest-priority research gaps without manually scanning hundreds of records.
- **Acceptance Criteria & Business Rules:**
  1. Detects `MISSING_PARENTS`, `MISSING_DEATH`, `MISSING_PLACE`, and `CHILD_GAP`.
  2. Configurable thresholds for `max_age_years` (default 110) and `child_gap_years` (default 3.5) in Settings.
  3. Flexible analysis scope: full tree, proband's ancestors, proband's descendants (optionally filtered by central branches including sub-branches or pre-branch), or single person, showing branch badges on person dossiers.
- **Technical Specification:** See [SPEC-RES-001 in SPEC.md](./SPEC.md#spec-res-001---req-res-001)

#### REQ-RES-002: Contextual Research Recommendations & Archive Links
- **Title & Summary:** Generation of methodical research advice with historical archive context (e.g., civil registry cutoff 1874/1876 in Germany) and 1-click links to online archives.
- **Business Value:** Guides researchers directly to the appropriate historical records and saves search time.
- **Acceptance Criteria & Business Rules:**
  1. Each gap provides clear `advice` and, where applicable, an `archive_hint`.
  2. Generates pre-populated search URLs for configured online portals (FamilySearch, Matricula, Archion, Meyers Gazetteer, etc.).
  3. Opens external links in the user's default browser via Tauri Opener.
- **Technical Specification:** See [SPEC-RES-002 in SPEC.md](./SPEC.md#spec-res-002---req-res-002)

#### REQ-RES-003: Priority Scoring & Persistent Task Management
- **Title & Summary:** Relevance-weighted priority score (Urgent, High, Medium, Low) with persistent task status (`open`, `in_progress`, `completed`, `ignored`) and notes in SQLite.
- **Business Value:** Structured research tracking combining automatic resolution when data is added with manual status management.
- **Acceptance Criteria & Business Rules:**
  1. Automatic scoring (direct ancestral lines of the proband rank higher; available context boosts solvability).
  2. Status and notes persist in `research_tasks` with cascade cleanup on person deletion.
  3. Hybrid completion detection: adding missing data in the tree automatically resolves the corresponding gap.
  4. 1-click navigation to the person in the tree, table, or detail drawer.
- **Technical Specification:** See [SPEC-RES-003 in SPEC.md](./SPEC.md#spec-res-003---req-res-003)

#### REQ-RES-004: Configurable Research Portals & Person-Centered Research Dossier
- **Title & Summary:** Dynamically configurable list of genealogical archives with specialization and pricing indicators, plus compact person-centered dossiers with checklist rows and a single portal search bar.
- **Business Value:** Reduces cognitive clutter across multiple gaps per person, prevents dead-end clicks on paid portals without a subscription, and supports holistic per-person research.
- **Acceptance Criteria & Business Rules:**
  1. In Settings (`Research Portals & Archives`), users toggle individual portals (FamilySearch, Matricula Online, Archion, Ancestry, MyHeritage, CompGen GEDBAS, Meyers Gazetteer, Find a Grave, Geneanet).
  2. Each portal displays name, icon, specialization summary, and cost model (Free, Free Account, Subscription, Freemium).
  3. Portals appear once per person in the dossier header rather than repeated per gap row.
  4. Person gaps render as compact checklist rows with 1-click status selector, archive badges, and expandable advice/notes accordion.
  5. Provides a batch button ("Mark All Completed") and quick filter ("Hide Completed").
- **Technical Specification:** See [SPEC-RES-004 in SPEC.md](./SPEC.md#spec-res-004---req-res-004)

#### REQ-RES-005: Isolated Branch Detection & Analysis (Island Finder)
- **Title & Summary:** Automatic connected-component analysis of the kinship graph to detect isolated branches, family fragments, and unlinked individuals across *n* generations, including visual structure exploration, categorized reconnection suggestions, persistent workflow status, and protected handling of secondary configured root trees.
- **Business Value:** Prevents disconnected fragments from partial GEDCOM imports or stray archive finds from getting lost, visually clarifies island structures and bridge candidates, and supports safe linking, merging, or intentional separation.
- **Acceptance Criteria & Business Rules:**
  1. Two persons are connected if an undirected path of parent-child or spouse edges links them.
  2. The component containing the active proband (or largest component if none is active) is classified as the Main Tree; components containing other configured `root_ancestors` are flagged as protected secondary family trees (`is_configured_tree = true`, no direct deletion button, excluded from open isolated warning count).
  3. Computes topological generation levels per component, separating true apex ancestors (`root_ancestors`) from married-in partners (`married_in_spouses`), plus edges (`parent_child` / `spouse`), year span, top places, and surnames.
  4. Categorized heuristic reconnection suggestions separate **GEDCOM Associations** (`ASSO`), **Duplicate Candidates** (matching given-name tokens, compatible sex, narrow birth-year window, normalized/phonetic/alternate surname, and place → Merge), and **Relationship Candidates** (generation gap 18–45 yrs or peer cohort → Direct Link as parent/child/partner), supporting both Main-Tree and Island-to-Island (`🏝️ ↔ 🏝️`) matches with localized structured reasons.
  5. Persistent per-island workflow status (`open` | `separate` | `ignored`) and genealogist notes stored in SQLite (`isolated_branch_states`).
  6. Master-Detail UI with collapsible D3 **Archipelago Overview Map** (showing dashed suggestion bridges), mini-timelines, D3 **Layered Mini-Tree Preview** (with spouse pairs and focused candidate highlight), 1-hop **Family Context Quick-Inspector**, flexible filters/sorting, and a compact **Singletons Table** with multi-select batch deletion.
  7. Accurate 1-click cross-view actions: Tree navigation, exact branch ID-set filtering in the Table View, and full-component `person_ids` scope for Gap Analysis.
- **Technical Specification:** See [SPEC-RES-005 in SPEC.md](./SPEC.md#spec-res-005---req-res-005)

### 2.9 Embedded GDPR- & PStG-Compliant MCP Server (MCP)

#### REQ-MCP-001: Privacy-by-Design Scoped Data Facade, PStG § 5 / `RESN` Gatekeeper & Audit Log
- **Title & Summary:** Embedded local MCP Streamable HTTP server (`127.0.0.1`, default OFF, manual activation only) enforcing a 5-tier compile-time allowlist (`Tier 0`–`Tier 3`), conservative PStG § 5 (110 / 80 / 30 yrs) & GEDCOM `RESN` gating, SHA-256 Bearer profiles stored outside `<tree>.db` (`default_app_dir/mcp_config.json`), complete local audit logging (`mcp_audit_log`), and sanitization of `.lgproj` exports.
- **Acceptance Criteria & Business Rules:**
  1. No TCP socket is bound while disabled (`auto_start_on_launch: false`). Starting requires at least one active client profile; the navbar live pill (`🟢 MCP aktiv (:<port>)`) offers a 1-click stop button, and **Stop MCP (Emergency Stop / Not-Aus)** immediately stops the server and disables `auto_start_on_launch`.
  2. Strict `Host` (`127.0.0.1:<port>` / `localhost:<port>`) and `Origin` checks reject foreign requests (`403 Forbidden`); constant-time Bearer token verification rejects invalid/inactive tokens (`401 Unauthorized`).
  3. Core tables (`individuals`, `families`, `events`, `parent_child`) are never writable directly via MCP. All extraction, anomaly-fix, duplicate-pair, and chronicle proposals land in `ai_staging_proposals` with `provenance_flag = 'ai_draft'` and require explicit human approval (hard `RESN: LOCKED` block + `CHAN` update).
  4. `CloudSafe` profiles support `Tier 0–2` by default and `Tier 2b` (`HistoricallyPublic` only, no `NOTE`s, living relatives masked) via explicit opt-in. `Tier 3` and local media/scan tools (`media_list_local_assets`, `media_get_local_asset_base64`) are strictly reserved for `LocalOnlyOllama` + `Tier 3` + `allow_local_media` (always `403` for `CloudSafe`).
  5. `.lgproj` exports clear `design_ai_token_map`, `mcp_token_map`, `mcp_audit_log`, and `ai_staging_proposals`.
- **Technical Specification:** See [SPEC-MCP-001 in SPEC.md](./SPEC.md#spec-mcp-001---req-mcp-001)

#### REQ-MCP-002: Zero-PII Documentation, Use-Case Playbooks & Live Capabilities via MCP
- **Title & Summary:** Read-only `Tier 0` (Zero-PII) MCP knowledge and context layer exposing the embedded multilingual User Guide (`de`, `en`), lean use-case routing playbooks, app-specific troubleshooting/boundaries, UI capability matrix, and live profile capabilities via 5 MCP tools and MCP Resources (`resources/list`, `resources/read`).
- **Acceptance Criteria & Business Rules:**
  1. All 5 tools (`app_get_capabilities`, `docs_get_toc`, `docs_search`, `docs_get_section`, `docs_get_guidance`) and MCP Resources operate strictly in `Tier 0` (`tier0_zero_pii`), are read-only, available to every active MCP profile (`CloudSafe` and `LocalOnlyOllama`), and logged in `mcp_audit_log`.
  2. Use-case playbooks (`docs/ai-context/use_cases.json`) act as lean routing descriptors linking to verified `USER_GUIDE.{de,en}.md` slugs without duplicating manual prose.
  3. General genealogical or legal knowledge (e.g., current PStG § 5 wording, general GEDCOM specification) is explicitly **not** embedded as static authoritative reference; the server exposes only LineageGraph's own implemented behavior/boundaries plus an `external_knowledge_policy` directing the AI to verify general legal/domain rules online.
  4. Section reads enforce a 24 KiB cap (with `truncated` flag) and snippets remain compact to prevent context-window overload.
  5. All docs and JSON artifacts are compiled into the Rust binary via `include_str!` with zero new dependencies.
- **Technical Specification:** See [SPEC-MCP-002 in SPEC.md](./SPEC.md#spec-mcp-002---req-mcp-002)
