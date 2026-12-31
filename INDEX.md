# Documentation Hub & System Index: LineageGraph

**System:** LineageGraph (*stammbaum*)  
**Document Version:** 3.5.0  
**Date:** December 29, 2026  
**Tech Stack:** Desktop Application (Tauri v2 + Vue 3 + TypeScript + Rust 2024 + SQLite)

---

## Modular Documentation Structure

LineageGraph's documentation is split into five coordinated sub-documents with end-to-end **traceability**:

```
+----------------------------------------------------------------------------------------------------+
|                                              INDEX.md                                              |
|                               (Central Documentation & Navigation Hub)                             |
+----------------------------------------------------------------------------------------------------+
           |                                       |                                       |
           v                                       v                                       v
+-----------------------+              +-----------------------+               +-----------------------+
|     USER_GUIDE.md     |              |        REQ.md         |               |    Architecture.md    |
| (End-User Manual for  |              | (Business &           |               | (C4 / Component       |
|  Genealogists)        |              |  Functional Reqs)     |               |  Architecture & ERD)  |
+-----------------------+              +-----------------------+               +-----------------------+
                                                   |                                       |
                                                   v                                       |
                                       +-----------------------+                           |
                                       |        SPEC.md        | <-------------------------+
                                       | (Technical            |                           |
                                       |  Specifications)      |                           |
                                       +-----------------------+                           |
                                                   |                                       |
                                                   v                                       v
                                       +-------------------------------------------------------+
                                       |                     TEST_CASES.md                     |
                                       |     (Test Strategy, Test Cases & End-to-End Matrix)   |
                                       +-------------------------------------------------------+
```

---

## Documents in Detail

1. **[USER_GUIDE.md – Multilingual User Guide](USER_GUIDE.md)** ([Deutsch](docs/user-guide/USER_GUIDE.de.md) · [English](docs/user-guide/USER_GUIDE.en.md))
   * Complete, accessible manual for end users and genealogists without technical jargon (automatic language selection by app locale with English fallback, plus a non-persistent language switcher inside the guide window).
   * Step-by-step instructions for all features and export formats (Purpose, How to Use, Expected Result).
   * Practical tips on data safety (2-step deletion), recursion prevention, update management, merge conflict resolution, cross-platform mobile sharing, and structured gap research.

2. **[REQ.md – Business Requirements Specification](docs/REQ.md)**
   * Contains all 48 business requirements organized across 9 domains (`TRM`, `DAT`, `ALG`, `UI`, `DSG`, `IMP`, `EXP`, `RES`, `MCP`).
   * Defines for each requirement: `REQ-ID`, Title & Summary, Business Value / Purpose, and binding Acceptance Criteria & Business Rules.
   * Links directly to the corresponding technical specifications in `SPEC.md`.

3. **[SPEC.md – Technical Specification & Traceability](docs/SPEC.md)**
   * Translates all requirements into precise technical specifications (`SPEC-ID -> REQ-ID`).
   * Details exact system component locations (Vue components, composables, Tauri IPC commands, Rust modules, database tables) with file paths.
   * Documents data flows, state logic, and data structures.

4. **[Architecture.md – System Architecture & Traceability Matrix](docs/Architecture.md)**
   * Complete **Traceability Matrix** (`REQ-ID` | `Business Requirement` | `SPEC-ID` | `Layer` | `Affected Source Files`).
   * Detailed **Architecture Diagram (Mermaid.js)** showing the separation of Vue 3 frontend, Tauri IPC bridge, Rust backend, and local SQLite persistence.
   * **Entity-Relationship Diagram (ERD)** of the relational data model (`individuals`, `families`, `parent_child`, `person_names`, `associations`, `external_ids`, `root_ancestors`, `lineage_branches`, `proband_henry_codes`, `design_layouts`, `design_documents`, `design_person_rules`, `design_group_rules`, `design_subtree_mounts`, `design_edge_waypoints`, `design_target_zones`, `design_ai_token_map`, `media_assets`, `events`, `latex_export_templates`, `latex_book_configs`, `research_tasks`, `isolated_branch_states`, plus local MCP tables `mcp_token_map`, `mcp_audit_log`, `ai_staging_proposals`).

5. **[TEST_CASES.md – Test & Quality Assurance Specification](docs/TEST_CASES.md)**
   * Comprehensive test and QA concept covering Rust unit tests, Vue component tests, and Tauri IPC integration tests.
   * Precisely defined test cases per domain with **traceability** (`REQ-ID -> SPEC-ID -> TC-ID`), preconditions, test steps, and expected results.
   * **End-to-End Traceability Matrix** (`Domain` | `REQ-ID` | `SPEC-ID` | `TC-ID` | `Test Type` | `Coverage`).

---

## Domain Quick Reference

| Domain | Code | Key Capabilities | References |
| :--- | :---: | :--- | :--- |
| **Family Tree Management** | `TRM` | Multi-tree isolation & persisted last active tree, 2-step deletion with Windows file-lock protection, fallback states, app updates, storage location & peer sync, tree backups | [REQ](docs/REQ.md#21-family-tree--workspace-management-trm) · [SPEC](docs/SPEC.md#21-domain-family-tree--workspace-management-trm) · [Guide](docs/user-guide/USER_GUIDE.en.md#chapter-1-getting-started--workspace-management) |
| **Person & Relationship Data** | `DAT` | XREF generation, Sex `X`, inline batch editing & `RESN` write protection, parent-selection recursion guard (`PEDI`/`STAT`), marriages & unmarried partnerships (`NO MARR`, `⚯`, separation), `CHAN`/`UID` audit, alternate names (`person_names`), structured events/`NO`/`ASSO`/`EXID`, date normalization & formatting | [REQ](docs/REQ.md#22-person--relationship-master-data-dat) · [SPEC](docs/SPEC.md#22-domain-person--relationship-master-data-dat) · [Guide](docs/user-guide/USER_GUIDE.en.md#21-managing-persons-and-family-data) |
| **Genealogical Algorithms** | `ALG` | Multi-proband management & branch metadata, central **branches & sub-branches** (`lineage_branches`), chronological & patrilinear/matrilinear Henry code engine, shortest relationship path via A* | [REQ](docs/REQ.md#23-genealogical-calculations--algorithms-alg) · [SPEC](docs/SPEC.md#23-domain-genealogical-calculations--algorithms-alg) · [Guide](docs/user-guide/USER_GUIDE.en.md#22-genealogical-numbering--kinship-analysis) |
| **User Interface & Views** | `UI` | Multi-filter data table (branch/generation multi-select, drag & drop column reordering, inline alt-names & `RESN`), infinite-canvas tree (branch jumps/badges, unmarried/GEDCOM 7 indicators), 3-tab Detail Drawer (`Overview`, `Timeline`, `Assoc. & Notes`), quick query, I18n DE/EN/FR/PT & `GlobalTooltip`, 5-tab statistics view (Demographics incl. **Living Relatives Over Time**, Families, Names & Places, Quality/Implex & Branch Comparison, plus **Visual Analytics** with 8 interactive D3 charts) | [REQ](docs/REQ.md#24-user-interface--views-ui) · [SPEC](docs/SPEC.md#24-domain-user-interface--views-ui) · [Guide](docs/user-guide/USER_GUIDE.en.md#23-user-interface--interactive-views) |
| **Design Studio & Layout** | `DSG` | Hierarchical contour pedigree layout, track assignment & organic curves, density profiles, media assets, undo/redo, master/subtree composition (linked to central branches), **Poster Board Composer (`Tafel-Composer`: detached stem panels, master toggle, Auto-Grid & QR anchors)**, encrypted `.lgproj`, Zero-PII AI layout exchange (`.lgai.json`) & strictly local direct AI (`127.0.0.1`) | [REQ](docs/REQ.md#25-family-tree-design-studio-dsg) · [SPEC](docs/SPEC.md#25-domain-family-tree-design-studio-dsg) · [Guide](docs/user-guide/USER_GUIDE.en.md#24-family-tree-design-studio) |
| **Import & Merge System** | `IMP` | Atomic GEDCOM 5.5–7.0.x & GEDZIP `.gdz` full import, RAM staging & confidence matching, differential 3-way merge with conflict resolution & `RESN: LOCKED` protection | [REQ](docs/REQ.md#26-import--differential-data-reconciliation-imp) · [SPEC](docs/SPEC.md#26-domain-import--differential-data-reconciliation-imp) · [Guide](docs/user-guide/USER_GUIDE.en.md#25-gedcom-import--3-way-data-reconciliation) |
| **Export & Publishing** | `EXP` | Cross-platform Zero-Knowledge PWA sharing (`.lgview` AES-256-GCM & static `.zip` web package with privacy levels, event expiration/RAM-Only, 2-stage QR scanner, Statistics & Facts dashboard), **Event & Printables** (offline SVG QR name badges, table tents, correction cards & research gap poster), offline **Browser Kiosk & 5-type `.lgpatch` Update Tickets** with staging batch importer, scoped GEDCOM 7.0 & GEDZIP `.gdz` export, structured CSV with BOM, SVG/PNG export, 2+1 LaTeX family book | [REQ](docs/REQ.md#27-multi-format-export--chronicle-generation-exp) · [SPEC](docs/SPEC.md#27-domain-multi-format-export--chronicle-generation-exp) · [Guide](docs/user-guide/USER_GUIDE.en.md#26-export-center--chronicle-publishing) |
| **Research Assistant & Gap Finder** | `RES` | Rule-based gap detection (parents, death, places, child gaps) incl. branch filter & dossier badges, configurable portals & person dossiers, Island Finder (detecting isolated branches over *n* generations with merge/link suggestions) | [REQ](docs/REQ.md#28-research-assistant--genealogical-gap-finder-res) · [SPEC](docs/SPEC.md#28-domain-research-assistant--genealogical-gap-finder-res) · [Guide](docs/user-guide/USER_GUIDE.en.md#27-research-assistant--gap-finder) |
| **Embedded MCP Server & AI Context** | `MCP` | Local loopback-only (`127.0.0.1`, default OFF) GDPR/PStG § 5 & `RESN`-compliant MCP server (`Tier 0`–`Tier 3`), SHA-256 client profiles, Human-in-the-Loop staging queue (`ai_draft`), audit log & Emergency Stop, plus `Tier 0` embedded User Guide, use-case playbooks, troubleshooting & UI glossary (`mcp_docs.rs`) | [REQ](docs/REQ.md#29-embedded-gdpr---pstg-compliant-mcp-server-mcp) · [SPEC](docs/SPEC.md#29-domain-embedded-gdpr---pstg-compliant-mcp-server-mcp) · [Guide](docs/user-guide/USER_GUIDE.en.md#293-mcp-server-client-profiles--tools) |
