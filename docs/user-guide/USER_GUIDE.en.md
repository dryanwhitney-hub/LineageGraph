# User Guide: LineageGraph

**Welcome to LineageGraph!**  
This guide walks you step by step through every feature of the application. LineageGraph is a modern, user-friendly desktop program for recording, visualizing, analyzing, and publishing your family history.

---

<!-- TOC:START -->
## Table of Contents

- [Chapter 1: Getting Started & Workspace Management](#chapter-1-getting-started--workspace-management)
  - [1.1 User Interface Overview](#11-user-interface-overview)
  - [1.2 Creating, Selecting, and Switching Family Trees](#12-creating-selecting-and-switching-family-trees)
  - [1.3 Safely Deleting Family Trees](#13-safely-deleting-family-trees)
  - [1.4 Working in the Empty State](#14-working-in-the-empty-state)
  - [1.5 Application Updates & Version Checks](#15-application-updates--version-checks)
  - [1.6 Storage Location, Network Drives, Backups & Date Format](#16-storage-location-network-drives-backups--date-format)
    - [1.6.1 Network Drives & Multi-User Collaboration](#161-network-drives--multi-user-collaboration)
- [Chapter 2: Functional Modules & Workflows](#chapter-2-functional-modules--workflows)
  - [2.1 Managing Persons and Family Data](#21-managing-persons-and-family-data)
    - [2.1.1 Adding New Persons with Automatic ID Assignment](#211-adding-new-persons-with-automatic-id-assignment)
    - [2.1.2 Bulk Table Editing in Edit Mode](#212-bulk-table-editing-in-edit-mode)
    - [2.1.3 Assigning Parents & Circular Reference Protection](#213-assigning-parents--circular-reference-protection)
    - [2.1.4 Maintaining Marriages, Partnerships, and Divorces](#214-maintaining-marriages-partnerships-and-divorces)
    - [2.1.5 Assigning Children and Unlinking Family Connections](#215-assigning-children-and-unlinking-family-connections)
    - [2.1.6 Audit-Proof Change Tracking](#216-audit-proof-change-tracking)
  - [2.2 Genealogical Numbering & Kinship Analysis](#22-genealogical-numbering--kinship-analysis)
    - [2.2.1 Managing Root Ancestors (Probands) & Central Branches / Sub-Branches](#221-managing-root-ancestors-probands--central-branches--sub-branches)
    - [2.2.2 Understanding & Calculating the Henry Numbering System](#222-understanding--calculating-the-henry-numbering-system)
    - [2.2.3 Finding the Shortest Relationship Path Between Two Persons](#223-finding-the-shortest-relationship-path-between-two-persons)
  - [2.3 User Interface & Interactive Views](#23-user-interface--interactive-views)
    - [2.3.1 Using the Interactive Data Table](#231-using-the-interactive-data-table)
    - [2.3.2 The Interactive Family Tree Canvas](#232-the-interactive-family-tree-canvas)
    - [2.3.3 The Entry Details Panel (Inspector)](#233-the-entry-details-panel-inspector)
    - [2.3.4 Free Quick Query](#234-free-quick-query)
    - [2.3.5 Switching Languages (German / English / French / Portuguese)](#235-switching-languages-german--english--french--portuguese)
  - [2.4 Family Tree Design Studio](#24-family-tree-design-studio)
    - [2.4.1 Design Mode & the Hierarchical Chart](#241-design-mode--the-hierarchical-chart)
    - [2.4.2 Sibling Groups, Track Routing, and Line Bridges](#242-sibling-groups-track-routing-and-line-bridges)
    - [2.4.3 Customizing Cards and Data Rows](#243-customizing-cards-and-data-rows)
    - [2.4.4 Embedding Background Images & Family Crests](#244-embedding-background-images--family-crests)
    - [2.4.5 Creating, Opening, Saving, and Sharing Design States](#245-creating-opening-saving-and-sharing-design-states)
    - [2.4.6 Hierarchical Master and Subtree Layouts (Branch Designs)](#246-hierarchical-master-and-subtree-layouts-branch-designs)
    - [2.4.7 Target Zones, Auto-Placement & Reviews](#247-target-zones-auto-placement--reviews)
    - [2.4.8 Fine-Tuning: Waypoints, Levels, Docking & Harmonization](#248-fine-tuning-waypoints-levels-docking--harmonization)
    - [2.4.9 Poster Board Composer: Multi-Stem Wall Posters & Stem Panels](#249-poster-board-composer-multi-stem-wall-posters--stem-panels)
  - [2.5 GEDCOM Import & 3-Way Data Reconciliation](#25-gedcom-import--3-way-data-reconciliation)
    - [2.5.1 Importing GEDCOM Files: New Project vs. Replace](#251-importing-gedcom-files-new-project-vs-replace)
    - [2.5.2 The Smart Reconciliation Wizard (Staging & Matching)](#252-the-smart-reconciliation-wizard-staging--matching)
    - [2.5.3 Differential 3-Way Merge with Conflict Resolution](#253-differential-3-way-merge-with-conflict-resolution)
  - [2.6 Export Center & Chronicle Publishing](#26-export-center--chronicle-publishing)
    - [2.6.1 Exporting GEDCOM Subsets](#261-exporting-gedcom-subsets)
    - [2.6.2 Exporting Tables as CSV for Excel](#262-exporting-tables-as-csv-for-excel)
    - [2.6.3 Exporting Family Tree Images (PNG / JPG / SVG)](#263-exporting-family-tree-images-png--jpg--svg)
    - [2.6.4 Generating Print-Ready Book Chronicles with LaTeX](#264-generating-print-ready-book-chronicles-with-latex)
      - [2.6.4.1 Appearance & Text Mask (LaTeX) in Detail](#2641-appearance--text-mask-latex-in-detail)
      - [2.6.4.2 Opening LaTeX Files (.tex) and Typesetting PDFs (e.g. with MiKTeX & TeXstudio)](#2642-opening-latex-files-tex-and-typesetting-pdfs-eg-with-miktex--texstudio)
    - [2.6.5 Cross-Platform Sharing & Mobile (iOS / Android / PWA)](#265-cross-platform-sharing--mobile-ios--android--pwa)
      - [2.6.5.1 Step-by-Step Export Process (2-Stage Workflow)](#2651-step-by-step-export-process-2-stage-workflow)
      - [2.6.5.2 Using the .lgview File (iOS, Android & Desktop)](#2652-using-the-lgview-file-ios-android--desktop)
      - [2.6.5.3 Using the Static Web Package (.zip) for Self-Hosting](#2653-using-the-static-web-package-zip-for-self-hosting)
      - [2.6.5.4 All PWA Viewer Features (My Start, Relationship Finder & QR Scanner)](#2654-all-pwa-viewer-features-my-start-relationship-finder--qr-scanner)
      - [2.6.5.5 Browser Kiosk, Update Tickets (.lgpatch) & Batch Import into Review Inbox](#2655-browser-kiosk-update-tickets-lgpatch--batch-import-into-review-inbox)
    - [2.6.6 Event & Printables (QR Name Badges, Table Tents, Correction Cards & Research Gap Poster)](#266-event--printables-qr-name-badges-table-tents-correction-cards--research-gap-poster)
  - [2.7 Research Assistant & Gap Finder](#27-research-assistant--gap-finder)
    - [2.7.1 Automatic Gap Detection & Genealogical Heuristics](#271-automatic-gap-detection--genealogical-heuristics)
    - [2.7.2 Contextual Research Recommendations & Configurable Online Archive Search](#272-contextual-research-recommendations--configurable-online-archive-search)
    - [2.7.3 Person-Centered Research Dossier, Gap Matrix & Batch Actions](#273-person-centered-research-dossier-gap-matrix--batch-actions)
    - [2.7.4 Configuring Thresholds & Research Portals (Settings)](#274-configuring-thresholds--research-portals-settings)
    - [2.7.5 Detecting and Analyzing Isolated Branches (Island Finder)](#275-detecting-and-analyzing-isolated-branches-island-finder)
    - [2.7.6 Database Cleanup & Selective Person Merge](#276-database-cleanup--selective-person-merge)
      - [1. Safely Deleting Persons and Branches](#1-safely-deleting-persons-and-branches)
      - [2. Selectively Merging Records (Merge Mask)](#2-selectively-merging-records-merge-mask)
  - [2.8 Statistics & Genealogical Analytics](#28-statistics--genealogical-analytics)
  - [2.9 AI Integration: AI Layout, MCP Server, Suggestion Basket & Local AI](#29-ai-integration-ai-layout-mcp-server-suggestion-basket--local-ai)
    - [2.9.1 AI Layout Exchange (Zero-PII) for Large Trees & Outer Shapes](#291-ai-layout-exchange-zero-pii-for-large-trees--outer-shapes)
    - [2.9.2 Setting Up Local AI (Ollama)](#292-setting-up-local-ai-ollama)
    - [2.9.3 MCP Server, Client Profiles & Tools](#293-mcp-server-client-profiles--tools)
    - [2.9.4 Privacy Tiers (Tier 0 to Tier 3)](#294-privacy-tiers-tier-0-to-tier-3)
    - [2.9.5 AI Suggestion Basket (Human-in-the-Loop)](#295-ai-suggestion-basket-human-in-the-loop)
    - [2.9.6 Access Log (Audit Log) & Emergency Stop](#296-access-log-audit-log--emergency-stop)
- [Chapter 3: Practical Tips, Safeguards & Best Practices](#chapter-3-practical-tips-safeguards--best-practices)
  - [3.1 The Two-Step Safeguard Against Data Loss](#31-the-two-step-safeguard-against-data-loss)
  - [3.2 Why Protection Against Kinship Loops Is Essential](#32-why-protection-against-kinship-loops-is-essential)
  - [3.3 Safe Handling of Person Matches During a Merge](#33-safe-handling-of-person-matches-during-a-merge)
  - [3.4 Recommended Workflows for Family Research](#34-recommended-workflows-for-family-research)
  - [3.5 Keyboard Shortcut Reference](#35-keyboard-shortcut-reference)
- [Chapter 4: Practical Workflows (End-to-End Procedures)](#chapter-4-practical-workflows-end-to-end-procedures)
  - [4.1 Data Cleanup After a GEDCOM Import](#41-data-cleanup-after-a-gedcom-import)
  - [4.2 Modular Multi-Volume Family Book](#42-modular-multi-volume-family-book)
  - [4.3 Collaborative Research on a Network](#43-collaborative-research-on-a-network)
  - [4.4 From Dataset to Wall Poster](#44-from-dataset-to-wall-poster)
  - [4.5 AI-Assisted Layout for Large Trees (Zero-PII)](#45-ai-assisted-layout-for-large-trees-zero-pii)
  - [4.6 AI Assistance via MCP Server and Suggestion Basket](#46-ai-assistance-via-mcp-server-and-suggestion-basket)
- [Appendix: Glossary of Genealogical & Technical Terms](#appendix-glossary-of-genealogical--technical-terms)
  - [A.1 Core Genealogical Terms](#a1-core-genealogical-terms)
  - [A.2 Kinship Analysis & Calculations](#a2-kinship-analysis--calculations)
  - [A.3 Data Integrity, Reconciliation & Research](#a3-data-integrity-reconciliation--research)
  - [A.4 Display, Export & Archival Formats](#a4-display-export--archival-formats)

---
<!-- TOC:END -->

# Chapter 1: Getting Started & Workspace Management

## 1.1 User Interface Overview

When LineageGraph starts, the main window opens. The user interface is divided into the following main areas:

1. **The Header Bar:**
   * **Program Title & Active Family Tree:** Shows which family database is currently open.
   * **Main View Switcher:** Switches between the primary workspace views:
     * 📋 **Table View:** Tabular entry, filtering, and sorting of all persons.
     * 🌳 **Family Tree View:** Interactive canvas family tree with smooth panning and zooming.
     * 🎨 **Design Studio:** Visual design studio for creating print-ready family tree charts.
     * 📊 **Statistics:** Interactive charts for demographics, families, names/places, and data quality.
     * 🔍 **Research:** Genealogical gap finder, dossiers, and isolated-branch island finder.
     * 📦 **Export:** Central hub for generating books, web pages, images, and spreadsheets.
   * **Proband Tabs:** Quick selection of defined root ancestors to immediately recalculate and display Henry numbering.
   * **Action Buttons:** Quick access to *"+ Add Person"*, *"Import GEDCOM"*, **"📖 User Guide"**, and **"⚙️ Settings"**.
   * **Status Badges (when active):** When the local MCP server is running, a green **"MCP active (:Port)"** pill appears with a direct **"Stop"** button ([Section 2.9.3](#293-mcp-server-client-profiles--tools)). When unreviewed AI proposals exist, the **"AI Suggestion Basket (n)"** badge opens the review dialog ([Section 2.9.5](#295-ai-suggestion-basket-human-in-the-loop)).
   * **Settings Tabs:** **⚙️ Settings** is organized into **General**, **Family Trees** (including *Root Ancestors & Branches*), **Storage & Data**, **Table View**, **Tree View**, **Research Assistant**, **Local AI**, **MCP Server**, and **About LineageGraph**.

2. **The Central Workspace:**
   * Displays the table, interactive canvas tree, Design Studio, Statistics, Research Assistant, or Export Center depending on the selected view.

3. **The Details Panel (Slide-Over Drawer):**
   * A collapsible right-hand panel summarizing all vital dates, parents, siblings, spouses, children, notes, branch assignments, and raw GEDCOM fields for any selected person.

---

## 1.2 Creating, Selecting, and Switching Family Trees

### What does it do?
You can manage as many independent family trees as you like (for example, for different family branches or separate research projects) on your computer. Each family tree is stored in isolation so you can switch back and forth without any risk of mixing datasets.

### How do I use it?
1. Click the gear icon **⚙️ Settings** in the top-right header.
2. Select the **General** (or **Tree & Probands**) section and look at **Family Tree Management**.
3. **Switch family tree:** Open the *Active Family Tree* dropdown and pick the desired name. The application loads the data immediately without restarting.
4. **Create a new family tree:**
   * Enter the desired name in the *New Family Tree* text field (e.g. `Miller_Family`).
   * Click **Create**.
   * The new empty tree is created and immediately opened as the active project.

### What is the result?
The main window updates immediately. All tables, diagrams, and detail views display only the individuals belonging to the newly selected family tree. Your selection is also saved automatically so that the same family tree reopens when you restart the application.

---

## 1.3 Safely Deleting Family Trees

### What does it do?
Completely removes a family tree you no longer need from your hard drive. To reliably prevent accidental deletion, the operation is protected by a strict two-step confirmation process.

### How do I use it?
1. Open **⚙️ Settings** and select the tree to delete under *Family Tree Management*.
2. Click the red **Delete Family Tree** button.
3. **Security Step 1:** A prominent dialog asks:  
   *"Do you want to delete the selected family tree «Name»?"*  
   *Note:* The **Cancel** button is visually highlighted and receives keyboard focus automatically.
4. Deliberately click **Confirm**.
5. **Security Step 2:** A second prompt warns:  
   *"The selected family tree «Name» will be permanently deleted."*
6. Only after clicking **Confirm** a second time is the tree permanently deleted.

### What is the result?
All files belonging to this family tree are deleted without residue. Other family trees remain completely untouched, and the application automatically switches to the next available tree.

---

## 1.4 Working in the Empty State

### What does it do?
If you have deleted all family trees or are launching the application for the first time, LineageGraph enters a clean empty state. This prevents crashes and guides you straight into creating or importing your first project.

### How do I use it?
* In the empty state, the application displays a clear prompt: *"No active family tree available. Please create a new family tree or import a GEDCOM file."*
* The *Delete Family Tree* button is automatically hidden.
* As soon as you click **Import GEDCOM File** in the header or enter a new tree name in Settings, your first project is created.

### What is the result?
You start with a clean, fresh project without leftover data.

---

## 1.5 Application Updates & Version Checks

### What does it do?
Keeps LineageGraph up to date. On startup, the application automatically checks whether an internet connection is available and whether a newer release exists. You can also check for updates manually at any time in Settings. Updates are never installed without your explicit confirmation.

### How do I use it?
1. **Automatic check on startup:**
   * On startup, the app checks in the background whether the internet is reachable.
   * If offline, the app continues working normally without intrusive error dialogs.
   * If online and a newer version is available, the **New Version Available** confirmation dialog appears automatically.
2. **Manual check in Settings:**
   * Click **⚙️ Settings** in the header bar.
   * At the bottom of the left navigation bar, open **ℹ️ About LineageGraph**.
   * Here you see the official app logo (`icon_dark.png`), developer and contact details (David Whitney, `lineagegraph@gmail.com`), technology stack, proprietary license (`license.txt`), 100% local storage details, and your installed version number (e.g. `v0.3.0`). Click **Third-Party Licenses** to review notices for all bundled open-source libraries. Quick links also let you open the User Guide, the GitHub repository, or the issue tracker, and a dedicated **📖 User Guide** button is always available directly in the top header bar.
   * Click **🔍 Check for Updates**.
3. **Confirmation dialog:**
   * When an update is available, the dialog displays the new version number and release notes.
   * Click **Remind Me Later** to postpone, or **Update Now** to start downloading and installing.

### What is the result?
Once confirmed, LineageGraph downloads the update with a progress bar and launches the installer. Your family trees and settings remain fully intact. On the first launch after an upgrade, a **What's New** dialog summarizes the key changes.

---

## 1.6 Storage Location, Network Drives, Backups & Date Format

### What does it do?
Lets you freely choose where your family tree databases (`.db`) are stored—locally, on a mapped network drive, or directly on a UNC network path—coordinate concurrent access across multiple users, create or restore database backups, and customize how dates are displayed.

### How do I use it?
1. **Change storage location:** Open **⚙️ Settings** → **Storage & Data**. Enter a new path or click **Browse...** to choose a folder. LineageGraph automatically inspects reachability, write permissions, existing family trees, and whether the folder resides on a network drive.
2. **Select a transfer mode:**
   * **Move data (Recommended):** Moves all family trees from the current directory to the new directory (blocked while other instances are connected to the previous folder).
   * **Copy data:** Copies all family trees to the new directory and keeps the originals at the previous location.
   * **Switch directory only:** Moves no files and directly loads the family trees already present in the target folder.
   * Optionally check *Overwrite existing family trees with the same name in the target directory*.
3. **Manage backups:** In **Tree & Probands** or **Storage & Data**, you can create a manual backup of the active tree at any time, restore earlier snapshots, delete old backups, or use **Backup All Databases** to export every tree in the storage folder to a chosen directory. Before every restore, LineageGraph automatically creates a safety backup of the current state (labeled **Pre-Restore**) so that even an accidental restore can be undone.
4. **Configure date format:** In **General**, choose under *Date Format* between automatic locale formatting or fixed formats (`DD.MM.YYYY`, `YYYY-MM-DD`, `DD/MM/YYYY`, `MM/DD/YYYY`, `DD MMM YYYY`, `GEDCOM`).
5. **Set default startup view:** In **General**, choose under **Default Startup View** → **View on Startup** which primary view (**Table**, **Tree**, **Design Mode**, or **Research**) LineageGraph opens automatically when launched. Choose **Last Used View** to resume where you left off.

> [!WARNING] When does LineageGraph create an automatic backup—and when does it not?
> Automatic safety backups are created only before **deleting persons or branches**, before **merging individual persons** ([Section 2.7.6](#276-database-cleanup--selective-person-merge)), and before **restoring** a backup. In the backup list, they are labeled **Pre-Delete**, **Pre-Merge**, and **Pre-Restore**; manual snapshots are labeled **Manual**.
> **No** automatic backup is created before a **GEDCOM import in "Completely Replace Active Tree" mode** ([Section 2.5.1](#251-importing-gedcom-files-new-project-vs-replace)) or before the **3-Way Merge** ([Section 2.5.3](#253-differential-3-way-merge-with-conflict-resolution)). Create a manual backup with **Create Backup Now** first.

### What is the result?
Your family data is stored safely in your preferred location. Click **Open Folder** to open the active directory in your file manager, or **Reset to Default (LocalAppData)** at any time to return to default local storage.

### 1.6.1 Network Drives & Multi-User Collaboration

#### What does it do?
Enables storing and collaboratively maintaining your family trees on a NAS, file server, or mapped Windows network drive so multiple family members can work on the same dataset from different computers.

#### How do I use it?
1. **Connect a network drive or UNC path:**
   * Open **⚙️ Settings** → **Storage & Data** and enter either a mapped drive (e.g. `Z:\Genealogy`) or a direct UNC path (e.g. `\\Server\Share\LineageGraph`).
   * **First computer (providing data):** Use *Move data* or *Copy data* to transfer your existing trees onto the network share.
   * **Every additional computer (joining):** Enter the same network path and choose **Switch directory only** so the shared trees are loaded directly without overwriting anything.
2. **Set a display name for multi-user sync:**
   * Under *Display Name for Multi-User Sync*, enter a clear name (e.g. `David (Laptop)`). If left blank, your computer's hostname is used automatically.
3. **Track parallel activity & handle conflicts:**
   * Whenever other users access the same storage folder, a **Parallel active** badge shows active instances and their current activity (e.g. *editing persons*, *Design Studio: …*, or *viewing*).
   * External changes by other computers are detected and reloaded automatically. If you have unsaved edits on the same person or design document, a conflict banner protects against data loss:
     * **Table editing:** Choose *Discard & reload*; non-conflicting rows are updated automatically.
     * **Design Studio:** Choose flexibly between *Save as copy*, *Load external version*, or *Overwrite anyway*.
4. **Behavior when disconnected (Offline fallback):**
   * If the network drive is temporarily unreachable at startup (for example, while traveling without VPN), LineageGraph safely falls back to the local default directory (`LocalAppData`) and displays a warning banner.
   * Once the network connection is back, click **Reconnect** in Settings to switch back to the network drive.
5. **Concurrent-access safeguards:**
   * **No deletion of open trees:** A family tree currently open on another computer cannot be deleted; the error message names that computer.
   * **No moving while peers are active:** The **Move data** transfer mode is blocked while other instances are connected to the previous folder. Choose **Copy data** or **Switch directory only**, or close the other instances first.
   * **Inactivity timeout:** Each instance reports its presence periodically to the shared storage folder. If a computer stops reporting for more than about 25 seconds (e.g. after exit or disconnect), it is no longer listed under **Parallel active** and stops blocking the actions above. Stale session files are cleaned up after roughly 60 seconds.

#### What is the result?
LineageGraph automatically detects mapped network drives and UNC paths (indicated by the *Network Drive / UNC Path* badge) and switches SQLite from WAL to the safe **Rollback Journal** mode to prevent file corruption over SMB shares. Multiple users can collaborate transparently and safely on a shared family archive.

---

# Chapter 2: Functional Modules & Workflows

## 2.1 Managing Persons and Family Data

### 2.1.1 Adding New Persons with Automatic ID Assignment

#### What does it do?
Creates a new person in your family database—either as an independent individual or directly linked to an existing person (as a child, parent, or spouse). The system automatically assigns a unique identifier following the international GEDCOM standard (e.g. `I1`, `I245`).

#### How do I use it?
1. Click the green **+ Add Person** button in the header bar.
2. Choose the relationship type in the dialog:
   * **No reference person / Independent person:** Creates an unlinked person.
   * **Father / Mother of:** Links the new person as a parent of an existing person.
   * **Son / Daughter of:** Links the new person as a child.
   * **Spouse of:** Creates a marriage link (`⚭`).
   * **Unmarried partner of:** Creates a GEDCOM 7.0 unmarried partnership (`1 NO MARR`, symbol `⚯`).
3. If linking to a family member, select the reference person via the search field.
4. Enter given name, surname, sex (`Male`, `Female`, `X (Other / Non-binary)`, `Unknown`), and birth/death dates and places.
5. Toggle *Show all table fields* to also record baptism data, occupation, religion, residence, and notes right away.
6. Click **Add**.

#### What is the result?
The person immediately appears in the table and family tree, with all family relationships wired up automatically in the background.

---

### 2.1.2 Bulk Table Editing in Edit Mode

#### What does it do?
Lets you edit names, vital dates, and identifiers directly inside the table—just like a spreadsheet. Modified cells are highlighted first and saved together only after confirmation.

#### How do I use it?
1. Click **Edit Table** above the data table. Cells become editable inputs.
2. Click any cell (such as surname or birth date) and type the updated value. Records flagged as **write-protected (`RESN: LOCKED`)** block accidental edits and must first be unlocked in the Details Panel if you wish to modify them.
3. **Editing alternate names inline:** Click the **Alt. Names / Nickname** column to open a compact popover for adding or editing birth, married, maiden, farm/AKA, or call names directly inside the table.
4. **Changing IDs:** When modifying an ID, the system validates in real time that the format is valid and not already taken. Upon saving, all references to that person are updated automatically. The following rules apply:
   * **ID** is required and cannot be empty.
   * Allowed are **1 to 20 characters** (letters, digits, underscore, hyphen, period, and colon), optionally enclosed in `@…@`. An ID must not start with `#`. A live indicator confirms whether the format is valid.
   * An ID already assigned to another person is rejected; the error names the conflicting person.
   * Assigning the same ID twice during bulk editing triggers a batch duplicate check identifying both rows, and saving is blocked until fixed.
5. Click **Save Changes** (or **Cancel Editing** to discard all pending edits).

#### What is the result?
All changes are persisted atomically, the table returns to read mode, and a confirmation message appears.

---

### 2.1.3 Assigning Parents & Circular Reference Protection

#### What does it do?
Interactively assigns or corrects a person's father and mother. A built-in plausibility check prevents impossible [circular references / kinship loops](#glossar-zirkelbezug) (such as entering a child as an ancestor of their own parents).

#### How do I use it?
1. Select a person in the table or tree to open the **Details Panel** on the right.
2. Enable **Edit Mode** (*Edit Table*).
3. Scroll to **Edit Parents** in the Details Panel.
4. Choose the appropriate **Father** or **Mother** from the dropdown (or select *-- None / Remove --*).
5. Click **Save Parents**.

#### What is the result?
* **Normal case:** The parent-child link is updated and all generations and Henry codes across the tree are recalculated immediately.
* **Protection case (cycle detected):** If the selected person is already a descendant, the system aborts and displays a clear warning:  
  *"⚠️ Recursion detected: The person is already an ancestor."*  
  Your database remains safe from logical contradictions.

---

### 2.1.4 Maintaining Marriages, Partnerships, and Divorces

#### What does it do?
Records both traditional **marriages** (marriage date, marriage place, marriage type, divorce date, and divorce status) and **unmarried partnerships** following GEDCOM 7.0 (`1 NO MARR`, symbol `⚯`) including optional separation status and separation date.

#### How do I use it?
1. Open the **Details Panel** for the desired person in Edit Mode.
2. Under **Partners & Families**, review all partner links.
3. **Marriage vs. Unmarried partnership:** Check or uncheck **Unmarried partnership (NO MARR)** as needed:
   * **Marriage:** Enter **Marriage Date**, **Marriage Place**, **Marriage Type** (e.g., Civil, Religious), **Divorce Date**, and check **Divorced** if applicable.
   * **Unmarried partnership:** Optionally check **Separated** and enter a **Separation Date** (`sep.`).
   * *Transition note:* Switching between marriage and unmarried partnership automatically clears incompatible fields upon saving while keeping all linked children intact.
4. **Link a new partner:** Click **+ Link Partner**, choose **Marriage** or **Unmarried**, pick the partner from the list, and confirm. *(Note: A person cannot be linked to themselves, and duplicate partnerships between the same two persons are rejected.)*
5. Save centrally via **Save All Changes** in the footer of the Details Panel.

#### What is the result?
Partnership details update consistently across all views and exports. Marriages display with `⚭` (`⚮` when divorced), while unmarried partnerships display with `⚯` (and dashed/dotted connector styling plus optional `sep.` separation info on the Family Tree Canvas).

---

### 2.1.5 Assigning Children and Unlinking Family Connections

#### What does it do?
Allows adding additional children directly to an existing marriage or dissolving a partnership without deleting the individuals themselves.

#### How do I use it?
1. **Assign child:** In the family section of the Details Panel, click **+ Assign Child**, choose the child from the list, and confirm. *(Note: A person cannot be their own child, and assigning a child already linked to the same parent is rejected.)*
2. **Unlink child:** Click **Unlink** next to the child and confirm.
3. **Unlink marriage:** Click **Unlink Family** next to the partnership.

#### What is the result?
Unlinking a marriage removes only the partnership connection between the two individuals; both persons and their vital records remain intact in the database.

---

### 2.1.6 Audit-Proof Change Tracking

#### What does it do?
LineageGraph automatically maintains a complete audit trail compliant with the international GEDCOM standard for every new record or edit, and additionally supports GEDCOM 7.0 **Privacy & Write Protection (`RESN`)** flags.

#### How do I use it?
* **Automatic audit trail:** Every newly created person receives a globally unique identifier (UUID), and every save updates the last-modified timestamp (`CHAN`) to the exact second.
* **Privacy & Write Protection (`RESN`):** In the Details Panel, you can mark entries as **Locked (`LOCKED`)**, **Confidential (`CONFIDENTIAL`)**, or **Privacy (`PRIVACY`)**:
  * **Locked (`LOCKED`):** Protects the record against accidental edits in the table, Details Panel, and bulk GEDCOM merge actions. To edit intentionally, click **Unlock** in the Details Panel for the current session without permanently removing the GEDCOM `LOCKED` flag.
  * **Confidential / Privacy (`CONFIDENTIAL` / `PRIVACY`):** Marks sensitive data (such as living persons) and is preserved in GEDCOM 7.0 exports.

#### What is the result?
In both the table and the Details Panel, the *Last Modified* and *Restriction (RESN)* columns always show when a record was last updated and which protection flags are active.

---

## 2.2 Genealogical Numbering & Kinship Analysis

### 2.2.1 Managing Root Ancestors (Probands) & Central Branches / Sub-Branches

#### What does it do?
Large family chronicles often feature multiple founding ancestors as well as clearly named sub-lines within a major lineage. You can define any number of **Root Ancestors** ([Probands](#glossar-proband))—each with a starting code such as `1`, `2`, `A`, a custom name, branch code, and accent color—and designate descendants beneath them as central **Branches & Sub-Branches**.

This central branch structure automatically flows consistently into the **Table View**, **Family Tree Canvas**, **Design Studio**, **Statistics**, **Research Assistant**, and **HTML & LaTeX Exports**.

> [!NOTE] Terminology: What is a Proband?
> In traditional genealogy, a **proband** (from Latin *probandus* = "the one to be examined") is the primary starting person (*Kekule number 1*) from whom an ancestor chart or descendant line is traced.
>
> In **LineageGraph**, the term is used pragmatically for a **Root Ancestor / Reference Person**: each proband acts as the root for [Henry code](#glossar-henry-system) calculation, one-click tab filtering, and central branch definitions. See [Glossary: Proband](#glossar-proband) for details.

#### How do I use it?
1. **Define a root ancestor:** Open **⚙️ Settings** → **Tree & Probands**, select a person, enter a starting code (e.g. `1`) plus optional name, short code (e.g. `HF`), and color for the main branch, and click **Set & Calculate**.
2. **Define branches & sub-branches:** Under a selected root ancestor, designate any descendants as named branches or sub-branches with name, short code, color, and notes—either centrally in **Settings** (including automatic main-branch detection) or directly for a person in the right-hand **Details Drawer**.
3. **Switch views:** The top navigation bar displays tabs for each defined root ancestor plus *Free View*.
4. **Remove a root ancestor:** When you remove a root ancestor in **Settings** that already has defined branches, the **Remove Root Ancestor** dialog opens. Choose between:
   * **Remove root ancestor only — keep branches as orphaned (recommended):** The branches remain stored inactively so names, short codes, and notes are preserved if you re-assign the root ancestor later.
   * **Permanently delete root ancestor AND all associated branches:** Removes the central branch definitions immediately. Hand-written LaTeX introduction files on disk remain untouched.
   * Confirm with **Confirm Removal**.
5. **Manage orphaned branches:** Preserved branches appear in **Settings** under **Inactive / orphaned branches**. Use **Reactivate** to restore them or **Clean Up** to delete them permanently. An accidentally removed branch can be restored immediately via **Undo**. If a defined branch anchor is no longer reachable as a descendant of its root ancestor (e.g. after correcting parents), a warning alerts you.
6. **Quick create by generation:** Under **Quick create by generation**, pick a generation and click **Create …** to register all eligible descendants of that generation as branches in one step, then refine names, short codes, and colors individually.
7. **Rules & restrictions:**
   * A root ancestor cannot be registered as the anchor of their own branch; the attempt is rejected. The main branch carries the root ancestor's own name, short code, and color instead.
   * In **Free View** (without a root ancestor selected), branch management is **read-only** and marked *Free View (read-only)*. Switch to the desired root ancestor tab to edit.

#### What is the result?
All descendants receive hierarchical Henry codes and automatically inherit membership in their respective branch (or nearest sub-branch). Renaming or recoloring a branch takes effect immediately across the entire application.

---

### 2.2.2 Understanding & Calculating the Henry Numbering System

#### What does it do?
The [Henry system](#glossar-henry-system) is an established international numbering scheme for descendants. It assigns each descendant a string of digits indicating both generation depth and sibling birth order:
* The root ancestor has code `1`.
* Their first-born child receives `11`, the second `12`, the third `13`.
* The first child of child `12` receives `121`.
* Starting from the 10th child, letters are used (`A` = 10th child, `B` = 11th child, etc.).

#### How do I use it?
1. Calculation runs automatically as soon as you define a root ancestor.
2. If you later correct children's birth dates, click **Recalculate Henry Codes** in Settings.

#### What is the result?
The system sorts all siblings chronologically by birth date and assigns clean, gap-free Henry codes.

---

### 2.2.3 Finding the Shortest Relationship Path Between Two Persons

#### What does it do?
Quickly determines how any two persons in the tree are related by blood or marriage ([shortest relationship path](#glossar-verwandtschaftspfad)), considering both [consanguinity (blood relation)](#glossar-konsanguinitaet) and optionally [affinity (relation by marriage)](#glossar-affinitaet).

#### How do I use it?
1. Select the first person in the tree or table.
2. Open **Shortest Path to Person** in the Details Panel (or launch the relationship finder).
3. Type the name of the target person in the search box and select them.
4. **Toggle "Via Spouses":**
   * *Enabled:* Includes relations by marriage (e.g. parents-in-law, aunts/uncles by marriage).
   * *Disabled:* Searches strictly along direct bloodlines.
5. Click **Show Path**.

#### What is the result?
On the Family Tree Canvas, the entire connecting path between both persons is highlighted, and an info panel lists every intermediate step along the chain.

---

## 2.3 User Interface & Interactive Views

### 2.3.1 Using the Interactive Data Table

#### What does it do?
Provides a complete tabular overview of all individuals with instant search, multi-column filters, and customizable columns.

#### How do I use it?
1. **Search, quick filter & column filters:** Use the global search or per-column header filters—for example, enter `"Miller"` in Surname and `"18"` in Birth Date to list all Millers born in the 19th century. The **Generation** column provides a **multi-select filter** popover so you can pick one or more generations at once (showing the person count per generation).
2. **Filter by branch:** When a root ancestor tab is active and branches are defined, a **Branch Filter** appears (including *Include sub-branches* and *Pre-branch / trunk only*). The optional **Branch** column displays the assigned lineage with its color dot and can also be sorted.
3. **Sort:** Click any column header to sort ascending or descending.
4. **Customize & reorder columns:** You can reorder columns directly in the table by **pressing and dragging any column header** to a new position (a regular click still toggles sorting). Alternatively, open **⚙️ Settings** → **Table View** to toggle visibility of columns (such as Branch, Alt. Names / Nickname, Restriction (`RESN`), Events, Occupation, Religion, or Baptism details) in both the table and the details drawer and arrange their order via **Drag & Drop** (by the grip handle on the left) or the **▲ / ▼** buttons. Both views stay automatically synchronized. In **Settings**, the field visibility matrix also provides **All** and **None** buttons to toggle the Table or Details column in one click. Hovering over icons or truncated cells displays automatically positioned viewport-aware tooltips.
5. **Date filter:** Use **📅 Date Filter** to narrow the table by date: **Before (Year/Date)**, **After (Year/Date)**, or **Between: From / To**. Click **Clear Filter** to remove it.
6. **Reset filters:** Whenever filters are active, **✕ Reset Filters (count)** appears to clear all column and quick filters in one click.
7. **Pagination:** For large datasets, use **First Page**, **Previous Page**, **Next Page**, and **Last Page** at the bottom of the table to browse results.

#### What is the result?
The table responds instantaneously and filters even large datasets of tens of thousands of individuals smoothly.

---

### 2.3.2 The Interactive Family Tree Canvas

#### What does it do?
Visualizes the family tree on a freely pannable, infinite graphical canvas.

#### How do I use it?
* **Pan:** Click and hold the left mouse button on empty space and drag in any direction.
* **Zoom:** Scroll the mouse wheel (or use the floating zoom controls at the bottom) to zoom smoothly between 20% and 250%.
* **Expand/collapse branches:** Click the folder icon on a person node to show or hide descendants.
* **Partner & parent clusters:** Click the red or dashed badges to dynamically reveal spouses (`⚭` / `⚮`), unmarried partners (`⚯`, dashed/dotted connector styling when separated), or parent branches.
* **Navigation & branch quick-jump:** Click **🏠 Back to Root Ancestor** to center back on the origin. When central branches are defined, a **🌿 Jump to Branch…** menu lets you jump directly to any branch anchor and expand it automatically.
* **Color-coded branch orientation & GEDCOM 7.0 indicators:** Branch anchors carry a colored badge (`Code` / `Name`), while descendants inside a branch show a subtle colored accent bar on the left edge of their card. Cards also show clear visual cues for Sex `X`, non-birth pedigrees (e.g., adopted/foster), active protection flags (`🔐` / `🔒`), and alternate-name summaries.

#### What is the result?
You navigate complex, multi-generational trees effortlessly without losing orientation.

---

### 2.3.3 The Entry Details Panel (Inspector)

#### What does it do?
Summarizes all available GEDCOM 7.0 data for a person across three focused tabs (**Overview**, **Timeline**, **Assoc. & Notes**) and lets you jump across relatives and associated individuals with a single click.

#### How do I use it?
1. Click any person in the table or tree to slide open the panel on the right.
2. **Overview tab:**
   * Inspect and edit vital data (including Sex `X`), **Other Names** (maiden, married, birth, AKA/farm, professional, immigrant, custom type, nickname, and surname prefix), **Privacy & Write Protection (`RESN`)** with a temporary **Unlock** control for locked records, **Parents** (including pedigree type such as adopted/foster), **Partners & Families** (marriages & unmarried partnerships), and **Children**.
   * **Manage central branches:** With an active root ancestor, the **Branch Assignment** section shows which branch the person belongs to, lets you jump to the branch anchor, or define/edit/remove the person as a new named branch or sub-branch.
3. **Timeline tab:**
   * Displays all structured **Events & Facts** (such as baptism, confirmation, emigration, census, occupation, residence, religion, and cause) chronologically along with **Negative Assertions (`NO`)** like *Never married* (`NO MARR`) or *No children* (`NO CHIL`). In Edit Mode, entries can be added or removed directly.
4. **Assoc. & Notes tab:**
   * Manages **Associations (`ASSO`)** such as godparents, witnesses, clergy, or neighbors (linked to another person in the tree or text-only, optionally tied to a specific event), **External IDs (`EXID` / `REFN`)**, and safely formatted GEDCOM 7.0 HTML notes (strictly sanitized without scripts or links).
5. In read mode, click any relative's or associated person's name under *Parents*, *Siblings*, *Partners*, *Children*, or *Associations* to jump straight to their entry.

#### What is the result?
You have complete access to all biographical and GEDCOM 7.0 structures in one place, and clicking any linked person immediately centers their entry in the table and family tree.

---

### 2.3.4 Free Quick Query

#### What does it do?
Lets you locate any person within seconds via a keyboard-friendly universal search without scrolling through the tree.

#### How do I use it?
1. Click **🧭 Free View** or **🔍 New Person Query**.
2. Fill in one or more fields: *Surname*, *Given Name*, *Birth Year/Place*, or *ID*.
3. Matching results update live with every keystroke.
4. Click **Select** on the desired match.

#### What is the result?
The search modal closes and the tree opens directly at the located person's position.

---

### 2.3.5 Switching Languages (German / English / French / Portuguese)

#### What does it do?
Switches the entire user interface—including terminology, tooltips, date displays, and messages—between **Deutsch**, **English**, **Français**, and **Português**.

#### How do I use it?
1. Open **⚙️ Settings** (**General** tab) or use the language selector in the interface.
2. Under *Language*, choose **Deutsch**, **English**, **Français**, or **Português**.
3. In the same section, you can optionally choose your preferred **Date Format** (automatic by language, `DD.MM.YYYY`, `YYYY-MM-DD`, `DD/MM/YYYY`, `MM/DD/YYYY`, `DD MMM YYYY`, or `GEDCOM`).

#### What is the result?
All UI text and date displays update immediately without restarting the application. Localized date inputs (such as *"14 March 1890"* or *"ca. 1850"*) are automatically recognized and stored in standard GEDCOM format.

> [!NOTE] Multi-language User Guide
> Whenever you open the User Guide from LineageGraph, it opens in your selected app language (falling back to English if no translation exists for that language yet). Inside the User Guide window toolbar, you also find a non-persistent session language switcher, search (`Ctrl + F`, next/previous hit with `Enter` / `Shift + Enter`), collapsible Table of Contents, **Font Size** controls, **Back to Top**, and **Print / PDF**.

---

## 2.4 Family Tree Design Studio

### 2.4.1 Design Mode & the Hierarchical Chart

#### What does it do?
Transforms your family data into a professionally laid-out, print-ready family tree chart with clean generational layers.

#### How do I use it?
1. Click **🎨 Design Studio** in the main navigation bar.
2. Choose the root ancestor serving as the origin of the chart.
3. The layout engine automatically arranges all branches collision-free.
4. Click **⛶ Fit Entire Chart** to frame the whole tree inside the viewport.

#### What is the result?
A balanced diagram with neatly aligned person cards and clean connecting lines.

---

### 2.4.2 Sibling Groups, Track Routing, and Line Bridges

#### What does it do?
Connects parent entries with their children or sibling groups using clean orthogonal or curved lines. A smart **Track Assignment algorithm** places horizontal segments in non-overlapping corridor tracks so lines never merge visually: wider connections sit closer to parents, narrower ones closer to children. For **implex** cases (pedigree collapse, where both parents appear in the tree), the configured lineage policy (default: **patrilinear**) selects the active line, and remaining intersections receive automatic **line bridges** (arcs) both on canvas and in image/SVG exports.

#### How do I use it?
* **Adjust track spacing & line bridges:** These options are configured directly inside Design Studio rather than in **Settings**. Open the **Inspector** via **🎯 Zones** in the toolbar and adjust **Parallel line spacing**, **Line padding to cards**, and **Bridge style** (**Jump arc** or **Gap**). Toggle bridges on or off with **⌒ Bridges** in the toolbar. See [Section 2.4.8](#248-fine-tuning-waypoints-levels-docking--harmonization) for details.
* **Adjust groups:** Use the floating controls on cards and the **✂️ Split** tool in the toolbar to split sibling groups, isolate individual cards, or move docked blocks together ([Section 2.4.8](#248-fine-tuning-waypoints-levels-docking--harmonization)).

#### What is the result?
A crisp, crossing-minimized chart in Design Studio and in exported images/SVGs.

---

### 2.4.3 Customizing Cards and Data Rows

#### What does it do?
Gives you full control over how person cards look: font sizes, gender-specific border colors, shadows, compact density profiles, and which data lines appear.

#### How do I use it?
1. Open the **Inspector** at the edge of Design Studio on the **Cards** tab. There is intentionally no separate Settings tab—all card and layout options live directly inside Design Studio.
2. **Choose contents:** Configure each of the data rows (e.g. Henry ID, given name, birth/death dates, marriage date, spouse details) or pick a preset density profile (*Detail*, *Standard*, *Compact (Years)*, *Narrow*).
3. **Formatting:** Toggle **Bold** or *Italic* per row.
4. **Years-only switch:** Switch between full dates (`* 12.05.1845`) and years only (`* 1845`) to save space.
5. **Lines & Bridges:** Switch the Inspector to the **Zones** tab to adjust line spacing and bridge style ([Section 2.4.2](#242-sibling-groups-track-routing-and-line-bridges), [Section 2.4.8](#248-fine-tuning-waypoints-levels-docking--harmonization)).

#### What is the result?
A tailored visual style suited for family reunions, wall posters, or anniversary books.

---

### 2.4.4 Embedding Background Images & Family Crests

#### What does it do?
Lets you place high-resolution crests, historical documents, or decorative graphics behind the family tree.

#### How do I use it?
1. Open the background image section in the Design Studio toolbar/sidebar.
2. Click **Upload Background Image...** and select a PNG, JPG, or SVG file.
3. Adjust **Opacity** with the slider (20%–40% is recommended for crisp text legibility).
4. Choose positioning (e.g. *Center*, *Bottom Center*, or drag freely).

#### What is the result?
The crest blends harmoniously behind the cards and is stored as a deduplicated media asset inside your family tree database.

---

### 2.4.5 Creating, Opening, Saving, and Sharing Design States

#### What does it do?
Lets you create new design drafts for any root ancestor, load saved documents from the database, open or export `.json` layout files, and share complete encrypted project bundles.

#### How do I use it?
* **New design (with root ancestor selection):** Click **📄 New** in the Design Studio toolbar, choose any defined root ancestor, and enter a draft name. If unsaved changes exist, a warning prompts before discarding.
* **Switch root ancestor via dropdown:** Switching root ancestors loads only documents belonging to that specific root ancestor, or computes an initial layout if none exists yet.
* **Load saved states & open files:** Click **📂 Load** to pick a saved database document or import an external `.json` file.
* **Undo / Redo:** Press `Ctrl + Z` (or click **↩️ Undo**) to revert edits step by step.
* **Save state:** Click **💾 Save**, give your layout a name (e.g. `Main_Line_Poster_A0`), and save it to the tree database.
* **Export as file:** Export layouts as portable `.json` files.
* **Encrypted Project Bundle (.lgproj):** Use the encrypted project button in the toolbar to export a password-protected bundle (AES-256-GCM encryption with a key derived from your password).
  > [!WARNING] Privacy notice: The bundle contains your entire family tree database
  > A `.lgproj` bundle contains **not only the current design**, but the **complete family tree database** of the active tree: all persons, families, events, notes, and restriction flags (`RESN`) as well as all saved designs, subtree layouts, background images, and crests. **MCP credentials (client profiles and tokens) and local pseudonym maps are intentionally excluded.** Treat the file like your entire dataset, share it only with trusted recipients, and send the password separately. Without the password the bundle cannot be opened. To share only a layout, use **Save as file (.json)** instead.
  > On **import**, the bundle is never merged into the active tree; it is created as a **separate new family tree** under a name you choose. If that name already exists, the import is rejected and your existing trees remain untouched. To reconcile with existing data afterward, use the merge wizard ([Section 2.5.2](#252-the-smart-reconciliation-wizard-staging--matching)).
* **Layout & style options:** Flexibly configure growth direction (*bottom-up* or *top-down*), lineage policy (*patrilinear*, *matrilinear*, *oldest branch*), routing style (*orthogonal* or *organic Bezier*), and four card density profiles (*Detail*, *Standard*, *Compact (Years)*, *Narrow*).

#### What is the result?
Your layout work stays neatly organized per root ancestor, protected against accidental overwrites, and easy to archive or share securely.

---

### 2.4.6 Hierarchical Master and Subtree Layouts (Branch Designs)

#### What does it do?
Enables modular, separate design and storage of descendant sub-trees (branch designs). Any descendant's branch can be styled independently—with its own card settings, spacing, and local crest/background—and dynamically mounted inside the parent master chart (either *inline* or as a compact *capsule*).

The engine handles collision-free embedding automatically:
* **Automatic anchor isolation:** The anchor person is separated from sibling groups into its own anchor group.
* **Outward push:** The engine computes the total width of the mounted subtree across all generations and pushes neighboring master branches outward without overlap.
* **Read-only protection:** Mounted subtree cards are locked inside the master layout to prevent accidental edits.

#### How do I use it?
1. **Link a branch:** Select a person with descendants in the master layout, open the **🌿 Hierarchical Branches** section, and link an existing subtree design or create a new one for that person.
2. **Create a subtree design directly:** Click **New Design**, select **Subtree Design**, and choose the anchor person.
3. **Edit branch & return:** Click **🌱 Edit Branch** on a locked group or in the sidebar to open the subtree in isolation. A top banner indicates Subtree Mode; click **⬅️ Back to Master Tree** to return with updates reflected automatically.
4. **Unlink:** Click **🔓 Unlink** on the anchor person to restore the default master layout.
5. **Sync with central branches (`🌿 Branches`):** Export central branches defined for the root ancestor to subtree documents with one click, or promote a Design Studio subtree back to a central branch.
6. **Control embedded subtree containers:** A mounted branch behaves as a single **subtree container** in the master chart.
   - **Select & move:** Click to select the whole container; drag to move it.
   - **Transform gizmo:** Enable the gizmo on the container to **move, rotate, and scale**. The **pivot point** marks the center of rotation and scaling; drag the **scale handle** to resize proportionally. **Reset transform** restores the original pose.
   - **Pin:** Use the pin icon to protect the container from auto-placement ([Section 2.4.7](#247-target-zones-auto-placement--reviews)).
   - **Capsule mode:** Collapse an inline branch into a compact **reference capsule** and toggle freely between inline and capsule views. Double-click the capsule to open the branch's separate studio.
   - **Edit individual cards:** Use `Alt` + click (or double-click) to select a single card inside the container, and `Alt` + drag to nudge it individually. Use the container button to return to selecting the whole subtree.
   - **Isolated studio:** **Double-click** the container (or click **Open**) to edit its internal links and cards in isolation.
   - **Unmount:** Detach the branch at the anchor person; the subtree document itself is kept and can be re-mounted anytime.

#### What is the result?
Large, deeply branched trees break down cleanly into manageable sub-designs with branch badges (**🌿**), lock icons (**🔒**), and scaled local crests.

---

### 2.4.7 Target Zones, Auto-Placement & Reviews

#### What does it do?
**Target zones** define where specific branches should appear on the canvas—for example inside a crest outline, circle, or fan. **Auto-placement** arranges cards cleanly inside those zones without overlaps. Persons added later are placed automatically and collected in the **Reviews** list for verification. **Pins** lock elements you positioned by hand.

#### How do I use it?
1. **Show target zones:** Open the **Inspector** via **🎯 Zones** in the toolbar. Use **Show target zones** / **Hide target zones** (or the **👁️ Zones** toggle) to display or hide zone outlines.
2. **Draw a zone:** Under **Drawing tools**, pick a shape:
   * **Polygon:** Click to place vertices. Click the start point, double-click, or press `Enter` (with 3+ points) to close the shape.
   * **Circle:** Click the center and drag out the radius.
   * **Fan:** Click the center and drag out direction and radius for a 90° sector.
   * Press `Esc` or click **Cancel** to discard; click **Finish** to complete.
3. **Edit a zone:** Select the zone in **Defined target zones** to show handles on the canvas: drag vertices, edge midpoints (inserts a new vertex), center, radii, or angles. Set a name and adjust **Target fill ratio**, the desired share of the zone area when fitting cards.
4. **Set priority:** Use **Raise priority** / **Lower priority** to order zones, or **Delete zone** to remove one.
5. **Assign subtrees:** Under **Subtree mapping**, bind each mounted branch to a specific zone or leave it on **— Automatic —**.
6. **Run auto-placement:** Under **Constraint solver & auto-placement**, **Solve auto-placement in zone** arranges all cards upright in nested shells inside the zones. **Place newly added entries** positions only newly added persons near their relatives without disturbing the rest of the layout.
7. **Import and export SVG masks:** Expand **Advanced: Import & export ComfyUI / SVG mask**. Paste an SVG snippet or path and click **Import SVG** to create polygon zones; use **Copy SVG** or **Save SVG** to export all zones as an SVG mask.
8. **Work through reviews:** Newly auto-placed cards carry a review badge. In the **Reviews** tab (**Open reviews**), focus each card, mark it reviewed (its position stays put), or confirm all at once with **Mark all done**. In the toolbar, **⚠️ … open for review** filters the canvas to only unreviewed cards, and the next button steps through them sequentially. Use the review marker on any card to re-flag it manually.
9. **Manage pins:** Cards, subtree containers, and connectors can be pinned. The **Pinned elements (Pins)** list in the **Reviews** tab lets you **Unpin** individual items or **Unpin all** without moving them.

#### What is the result?
Your chart follows custom silhouettes while hand-positioned (pinned) elements remain locked during auto-placement and newly added persons are flagged for review instead of disappearing silently.

---

### 2.4.8 Fine-Tuning: Waypoints, Levels, Docking & Harmonization

#### What does it do?
Provides precision controls over connector lines, generation levels, sibling groups, and card sizing. Every adjustment can be undone with `Ctrl + Z` and redone with `Ctrl + Y` or `Ctrl + Shift + Z` ([Keyboard Shortcuts](#35-keyboard-shortcut-reference)).

#### How do I use it?
1. **Shape connectors with waypoints:** Click a connector line to see its routing mode (**A\* Routing** global or **Local**).
   * **Add a waypoint:** Click and drag on the line to insert a bend point; drag to reposition.
   * **Remove a waypoint:** Select it and press `Delete` or `Backspace`, or double-click / `Alt` + click it.
   * **Reset:** Click **Reset waypoints** or double-click the line to restore automatic routing.
   * **Pin:** Use the pin icon to lock the line against automatic re-routing.
2. **Trunk and bus handles:** Drag horizontal trunk or bus segments up/down and vertical segments left/right. They snap to alignment guides; hold `Alt` to disable snapping. Double-click a handle to reset it.
3. **Global routing:** Global **A\* Routing** routes all connectors jointly while respecting **Line padding to cards** and **Parallel line spacing** (under **Zones**, see [Section 2.4.2](#242-sibling-groups-track-routing-and-line-bridges)). The status readout lists routing mode, custom waypoints, and detected bridges.
4. **Level spacing:** Toggle **▤ Levels** to display the generation grid. Drag a level vertically or adjust the gap above it step by step; click reset (showing pixel delta) to return to default. Sub-levels may overlap intentionally. Controls on a group shift the group and its docked cluster forward or backward by one level.
5. **Dock and undock groups:** Use the dock buttons on a group to attach it to its left or right neighbor, or undock it from the cluster.
6. **Split tool:** Activate **✂️ Split** to highlight cut points between cards. Split a group before or after a card, isolate a single card, rejoin split siblings, or group children by spouse (**[I]** / **[II]**). Press `Esc` to exit the tool.
7. **Hide and restore cards:** Hide individual cards from the current design using the hide action on the card; **👁️ Restore … hidden card(s)** brings them all back. The database record stays intact.
8. **Card harmonization:** In the **Cards** tab (**Scale & card harmonization**), **Uniform card size across subtrees** keeps card width and profile consistent between master and all subtrees; when off, each subtree can be tuned independently. **Min. name font size (px)** guarantees readable labels even in dense layouts.

#### What is the result?
You obtain a clean, hand-tuned chart whose manual refinements stay preserved across future recalculations when pinned.

### 2.4.9 Poster Board Composer: Multi-Stem Wall Posters & Stem Panels

#### What does it do?
The **Poster Board Composer** lets you assemble large multi-branch family trees onto a single printable wall poster (e.g., A0). Alongside **Inline** and **Capsule**, any mounted subtree can be displayed as an independent **Stem Panel (`detached_panel`)** with zero cross-poster connector lines.

#### How do I use it?
1. Offload the desired stems via **`🌿 Branches`** or directly from a person card.
2. Open **`🧩 Board Composer`** in the master toolbar:
   * Click **`🧩 Convert all stems to panels`** (or switch individual branches with the **`🧩 Panel`** button). The master overview displays a crisp blue **STEM PANEL** reference capsule while the full branch renders in its own framed card with branch color accent.
   * Optionally disable **Show master overview tree** to print only the stem panels side by side.
   * Enable **Print QR anchors on stem panels** to embed offline vector SVG QR codes (`#rel=<Henry-Code>`) in each panel header (URL synced with *Share & Mobile*).
   * Click **`📐 Arrange panels in grid (Auto-Grid)`** to pack all unpinned panels into a balanced, collision-free grid.
3. Export the entire poster via **`🖨️ Graphics Export`** as SVG, PDF, PNG, or JPG.

---

## 2.5 GEDCOM Import & 3-Way Data Reconciliation

### 2.5.1 Importing GEDCOM Files: New Project vs. Replace

#### What does it do?
Imports family records from other genealogy software (such as Ahnenblatt, Ancestry, MyHeritage, or FamilySearch) using the universal [GEDCOM format](#glossar-gedcom).

#### How do I use it?
1. Click **Import GEDCOM File** in the top-right header.
2. Select your `.ged`, `.gedcom`, or `.gdz` (GEDZIP) file on disk—**GEDCOM 5.5, 5.5.1, 5.5EL, 5.5.5, and 7.0.x** as well as UTF-8, UTF-16, Windows-1252, and ANSEL encodings are detected automatically.
3. Choose the desired import mode:
   * **Create New Project (Separate Tree):** Leaves your active tree untouched and creates a new tree named after the file.
   * **Completely Replace Active Tree:** Clears all records in the active tree and imports the file cleanly.
4. Confirm your choice.

> [!WARNING] No automatic backup when replacing
> Before importing in **Completely Replace Active Tree** mode, LineageGraph does **not** create an automatic backup; existing records are permanently lost. Create a manual snapshot first via **⚙️ Settings** → **Create Backup Now** ([Section 1.6](#16-storage-location-network-drives-backups--date-format)). **Create New Project** mode carries no such risk.

#### What is the result?
All individuals, families (including unmarried partnerships), parent-child links (including pedigree types), alternate names, structured events, negative assertions (`NO`), associations, external IDs, restriction flags (`RESN`), and notes are imported completely.

---

### 2.5.2 The Smart Reconciliation Wizard (Staging & Matching)

#### What does it do?
When you already have data and receive an updated GEDCOM file from a relative, the wizard analyzes all differences in memory before touching your database.

#### How do I use it?
1. Select **Merge into Active Tree (Update / Merge)** in the import wizard.
2. Click **Load Comparison & Preview...**.
3. The engine matches persons by identifiers, names, and vital dates and calculates a match confidence percentage.

#### What is the result?
You get a clear summary showing how many individuals were matched, how many are new, and how many fields have conflicting values.

---

### 2.5.3 Differential 3-Way Merge with Conflict Resolution

#### What does it do?
In the [3-Way Merge](#glossar-3-wege-merge), you retain full field-by-field control: whenever a birth date or death place differs, you decide with one click whether to keep your existing database value or adopt the imported value.

#### How do I use it?
1. Use the filter tabs: *Conflicts Only* or *New Persons*.
2. In the comparison table, view your current database value on the left and the imported value on the right.
3. Toggle each field between **DB** and **Import**.
4. Use bulk actions such as *Adopt All Import Values* to speed up review. *(Note: Records flagged as **Locked (`RESN: LOCKED`)** in your database default all fields to **DB** and are automatically protected from bulk adoption.)*
5. **Extra attributes & notes:** Choose how additional fields (e.g. occupation, religion, notes) are handled: **Keep DB** protects your existing data, **Overwrite (Default)** replaces them with the imported values, and **Append** adds the imported values alongside your existing ones. For **Locked** records, this defaults to **Keep DB**.
6. **Fix a false match:** If the wizard mistakenly matched two different people, click **Unlink match (add as new)** to create the imported person as a new record instead.
7. Deselect any new persons you do not wish to import. **Select all new persons** re-selects them all.
8. **Back up first:** The 3-Way Merge does **not** create an automatic backup. Create a manual backup first via **⚙️ Settings** → **Create Backup Now** ([Section 1.6](#16-storage-location-network-drives-backups--date-format)).
9. Click **Execute Merge Now**.

> [!WARNING] No automatic backup during the 3-Way Merge
> Unlike merging two individual records ([Section 2.7.6](#276-database-cleanup--selective-person-merge)), LineageGraph does **not** create an automatic safety snapshot before executing a **3-Way Merge**. Back up your tree manually with **Create Backup Now** beforehand.

#### What is the result?
The merge executes atomically inside a single transaction, and a summary reports updated persons, new records, and protected parent relationships.

---

## 2.6 Export Center & Chronicle Publishing

### 2.6.1 Exporting GEDCOM Subsets

#### What does it do?
Generates standard-compliant **GEDCOM 7.0** files (`.ged` or compressed **GEDZIP `.gdz`** archive) to share with fellow researchers—either the full tree or a targeted subset preserving all GEDCOM 7.0 structures (alternate names, structured events, associations, external IDs, `RESN`, Sex `X`, and `1 NO MARR` unmarried partnerships).

#### How do I use it?
1. Switch to **📦 Export** and choose the **GEDCOM 7.0 / GEDZIP** tab.
2. Choose the desired **Output Format**:
   * **GEDCOM 7.0 (`.ged`):** Standard UTF-8 text file following the latest GEDCOM 7.0 specification.
   * **GEDZIP 7.0 Archive (`.gdz`):** Compressed GEDZIP package containing `gedcom.ged`.
3. Choose the desired scope:
   * **Entire Family Tree**
   * **All Descendants of a Person** (optionally including spouses)
   * **All Ancestors of a Person**
   * **Selected Person List**
4. Review the export preview/statistics and click **Export GEDCOM File...**.

#### What is the result?
A clean, GEDCOM 7.0 compliant `.ged` or `.gdz` file is saved at your chosen location.

---

### 2.6.2 Exporting Tables as CSV for Excel

#### What does it do?
Exports your person records as a spreadsheet file that opens cleanly in Microsoft Excel, Apple Numbers, or LibreOffice without encoding issues.

#### How do I use it?
1. Open **Table Export (CSV)** in the Export module.
2. Choose the delimiter (**Semicolon `;`** is recommended for European Excel locales, **Comma `,`** for US/international locales).
3. Keep **Include UTF-8 BOM** enabled so accented characters and umlauts display properly in Excel.
4. Review the preview and click **Export CSV File...**.

#### What is the result?
A formatted `.csv` file with resolved plain-text names for parents and spouses is created.

---

### 2.6.3 Exporting Family Tree Images (PNG / JPG / SVG)

#### What does it do?
Exports your styled Design Studio tree as a crisp raster image for poster printing or as a lossless [vector graphic (SVG)](#glossar-svg).

#### How do I use it?
1. Open the **Design Studio Image (PNG / JPG / SVG)** tab.
2. Select your saved Design Studio state.
3. Choose whether to include the **Background Image** and **Level Grid**.
4. Select the file format:
   * **PNG:** Transparent background (ideal for collages).
   * **JPG:** Classic white background.
   * **SVG:** Pure vector graphics (infinitely scalable without quality loss).
5. Pick the resolution: **2x (Print Quality / High-Res)** produces sharp prints for large wall posters.
6. Click **Export Image File**.

#### What is the result?
A print-ready image file in high resolution.

---

### 2.6.4 Generating Print-Ready Book Chronicles with LaTeX

#### What does it do?
For book-binding quality: generates a cleanly structured, multi-page family chronicle using the modern **2+1 file model** for the [LaTeX](#glossar-latex) typesetting system (`pdfLaTeX` and `LuaLaTeX`)—including an optional ancestors chapter, branch overview table, generation indentation, genealogical symbols (`*`, `†`, `≈`, `⚭`, `⚮`, `⚯`), smart genealogical name normalization (birth, married, farm/AKA, call names, and `SPFX` surname prefixes), configurable parent and branch-code notices, and an automatic person & place index (`\index` / `imakeidx`).

The **2+1 model** strictly separates generated data from your own prose:
* **Your master document (default: `main.tex`, renamed files auto-detected):** Defines page layout, document class (`scrbook`, `scrartcl`, `article`), fonts, and index setup. LineageGraph automatically recognizes renamed master `.tex` files in your book folder (e.g. `family_book.tex`) and permanently protects all detected master files from accidental overwrite. Via **Initialize Starter Project (Master `.tex`)…**, LineageGraph can generate a ready-to-compile master file under any custom filename (for `pdfLaTeX` or `LuaLaTeX`).
* **`texte/intros/intro_<branch-name>.tex` (Your chapter introductions):** Optional prefaces for any branch. When first created via LineageGraph, an invisible anchor comment (`% lg-anchor: <ID>`) is written on the first line—so even if you rename a branch later, LineageGraph keeps finding your intro file without overwriting it.
* **`export/` (Automatically synchronized output):**
  * `export/lineagegraph-format.tex`: Conflict-free `\providecommand` macros including documented line-spacing multipliers (`\lgSepDeeperFactor`, `\lgSepSameFactor`, `\lgSepShallowerFactor`, `\lgSepMarriageFactor`) for fine-tuning in your book project.
  * `export/stammfolge.tex`: Book outline with optional branch overview table, automatic inclusion of existing intro files (with optional page break or flowing transition), and all selected branch chapters.
  * `export/stammbaum/stamm_*.tex`: Modular chapter files (`stamm_vorfahren.tex`, `stamm_hauptstamm.tex`, `stamm_<code_slug>.tex`).

#### How do I use it?
1. Open the **Print Format (LaTeX)** tab.
2. Under **Data Source & Lineage**, choose your starting point (**Root Ancestor**, saved **Design Studio** state, or **Other Line**), lineage policy (*Patrilinear*, *Matrilinear*, *Oldest Branch*), and maximum generation depth. Settings are saved automatically per root ancestor.
3. Under **Branches & Sub-Branches**, select which branches to export, assign short codes (`short_code`), or create dedicated intro files (`texte/intros/...`) with one click.
4. Open **⚙️ Appearance & Text Mask** to select a preset or customize layout, name formatting rules, fields, indexes, and optional AST masks—every option in this modal is documented in [Section 2.6.4.1](#2641-appearance--text-mask-latex-in-detail).
5. **Sync book directory (recommended):** Choose your project folder:
   * LineageGraph automatically detects any existing (even renamed) master `.tex` file. If none exists yet, create one under a custom filename via **Initialize Starter Project (Master `.tex`)…**.
   - Run **Sync to `export/`**: new or updated files under `export/` are written (with optional cleanup of obsolete `stamm_*.tex` files), while your master `.tex` file and `texte/intros/` remain untouched. For safety, LineageGraph writes exclusively to valid `.tex` files inside the selected target folder. Alternatively, export a standalone one-shot bundle.

#### What is the result?
A cleanly structured, endlessly updatable LaTeX book project: after adding new ancestors to your database, simply re-sync `export/` and recompile your PDF.

---

#### 2.6.4.1 Appearance & Text Mask (LaTeX) in Detail

Clicking **⚙️ Appearance & Text Mask** opens the configuration modal for your family book layout. It controls both the visual typography and the exact content of every person and partner entry.

##### 1. Window Layout & Live Preview
* **Left column:** Contains all settings (templates, typography metrics, book elements, and Standard or Expert Mode).
* **Right column (Live Preview):** Immediately reflects every change using a realistic sample family excerpt (including call name, farm name, hyphenated surname, multiple marriages, and unmarried partnership) and automatically applies your active app **date format**. Use the toggle in the top right to switch between **Visual Preview** (rendered book page) and **LaTeX Source** (`\genealogieEintrag`, `\genealogieEhe`, `\lgIndexPerson`).

##### 2. Template Management
* **Built-in presets:** Choose from ready-made style profiles, including the comprehensive **Family Book (Alternate Names & DIN Index)** preset (small-caps surnames, genealogical alternate names, parent hints for all entries, leading divorce symbol with semicolon separator, and DIN 5007 indexing).
* **Custom templates:** Use the name field, **Save**, **Save as New (`➕`)**, and **Delete (`🗑️`)** to store custom style profiles permanently in your project without overwriting built-in presets.

##### 3. Genealogical Typography Metrics & Book Elements
* **Generation indentation (`em`):** Controls horizontal indentation per generation level.
* **Entry spacing (`em`):** Sets the base vertical spacing between entries. Fine-tuning for deeper, same-level, shallower generations, and spouse rows is controlled via the documented multipliers (`\lgSepDeeperFactor`, `\lgSepSameFactor`, `\lgSepShallowerFactor`, `\lgSepMarriageFactor`) in `export/lineagegraph-format.tex`.
* **Generation badge:** Displays a compact marker such as `[Gen. 2]` per entry.
* **Person & place index:** Automatically emits `\lgIndexPerson` and `\lgIndexPlace` entries for `imakeidx`/`makeindex`. The person index sorts strictly according to **DIN 5007 Variant 2** (`ä→ae`, `ö→oe`, `ü→ue`, `ß→ss`), places surname prefixes (`SPFX`) after the given name (`Scharffenstein!Karl von`), groups unknown persons at the end under `Unknown`, and **double-indexes** persons with a differing married name (under both birth and married surname).
* **Branch overview table:** Inserts a summary table of all exported branches with page references at the start of `export/stammfolge.tex`.
* **Branch heading style:** Choose between *With code & progenitor* (e.g. `Dülmen Line [12] — Name`) or *Branch name only* (falling back automatically if no custom name is set).
* **Transition after intro files:** Choose whether branch entries start on a fresh page after a chapter introduction (*Page break before entries*) or continue directly below (*Flowing*).

##### 4. Mode Switcher: Standard Mode vs. Expert Mode (AST Mask)
* In **Standard Mode**, configure all output options with dropdowns and checkboxes; the underlying LaTeX masks are compiled automatically.
* In **Expert Mode**, edit the AST formatting masks directly. If you make manual edits and later switch back to Standard Mode, a **confirmation warning** protects your custom masks from accidental overwrite.

##### 5. Standard Mode (All 3 Sections at a Glance)

* **Lineage Code & Name Display:**
  * *Code style:* Square brackets (`[121]`), trailing dot (`121.`), or hidden.
  * *Name style:* *Surname, Given Name*, *Given Name Surname*, or *Surname in Small Caps* (`\textsc{...}`).
  * *Alternate names (call, farm, married names & SPFX):* 3-stage dropdown with a context-sensitive hint right below:

  | Level | Main Person | Spouse / Partner |
  | :--- | :--- | :--- |
  | **Off** *(primary name only)* | Primary name only, no annotations | Primary name only, no annotations |
  | **Compact (Genealogical)** | Italicized call name, quoted nickname, regular `SPFX` before small caps, farm/AKA name (`aka`), differing/hyphenated married names (`married name:` / `m.`) | Birth name + call/nick/farm name/`SPFX`, prior marriages (`wid.`/`div.`), hyphenated and differing married names (`married name:`); standard adoption of the lineage surname is not repeated redundantly |
  | **Detailed (Explicit)** | Identical to *Compact* | Like *Compact*, additionally states adoption of the lineage surname (`m. …`) and, from 1976 onward, an explicitly kept birth name (`keeps birth name`) |

* **Person Fields in Entry:**
  * *Parent hint (`Son/Daughter of …`):* 3-stage dropdown — **Off**, **For multiple marriages / unmarried** (disambiguation only), or **For all entries**. Parent references always use birth names and never create duplicate index entries.
  * *12 toggleable fields:* Vital dates (`*`, `†`), baptism (`≈`), burial (`▭`), occupation, residence, religion, children count, notes, GEDCOM ID (`XREF`), implex notice (pedigree collapse with page reference), branch continuation reference (jump target to split branches), and branch short code (`short_code`).

* **Partner & Spouse Row:**
  * *Automatic symbol mapping:* Marriages automatically use `⚭` (or `⚮` when divorced) and unmarried partnerships (`1 NO MARR`) automatically use `⚯`.
  * *7 options:* Partner vital dates, partner occupation, marriage date & place *(marriage only, `⚭`)*, divorce *(marriage only, `⚮`)*, separation *(unmarried only, `sep. …`)*, lineage cross-reference (if the partner also appears in the tree), and **Leading divorce symbol (`⚮`, marriage only) & semicolon separator** (places `⚮` at the start of divorced rows and separates partner vital dates from marriage details with `;`).

##### 6. Expert Mode (AST Mask Editor)
* **Person entry mask (3 slots):** Dedicated inputs for lineage code (`#3`), name (`#4`), and details (`#5`).
* **Partner & spouse mask:** Controls the layout of each partner row (`{ehepartner}`).
* **Formatting & symbol toolbar:** One-click wrappers (`\textbf`, `\textit`, `\textsc`, `\underline`, `\newline`, `\quad`) plus symbol buttons for `*`, `≈`, `⚭`, `⚮`, `⚯`, and `†`.
* **Variable & condition popovers (`➕` / `⚡`):** Provide all supported tokens—including `{name_formatiert}`, `{rufname}`, `{genannt_name}`, `{adelszusatz}`, `{ehenamen_zusatz}`, `{stamm_kuerzel}`, `{partner_name_formatiert}`, `{partner_namenszusatz}`, `{verbindung_symbol}`, `{partner_nichtehelich}`, `{trennung}`, and `{trennungsdatum}`—alongside conditional blocks (`{if ...}`, `{elseif ...}`, `{else}`, `{endif}`) and shorthand expressions like `{, ?beruf}`, `{, ?scheidung}`, or `{, ?trennung}` that only emit punctuation when the value is non-empty.

---

#### 2.6.4.2 Opening LaTeX Files (.tex) and Typesetting PDFs (e.g. with MiKTeX & TeXstudio)

##### What is a .tex file?
A `.tex` file is a plain-text source document for the **LaTeX** typesetting system. Unlike word processors such as Microsoft Word, LaTeX strictly separates content from layout and calculates margins, typography, hyphenation, and indexes automatically.

To turn your exported folder into a printable **PDF book**, you need two free tools:
1. A **TeX distribution** (the compiler engine, e.g. **MiKTeX** or **TeX Live**).
2. A **TeX editor** (an IDE with source editor and PDF viewer, e.g. **TeXstudio**).

##### Recommended Tools (Free & Open Source)

* **TeX Distribution: MiKTeX**  
  * **What is it?** Provides `pdflatex`, `lualatex`, `makeindex`, and required typesetting packages.
  * **Download:** Free at [miktex.org/download](https://miktex.org/download) (Windows, macOS, Linux).
  * **Key advantage:** Missing packages can be downloaded automatically on first compile (*"Install missing packages on-the-fly"*).
* **TeX Editor: TeXstudio**  
  * **What is it?** Editor with syntax highlighting, document outline, and integrated PDF preview (`Ctrl + Click` two-way sync).
  * **Download:** Free at [texstudio.org](https://www.texstudio.org/).

##### Step-by-Step: From `main.tex` to Finished PDF

1. **One-time setup:**
   * Install **MiKTeX** (enable *"Install missing packages on-the-fly: Yes"*) and then **TeXstudio**.
   * If you generated your starter project for **LuaLaTeX**, set TeXstudio's default compiler under *Options → Configure TeXstudio → Build → Default Compiler* to **LuaLaTeX** (**pdfLaTeX** works out of the box).
2. **Open `main.tex` in TeXstudio:**
   * Always open **`main.tex`** in your project folder (**File → Open…** or `Ctrl + O`), **not** the individual files inside `export/`.
   * `main.tex` automatically includes `export/lineagegraph-format.tex` and `export/stammfolge.tex`, which in turn load your intro files from `texte/intros/` and chapter files from `export/stammbaum/`.
3. **Build PDF and indexes:**
   * Press **`F5`** (*Build & View*). On the first run, MiKTeX may install missing packages automatically.
   * **Tip for Table of Contents & Index:** Run **`F5` 2–3 times** (when indexing is enabled, `main.tex` uses `imakeidx`, or run *Tools → Index* once in TeXstudio).
4. **Customizing & future updates:**
   * Edit prefaces, dedications, fonts, or paper size directly in `main.tex`, and branch introductions in `texte/intros/intro_<branch-name>.tex`.
   * Fine-tune line spacing via `\renewcommand` overrides in `main.tex` so your customizations survive future syncs from LineageGraph.

##### What is the result?
A print-ready **`main.pdf`** is produced alongside `main.tex`, complete with book layout, table of contents, cross-references, person/place index, and genealogical symbols—updatable with one click whenever your database grows.

---

### 2.6.5 Cross-Platform Sharing & Mobile (iOS / Android / PWA)

#### What does it do?
The **📱 Share & Mobile (iOS / Android)** tab is the recommended primary workflow for sharing your family tree **cross-platform, privacy-compliant, and fully interactive** on **iPhone/iPad (iOS Safari), Android (Chrome, Edge, Samsung Internet, Firefox), and Desktop**—completely avoiding the **iOS Quick Look JavaScript restriction** of local `.html` files.

LineageGraph encrypts your exported tree client-side using **AES-256-GCM** (**PBKDF2-SHA256** with 310,000 iterations + Gzip compression) into the compact [`.lgview`](#glossar-lgview) container format and supports two distribution channels with identical features:
1. **Encrypted `.lgview` File (Zero-Server / Messenger & Email):** Share the encrypted file over any channel (e.g., WhatsApp, Signal, Threema, email, AirDrop, or cloud folder) along with the link to the free, **stateless Zero-Knowledge Viewer PWA** (`https://dryanwhitney-hub.github.io/LineageGraph/viewer/`). No family data is ever stored on any server.
2. **Static Web Package (`.zip` for Self-Hosting):** Export the complete Viewer PWA bundled with your encrypted `tree.lgview` as a ready-to-upload `.zip` archive for your own webspace, GitHub Pages, or Cloudflare Pages—delivering a **1-click link experience**.

---

#### 2.6.5.1 Step-by-Step Export Process (2-Stage Workflow)

The UI separates **preview-relevant settings** (left sidebar, live WYSIWYG preview on the right) from **security & sharing details** (compact Export Modal opened on save):

##### Stage 1: Configure Content & Live Preview in the Sidebar
1. Open the **📱 Share & Mobile (iOS / Android)** tab in the Export Center.
2. **Select Root Ancestor:** Pick a defined root ancestor (or expand *Select other person from database*). All central **branch colors** are applied automatically.
3. **Choose Privacy Level for Living Persons (GDPR protection for large family circles):**
   * For **all three options**, LineageGraph displays the exact count of **potentially living persons** directly inside the selector and in the live status hint below; an expandable **📖 Legend** explains the 100-year heuristic and the exact effect of each level:
   * **Living minimal *(Recommended)*:** Individuals without a death entry who are under 100 years old (or estimated living) appear with **given name and surname only**—exact birth/baptism dates, places, occupations, and notes are stripped.
   * **Living anonymized:** Living persons appear as *"Living Person"* without personal details.
   * **Full:** Exports all data unchanged (with an explicit warning showing how many potentially living persons remain unprotected — recommended only for immediate family).
4. **Event Deployment & Expiration *(optional, e.g. for family reunions)*:**
   * **Standard (persistent offline storage):** Recommended for long-term `minimal` or `anonymized` exports.
   * **Event mode with expiration date (`until_expiry`):** Ideal when temporarily sharing the full dataset during a reunion. Key and tree stay cached locally until the chosen timestamp (so external QR camera scans work without re-entering the password) and are automatically purged from `IndexedDB` and Service Worker cache afterwards. The non-PII *My Start* anchor is preserved.
   * **Strict RAM-Only mode (`ram_only`):** Stores neither the tree nor the key in browser storage or the Service Worker cache. Closing the tab discards everything immediately; external QR camera scans prompt for the password again.
   * *Tamper resistance:* Both expiration timestamp and storage mode are stored in the header **and** encrypted inside `payload.meta`.
5. **Titles & Optional Background Image:** Adjust German/English titles and optionally add a background image (e.g., family crest) with an opacity slider.
6. **Inspect Live Preview:** Test the interactive PWA Viewer live on the right in **Desktop** or **Mobile** mode (portrait & landscape)—including branch colors, click behavior, search, *My Start*, and *Relationship Finder*.

##### Stage 2: Encrypt & Save in the Export Modal
6. Click **🔒 Save Encrypted `.lgview` File** or **🌐 Save Static Web Package (`.zip`)** to open the **Export Modal**:
   * **Family Password (AES-256-GCM):** Enter a shared family password or click **🎲** to generate an **international pure-ASCII passphrase** without umlauts or diacritics (e.g., `Amber-River-482`), easy to type on any international smartphone keyboard.
   * **Creator, Contact & Viewer Base URL *(encrypted in export)*:** Optionally enter your name, mobile/messenger number, email address, the Viewer Base URL (default: `https://dryanwhitney-hub.github.io/LineageGraph/viewer/`), and whether to enable the **Feedback Form**. These values are remembered locally in LineageGraph and stored **AES-256-encrypted** inside the export—never exposed in plaintext URL parameters!
7. Click **🔒 Encrypt & Save** and choose the target path.
8. **Copy Invitation Text (Link & Guide) *(optional)*:** Click **📋 Copy Invitation Text (Link & Guide)** to copy a channel-neutral short guide with the Viewer link for any messenger or email. Use the **👁️** preview button next to it to inspect or customize the exact text beforehand; after saving a `.lgview` file, the success banner also offers a direct one-click shortcut.
   > **Security tip:** Share the family password separately (e.g., in a second message or verbally)—it is **never** embedded into the URL.

---

#### 2.6.5.2 Using the `.lgview` File (iOS, Android & Desktop)

Because the central Viewer PWA **stores zero family data on any server**, each recipient opens their `.lgview` file locally. Decryption happens solely in the device's browser memory and can optionally be cached locally (`IndexedDB`):

* **Apple iPhone & iPad (iOS Safari):**
  1. Tap the received **`.lgview` file** in your messenger or email app and choose **Share → Save to Files** (e.g., in *Downloads*).
  2. Open the **LineageGraph Viewer** link in **Safari**.
  3. Tap **📂 Open Family Tree File (`.lgview`)**, pick the saved file, and enter the family password.
  4. **Convenience & Offline Mode:** Keep **Remember on this device** checked (stores a non-extractable WebCrypto `CryptoKey` locally in `IndexedDB`) and add the page via *Share → Add to Home Screen*. From the second visit onward, the tree opens with **1 tap**—and works **100% offline** via Service Worker (e.g., in airplane mode or at family reunions without signal).
* **Android (Chrome, Edge, Samsung Internet, Firefox):**
  1. Save the received **`.lgview` file** to your device (messengers usually save it under *Downloads* / *Documents*).
  2. Open the Viewer link in your browser, tap **📂 Open Family Tree File (`.lgview`)** (the file picker avoids restrictive MIME filters across Android versions and validates the `LGVIEW1` header), and enter the password.
  3. **Android Bonus (`share_target`):** Tap **Install App / Add to Home Screen** in the browser menu. Afterwards, Android lets you open future `.lgview` files directly from any messenger or file manager via **Share → LineageGraph Viewer** in one step!
* **Desktop (Windows, macOS, Linux):**
  1. Open the Viewer link in Edge, Chrome, Safari, or Firefox.
  2. Simply **drag & drop** the `.lgview` file onto the browser window (or click the open button) and enter the password.
* **Managing Multiple Separate Family Trees:**
  * The central Viewer PWA stores multiple distinct `.lgview` trees in parallel (`IndexedDB`, isolated by `treeId`, each with its own key and *My Start* selection). Via **Lock** or the *Saved Family Trees on This Device* list, recipients can switch cleanly between e.g. maternal and paternal trees or remove trees from the device.

---

#### 2.6.5.3 Using the Static Web Package (`.zip`) for Self-Hosting

If you have webspace, GitHub Pages, Cloudflare Pages, or Netlify and want a **1-click link without file picking**:

1. **Unzip:** Extract the `.zip` archive created by LineageGraph. It contains only static files (`index.html`, `tree.lgview`, `manifest.webmanifest`, `sw.js`, `assets/`, `icons/`)—**no PHP, no database, and no backend server required**.
2. **Upload (HTTPS required):** Upload the extracted files to an HTTPS folder on your host (e.g., FTP/SFTP, Cloudflare Pages, Netlify, or GitHub Pages).
   * *HTTPS note:* Offline PWA (`Service Worker`), `WebCrypto`, and camera QR scanning require an **`https://`** origin.
   * *Hosting multiple separate trees:* All paths are relative (`./tree.lgview`), so you can host any number of separate trees in dedicated subfolders (e.g., `https://your-domain.com/family-a/` and `https://your-domain.com/family-b/`).
3. **Share:** Send your family the HTTPS link and share the password separately. Opening the link automatically loads `./tree.lgview` and prompts directly for the family password.
4. **Updating Later:** After adding new research in LineageGraph, generate a fresh `.zip` and overwrite `tree.lgview` (or the folder) at the same URL. The link stays unchanged and everyone automatically sees the latest update on their next online visit.

---

#### 2.6.5.4 All PWA Viewer Features (My Start, Relationship Finder & QR Scanner)

* **Clean Default View & Intuitive Navigation:**
  * On initial load, only the **root ancestor and the first descendant generation** are expanded so even large trees stay readable.
  * **Click on a Name / Entry:** Highlights the person in **red** as the active entry and **expands** the next generation if collapsed (never collapses an open branch). On mobile devices, the tree stays unobstructed—the details drawer opens intentionally via **ℹ️ Personal Details**.
  * **Click on the Left Dot:** Toggles expand/collapse (only the dot collapses an open branch).
  * **Branch Colors & Right-Side Outgoing Anchors:** Connector lines originate cleanly to the right of each parent's name and inherit the branch colors defined in LineageGraph across lines, dots, and branch anchors.
  * Zoom controls (**`+`**, **`−`**, **`⌖` Center**) and the streamlined Desktop toolbar (**`🌳 View ▾`** bundling *Spouses On/Off*, *Isolate*, *+1 Gen.*, *Collapse*; plus **`🧭 My Start`**, **`🔗 Relationship`**, and **`💬 Info & Help`**) work smoothly via mouse and touch.
  * **Mobile View & Fast QR Access:** On smartphones (and in the mobile preview), most controls start collapsed behind **☰ Menu** (a compact 6-action grid plus *Info & Help*, without redundant zoom buttons thanks to native pinch-to-zoom) to maximize tree visibility, while the **📷 QR** button remains prominently accessible with one tap in the top-right corner.
  * **💬 Info & Help (Legend, Export Info, Feedback & Lock):** One unified tabbed dialog houses node symbols (red ring = selected person, filled vs. white dot, green `★` dot for *My Start*, gold relationship path, implex reference), configured **branch colors**, controls & genealogical symbols (`*`, `†`, `⚭`, `⚯`, `[12]`), as well as export date, creator contact, feedback form, and (in standalone mode) **🔒 Lock / Switch Tree**.
* **Person & Spouse Search + Multilingualism:**
  * Searches both persons (name, Henry code, birthplace) and spouses/partners (with role badge and automatic spouse reveal on click).
  * Language selector (`DE`, `EN`, `FR`, `PT`) updates all UI labels and formats all genealogical dates according to the selected locale.
* **🧭 "My Start" Mode:**
  * Each recipient can select themselves once via **🧭 My Start** (persisted locally per tree).
  * Marks your own node with a star (`★`). Whenever the viewer opens, it automatically focuses on this entry showing **one (1) parent generation and one (1) descendant generation** (where available), and displays an instant **relationship banner** in the details drawer when selecting any other person.
* **🔗 Relationship Finder:**
  * Computes the shortest relationship path between any two persons (default: *Me* ↔ selected person), each selected via a **single combined search-and-display combobox** (live suggestions, `✕` clear, and `⇅` swap), identifies the **common ancestor** and localized kinship label (e.g., *2nd cousin*, *Great-aunt*), and can **highlight the full path in the tree**.
* **📷 2D QR Code Scanner & 2-Stage Workflow (Family Reunions):**
  * Tap **📷 Scan QR** (or use the native iPhone/Android camera app) to scan a 2D QR code (e.g., on a name badge). Uses native hardware-accelerated `BarcodeDetector` on Android Chrome/Edge and built-in `jsQR` on iOS Safari/Firefox—fully functional **offline**.
  * **1st scan (own badge, before *My Start* is set):** Focuses the person and displays a compact onboarding banner *“Are you [Name]?”* → 1 tap **“Yes, save as My Start”**.
  * **Subsequent scans (another guest's badge):** Instantly opens the **“How are we related?”** card showing the kinship label, common ancestor, and 1-tap buttons for **“Highlight path in tree”**, **“Person details”**, and **“Scan next QR”** (including married-in partner codes such as `11-1`). The handled URL hash is cleared cleanly so reloading does not re-open the previous scan card.
  * **Open Deterministic Format:** Every QR code is strictly concatenated from the static base URL and the Henry code: **`<Base-URL>#rel=<Henry-Code>`** (e.g., `https://dryanwhitney-hub.github.io/LineageGraph/viewer/#rel=123`). Any external tool (mail merge, Excel, LaTeX, label printer) can generate compatible QR codes simply by concatenating those two parts.
  * *Roadmap note:* Direct export of print-ready **Name Badges & QR Sheets** from within LineageGraph is planned for a future release (indicated in the Export module).
* **📊 Statistics & Facts (Mobile & Big Screen):**
  * Displays key KPIs (**Persons**, **Families**, **Generations**, **Peak Year**), an interactive D3 area chart **“Living Relatives Over Time”**, a color-coded **branch comparison** (click any branch to jump straight into the tree), **records** (oldest ages & largest families), and Top-10 lists for **given names**, **surnames**, and **places**.
  * *Privacy guarantee:* All statistics are computed strictly from the already privacy-filtered tree—under `minimal` or `anonymized`, no protected dates, ages, or places of living relatives are included.
* **💬 Serverless Hybrid Feedback (*Report Correction / Addition*):**
  * A 5-tab modal (*Personal Data* with automatic `Old → New` diff, *Partner*, *Add Child*, *Parents / Gap*, *General*) lets relatives submit updates via **WhatsApp (`wa.me`)**, **Email (`mailto:`)**, **Copy Text** (each embedding a machine-readable `LGPATCH1` block), or as a standalone **`.lgpatch` file**.

#### 2.6.5.5 Browser Kiosk, Update Tickets (`.lgpatch`) & Batch Import into Review Inbox
* **Offline Browser Kiosk for On-Site Displays:** Enable **Browser Kiosk Mode** inside the **Share & Mobile** tab together with an **Admin PIN** and **inactivity timeout**. The exported web package (`.zip`) bundles zero-install local launchers (**`Start-Kiosk.bat`** for Windows & **`Start-Kiosk.command`** for macOS/Linux) that serve the viewer locally on `http://127.0.0.1:8787/` (press `F11` for fullscreen).
* **Local Update Tickets Instead of Live Editing:** Guests submit suggestions via all 5 ticket types (*Person Data*, *Partner*, *Add Child*, *Parents / Gap*, *Note*), stored locally in the browser queue. The **Next Guest** button and inactivity countdown reset the screen cleanly.
* **PIN-Protected Bundle Export:** Click **`🎫 Tickets`** and enter the Admin PIN to export the entire queue as **`kiosk-tickets-YYYY-MM-DD.lgpatch`**.
* **Batch Import into the Review Inbox:** Open the always-accessible **`📥 Inbox`** button in the desktop toolbar to import `.lgpatch` files or pasted WhatsApp/email messages containing `LGPATCH1` blocks (deduplicated automatically). Filter under **`Guest Tickets`**, inspect the side-by-side DB diff, and accept or reject with strict **`RESN: LOCKED`** protection.

### 2.6.6 Event & Printables (QR Name Badges, Table Tents, Correction Cards & Research Gap Poster)

#### What does it do?
The **🎉 Event & Printables** tab in the Export Center creates print-ready **A4/A3 HTML sheets** and an **Excel/Canva CSV** with crisp offline vector QR codes (no external services required):
1. **QR Name Badges:** Personalized branch-colored badges with individual `#rel=<Henry-Code>` QR codes (including married-in partners and automatic implex deduplication), optional blank guest cards with the general Event QR, and CSV registration-list matching.
2. **Table Tents (A5 / A6 folded):** Double-sided tents with event title, large Event-PWA QR code, 3-step scan instructions (*Scan your own badge → Scan other guests → Report updates*), and an optional printed event password (never saved persistently).
3. **Correction Cards (4 per A4 landscape):** A6 dropbox slips with checkboxes matching the **5 ticket types** (*Person data*, *Spouse / Partner*, *Add child*, *Parents / Gap*, *Note*).
4. **Research Gap Poster (A3 / A4):** Pulls open prioritized research gaps grouped by type with branch colors, Henry codes, clear prompts, and write-in space for collaborative gathering.

#### How do I use it?
1. Open **Export** → **`🎉 Event & Printables`**.
2. Choose the document type on the left, review **Event Title**, **Root Ancestor**, and **Viewer Base URL** (synced with *Share & Mobile*).
3. For **Name Badges**, filter by **potentially living**, **branch**, **generation**, and **married-in partners**, or click **`📥 Match registration CSV`** to auto-select registered guests (showing ambiguous or unmatched rows).
4. Review the live preview on the right and click **`🖨️ Print / Save PDF`**, **`💾 Save Print HTML`**, or (for badges) **`💾 Save CSV (Excel / Canva)`**.

---

## 2.7 Research Assistant & Gap Finder

### 2.7.1 Automatic Gap Detection & Genealogical Heuristics

#### What does it do?
The **Research Assistant** scans your family tree for gaps and dead ends using automated [gap heuristics](#glossar-lueckenheuristik). Rather than manually checking thousands of records, it surfaces four key categories:
1. **Missing Parents (`MISSING_PARENTS`):** End points of ancestral lines (both parents or one parent unknown).
2. **Missing Death Record (`MISSING_DEATH`):** Persons born more than the configured maximum age ago (default: 110 years) with no recorded death date.
3. **Missing Vital Places (`MISSING_PLACE`):** Persons with a known birth or death date where the corresponding place is missing.
4. **Notable Child Gaps (`CHILD_GAP`):** Intervals of more than 3.5 years (default) between consecutive siblings or between marriage and first child, often pointing to undiscovered infant deaths.

#### How do I use it?
1. Click **🔍 Research** in the top navigation bar.
2. The summary dashboard shows total detected gaps broken down by status (*Open*, *In Progress*, *Completed*, *Ignored*).
3. Narrow the **Scope** using the top filters:
   * **Entire Tree**
   * **Ancestors / Descendants of Proband:** Switch probands directly via **🌳 Proband:**; when central branches exist, filter further by **🌿 All Branches** (*Include sub-branches* or *Pre-branch only*). Branch badges also appear directly on each person dossier.
   * **Relative to a Selected Person:** *Only selected person*, *Ancestors of selected person*, or *Descendants of selected person*.
   * **Display mode:** Switch between **👥 Grouped by Person** (recommended) and **📑 Flat List**.

#### What is the result?
A prioritized list of actionable research tasks sorted by relevance, allowing independent status tracking for every finding.

---

### 2.7.2 Contextual Research Recommendations & Configurable Online Archive Search

#### What does it do?
Every detected gap provides tailored historical hints (for instance, whether to search civil registry offices after 1874/1876 or earlier church baptism/marriage/burial books).

To avoid clutter, archive search buttons appear **once per person** in a central search bar at the top of each dossier for all portals enabled in Settings:
* **FamilySearch**, **Matricula Online**, **Archion**, **Ancestry**, **MyHeritage**, **CompGen GEDBAS**, **Meyers Gazetteer & GOV**, **Find a Grave**, and **Geneanet**.

#### How do I use it?
* Click any portal in the **🌐 Search in:** bar of a person's dossier.
* Your default browser opens directly with pre-filled search terms (name, place, ±5-year window).

---

### 2.7.3 Person-Centered Research Dossier, Gap Matrix & Batch Actions

#### What does it do?
Finding one church book record often answers birth date, birthplace, and both parents at once. LineageGraph therefore groups every person's findings into a unified **Person Research Dossier**:
* **Completeness Meter:** Shows remaining open gaps (e.g. `⚠️ 2 open / 3 gaps` or `✓ All gaps resolved`).
* **Compact Gap Matrix:** Each gap appears with type badge (`Parents`, `Death`, `Places`, `Child Gap`), concise summary, archive hint, **1-click status selector** (`Open`, `In Progress`, `Completed`, `Ignored`), and expandable **notes & recommendation accordion**.
* **Batch action `✓ Mark All Completed`:** Resolve every open gap on a person in one click.
* **Filter `Hide Completed`:** Focus solely on unresolved research items.

#### How do I use it?
1. Change individual gap statuses directly in the matrix row.
2. Click a row to expand the recommendation and save personal research notes.
3. Click **✓ Mark All Completed** in the dossier header when all gaps for that person are solved.
4. Jump directly to the person via **🌳 Tree**, **📋 Table**, **🔍 Details**, or scope buttons (**🎯 Only This**, **🌿 Ancestors**, **🌱 Descendants**).

---

### 2.7.4 Configuring Thresholds & Research Portals (Settings)

#### What does it do?
Lets you customize heuristic thresholds and choose which online archives appear in your research dossiers.

#### How do I use it?
1. Open **⚙️ Settings** → **Research Assistant**.
2. Adjust thresholds:
   * **Maximum age for presumed death:** Default `110` years.
   * **Minimum interval for child gap:** Default `3.5` years.
3. Toggle research portals (with transparent access badges: 🟢 *Free / Open Access*, 🟡 *Free Account*, 🔴 *Subscription*, 🔵 *Freemium*), narrow the list with **Search portals...** and the filter pills (**All**, **Free**, **Account**, **Freemium**, **Subscription**), or click **↺ Reset to Default**.

---

### 2.7.5 Detecting and Analyzing Isolated Branches (Island Finder)

#### What does it do?
Over time, partial GEDCOM imports or stray archive notes create disconnected "islands": an **[isolated branch (island)](#glossar-isolierter-zweig)** is a single person or connected family group spanning *n* generations with no link to the main tree.

The **Island Finder** diagnoses and visualizes these fragments automatically:
* **Main Tree & Secondary Tree Protection:** Identifies the **Main Tree** (the component containing the active proband, or the largest connected component). Any disconnected component containing another intentionally configured root ancestor is protected as **🌿 Other Family Tree** (no direct delete button and excluded from the warning badge).
* **Accurate Generations & Visual Structure:** Separates true **Root Ancestors** from **Married-in Partners** of later generations and renders every multi-person island as an interactive **layered Mini-Tree**.
* **Categorized Reconnection Suggestions (Main Tree & Island ↔ Island):** Evaluates phonetic/alternate surname variants (such as *Meier/Meyer*), given-name tokens, sex compatibility, places, dates, and GEDCOM associations across both the main tree and other islands, clearly separating:
  * **🔗 Association:** Explicit GEDCOM association link (e.g., godparent or witness).
  * **🔀 Duplicate:** Likely the same real person → *Merge*.
  * **🌿 Relationship:** Plausible generation gap (18–45 yrs) or peer cohort → *Link directly as Parent, Child, or Partner*.

#### How do I use it?
1. Open **🔍 Research** and switch to the **🏝️ Isolated Branches & Islands** sub-tab.
2. Review the 5-column KPI dashboard (*Total Persons*, *Main Tree*, *Isolated Branches*, *Single Individuals*, and the clickable **💡 With Suggestions** counter).
3. **Archipelago Overview Map (`🗺️ Archipelago Map`):** Displays the Main Tree at the center, surrounding islands scaled by size, and dashed **suggestion bridges** (blue = Duplicate, green = Relationship, violet = Association). Click any island bubble to inspect it.
4. **Filter, Sort & Switch View Mode:**
   * Filter by **Branch Type** (including *Other Configured Trees*), **Generation Depth** (*1 Generation (no children)*, `≤ n`, `≥ n`, `= n`), **Status** (*Open*, *All*, *Separate / Ignored*), **💡 With Suggestions Only**, or search text, and sort by size, best match score, depth, earliest year, or name.
   * Switch between **🗂️ Island Inspector** (Master-Detail with mini-timelines per island) and **👤 Single Individuals** (compact table with multi-select batch deletion).
5. **Work inside the Island Inspector:**
   * Set persistent workflow **Status** (*Open*, *Intentionally Separate*, *Ignored*) and add research **Notes**.
   * Explore the interactive **🌳 Structure Preview (Mini-Tree)** and click any person node to open the Details Drawer.
   * Expand **🔍 View Candidate** on any suggestion to compare both individuals side by side with their **1-hop family context** (*Parents, Partners, Children*) and execute context-appropriate actions: direct linking (**`🔗 ... as Parent`**, **`💍 Link as Partner`**), **`🔀 Merge...`**, **`🌳 Open in Family Tree`**, or **`🏝️ Open Target Island`**.
   * Use toolbar actions to jump to the **🌳 Tree**, filter the **📋 Table** to the exact branch member set (with a clearable filter pill), run **🔬 Analyze Gaps** across the entire island component, or safely **🗑️ Delete** (with automatic `.bak` backup).

---

### 2.7.6 Database Cleanup & Selective Person Merge

#### 1. Safely Deleting Persons and Branches
* Both the Research Assistant (**🗑️ Delete Branch**) and the Details Drawer (**🗑️ Delete**) let you permanently remove entries.
* **Automatic safety snapshot (`.bak`):** Before executing any deletion, LineageGraph creates a timestamped SQLite backup (`<tree>_delete_<timestamp>.db.bak`).
* **Two-step dialog & cascade cleanup:** Protected by a 2-step confirmation modal (default focus on *Cancel*) with automatic cleanup of parent-child links, marriages, events, Henry codes, and empty families.

#### 2. Selectively Merging Records (Merge Mask)
When two records represent the same real person, consolidate them via the Merge Mask:
* **Open:** From a candidate preview card (**🔀 Merge...**) or from a person's Details Drawer (**🔀 Merge...** → search & select partner).
* **Swap roles (`⇄ Swap Roles`):** Flexibly choose which entry stays as **Target** and which is dissolved as **Source**.
* **Field-by-field selection:** Pick via radio pills for given name, surname, sex, birth date/place, and death date/place whether to keep Target or adopt Source.
* **Parents, Spouses & Events:** Choose parent family source, decide whether shared spouses are merged or kept separate, and check which events to transfer.
* **Audit note & safety:** Automatically generates a revision note documenting the dissolved source ID and discarded values, and creates a `.bak` backup before executing atomically.

---

## 2.8 Statistics & Genealogical Analytics

### What does it do?
The **📊 Statistics** view analyzes your active family tree quantitatively and visualizes demographics, family structures, frequent names/places, data quality, and pedigree collapse (implex) in interactive D3 charts.

### How do I use it?
1. Switch to **📊 Statistics** in the top navigation bar.
2. Use the top **filter bar** to focus your analysis:
   * **Proband & Branch:** Entire tree or descendants of a selected root ancestor; when branches are defined, a hierarchical **Branch Filter** (*All Branches*, *Include Sub-Branches*, *Pre-Branch Only*) appears.
   * **Sex:** All, Male, Female, or Other (`X`).
   * **Period (`From` – `To`):** Filter by birth years.
   * **Exact dates only:** Excludes approximate dates (`ABT`, `BEF`, `AFT`, etc.).
   * **Family grouping:** Group by parent couples or individuals.
3. Switch across the five analysis tabs:
   * **Demographics & Lifespan:** Life expectancy, age distribution, births/deaths by century, mortality spikes, sex ratio (with cross-link to the Seasonality Polar Rose), and **Living Relatives Over Time**:
     * **Timeline & Sampling Step:** Displays simultaneously living relatives per reference year (`1`, `5`, or `10`-year steps) with KPI cards for *Simultaneous Peak*, *Verified* (plus assumed alive `< 100 yrs`), *Estimated*, and *Excluded* (clickable to review missing dates).
     * **Strict vs. Estimated Mode:** *Strict* counts only persons with verified vital dates (or born within the last 100 years); *Estimated* transparently supplements missing dates using century adult lifespan averages, event brackets, and GEDCOM bounds (`BEF`/`AFT`/`BET`).
     * **Stacking & Focus Person:** Stack by *Total* (Verified vs. Estimated), *Sex*, *Age* (Children `< 15`, Adults `15–64`, Seniors `65+`), or *Branch*. Optionally pick a **Focus Person** to analyze only their contemporaries within configurable **kinship degrees 1–5** (optionally *incl. spouses*). Clicking any year or KPI card opens the drilldown person list complete with age and estimation context.
   * **Families:** Children per family, marriage ages, spouse age differences, marriage durations, and generational spans (with cross-link to the Seasonality Polar Rose).
   * **Names, Places & Occupations:** Most frequent given names, surnames, birth/death/marriage places, occupations, and place mobility (with direct links to the Streamgraph and Migration Sankey).
   * **Structure & Data Quality:** Completeness of vital dates and places, a **pedigree collapse (implex) table** by generation, and—when a root ancestor is selected—a **Branch Comparison Table** (direct vs. total persons, completeness, average lifespan per branch).
   * **✨ Visual Analytics:** Eight interactive D3 visualizations with unified click drilldown:
     * **Ancestor & Descendant Sunburst:** 360° circle or 180° fan chart with color modes (*Implex*, *Completeness*, *Lifespan*, *Branch*, *Generation*), configurable depth (4–8), and subtree focus via double-click.
     * **Seasonality Polar Rose:** Combined 12-month radial chart for births, marriages, and deaths (absolute counts or relative %).
     * **Lifespan Heatmap:** 2D matrix of *Birth Century × Lifespan Class*.
     * **Name & Place Streamgraph:** Temporal flow of top surnames, given names (with sex filter), and birthplaces across centuries.
     * **Migration & Occupation Flow (Sankey):** 3-column place migration (*Birth Place → Marriage Place → Death Place*, optionally excluding same-place stayers) and 2-column occupation inheritance (*Parent Occupation → Child Occupation*).
     * **Marriage Alliances (Chord Diagram):** Interconnections between surnames or places (Top 6 / 10 / 14).
     * **Hierarchical Circle Packing:** Zoomable nested circles (*Place → Surname* or *Surname → Given Name*).
     * **Family Cluster Network (Force Graph):** Interactive force-directed layout with pan/zoom and node dragging for surname clusters or person networks.
4. **Drilldown:** Click any bar, line point, or table row (including branch rows) to inspect the matching individuals in the side panel and jump directly to their details or table row.

### What is the result?
You gain immediate quantitative insight into historical family patterns and can jump straight to data-poor records for further research.

---

## 2.9 AI Integration: AI Layout, MCP Server, Suggestion Basket & Local AI

LineageGraph supports three ways to integrate AI tools. All three share one core rule: **your personal data never leaves your computer unprotected, and no AI can ever modify your core records without your explicit approval.**

| Path | Purpose | Section |
| :--- | :--- | :--- |
| **AI Layout Exchange** | Arrange large family trees in Design Studio inside custom outer shapes | [2.9.1](#291-ai-layout-exchange-zero-pii-for-large-trees--outer-shapes) |
| **Local AI (Ollama)** | Run AI models completely locally on your own computer | [2.9.2](#292-setting-up-local-ai-ollama) |
| **MCP Server** | Let AI assistants analyze gaps, duplicates, and drafts safely | [2.9.3](#293-mcp-server-client-profiles--tools) to [2.9.6](#296-access-log-audit-log--emergency-stop) |

### 2.9.1 AI Layout Exchange (Zero-PII) for Large Trees & Outer Shapes

#### What does it do?
Enables AI-assisted placement of very large family trees (300–1,000+ persons across multiple branches) into predefined or AI-generated outer shapes (such as one or several differently sized tree silhouettes) using external or local AI tools—**without exposing personal data**. In the default *Strict Zero-PII* mode, LineageGraph exports only locally measured card dimensions, tree topology, outer contours, and opaque pseudonym tokens (`n1`, `g1`, `st1`, `z1`, `e1`) as `.lgai.json` (optionally paired with an anonymized wireframe PNG for Vision models, a wireframe SVG, and an AI instruction prompt). Once optimized, the file is validated and re-imported locally to populate all real person records.

**Prerequisites by usage mode:**
* **Cloud Coding Agent (`Strict Zero-PII` only):** Account for a coding-capable AI service (e.g., Claude, ChatGPT/Codex, Gemini/Antigravity, Mistral, or Cursor); **Python 3.10+** (`shapely`, `networkx`, `numpy`, `scipy`) is recommended for large trees.
* **100 % Local Offline AI (direct in LineageGraph):** Locally installed **Ollama** (`http://127.0.0.1:11434`, local port configurable) with a curated European/US model (e.g., Mistral Small 3.1, Devstral, Gemma 4, Phi-4, or Mistral 7B). For Vision-capable models (e.g., Gemma 4, Mistral Small 3.1), LineageGraph optionally attaches a strictly zero-PII wireframe PNG for visual assessment. The decoupled `.lgai.json` file workflow remains engine-independent and works with any external or local tool.
* **AI Background Images & Contour Masks (optional):** Local **ComfyUI**, image AIs, or vector graphics tools (e.g., Inkscape) using the exported `.lgai.wireframe.png` / `.lgai.wireframe.svg`.

#### How do I use it?
1. Open the left inspector in Design Studio, switch to the **✨ Layout & AI** tab, and click **📤 Export Bundle…** in the **🤖 AI Layout Exchange (Zero-PII)** card.
2. Keep **Strict Zero-PII (Default)** for external/online AIs, choose the desired dimension rounding (4 px recommended), and toggle companion files (`.lgai.wireframe.png`, `.lgai.wireframe.svg`, and `.lgai.prompt.md`).
3. Optionally open **👁️ Show Live Payload Preview** and use the built-in self-check search box (searching a real surname returns `0 matches`). Click **Re-roll tokens** to clear the document's local pseudonym map and generate fresh pseudonyms on the next export.
4. Save the bundle and optimize it externally or locally (e.g., via a coding agent or `optimize_lgai.py`); you can repeat this roundtrip iteratively as many times as needed.
5. Click **📥 Import AI Layout…**, select the updated `.lgai.json`, review the dry-run validation report (overlaps, contour containment, crossings, protected pins, optional PNG background image), and click **✨ Apply Layout & Populate Real Data**.
6. **Import PNG Contour Masks as Vector Target Zones:** Inside *Advanced: Import / Export SVG & PNG Contour Masks* in the **✨ Layout & AI** tab, click **🖼️ Import PNG Contour Mask** to locally vectorize any PNG silhouette (alpha transparency or clear light/dark contrast) into a scalable polygon target zone.

#### What is the result?
All cards, outer shapes, edge waypoints, and optional AI PNG background images appear immediately with real person data in Design Studio. Manually pinned items (`📌`) remain untouched, an automatic Undo snapshot lets you revert with `Ctrl+Z`, and newly added descendants continue to be routed live by the built-in edge router. Sharing the full project via `.lgproj` includes the complete finished design for the recipient (with zero AI setup needed and without exporting your local pseudonym map).

* **Direct Local AI Execution via Ollama (127.0.0.1):** Setup, hardware detection, and model selection are detailed in [Section 2.9.2](#292-setting-up-local-ai-ollama). Whenever Ollama is reachable locally, Design Studio's **✨ Layout & AI** tab unlocks the **🔒 Direct Local AI** prompt card for iterative natural-language adjustments—optionally enhanced with the anonymized wireframe PNG on Vision models (with automatic text-only fallback; no Python required). External internet or LAN hosts are strictly blocked in code.
* **Modular Building-Block Workflow (Single Branch → Master):** For very large families, you can first optimize individual branches in isolation (Subtree Mode) via file exchange or direct local AI, and then mount them into the master chart—saved subtree edge waypoints automatically shift in sync with the mounted subtree. When subsequently optimizing the master chart, enable **🧱 Treat embedded subtrees as rigid blocks** in the export dialog or direct local AI card so each pre-optimized branch remains untouched inside and is positioned/scaled only as a whole block in the master.
* **Lossless Vector Print Export Preserved:** Raster PNG is used exclusively for Ollama Vision / external AI exchange and optional backgrounds. For final **large-format printing (e.g., A0 / posters)**, LineageGraph's graphic exporter continues to produce **lossless vector SVGs** for all cards, typography, connector lines, arrows, line bridges, and target contours.

---

### 2.9.2 Setting Up Local AI (Ollama)

#### What does it do?
Lets you run AI models completely on your own computer using the free **Ollama** engine. The connection is technically restricted to loopback (`127.0.0.1`): LineageGraph blocks any internet or LAN endpoints. Local AI powers direct layout optimization ([Section 2.9.1](#291-ai-layout-exchange-zero-pii-for-large-trees--outer-shapes)) and **Local (Ollama)** MCP client profiles ([Section 2.9.3](#293-mcp-server-client-profiles--tools)).

#### How do I use it?
1. Open **⚙️ Settings** → **Local AI**.
2. **Check hardware:** Under **Hardware Detection & Recommendation**, LineageGraph shows your GPU (VRAM), RAM, and free disk space for models. Click **Re-check** to refresh. Under about 6 GB of dedicated VRAM, local models run slower on the CPU.
3. **Provide Ollama:** Under **Ollama (local on 127.0.0.1)**, click **Check Connection**. If unreachable, click **Start Ollama now**, install via **Install Ollama via winget** (with confirmation), or open the official download page. Use **Default (:11434)** to reset the port.
4. **Choose & pull a model:** The **Curated Model Catalog (EU & US)** shows models with origin flags, variant selectors, **Fits hardware** / **VRAM tight** hints, and **Recommended** badges. Click **Pull** to download (cancelable via **Cancel download**); if free disk space is insufficient (model size + 2 GB buffer), a notice appears. You can also pull custom tags via **Pull custom Ollama model**; if a tag appears to come from outside Europe/US, a warning is shown.
5. **Activate a model:** Pick the desired model under **Active Local Model** or click **Use** next to any installed model. Remove unused models with **Delete selected model locally** after confirmation.

#### What is the result?
The selected model becomes available in Design Studio's **🔒 Direct Local AI** panel ([Section 2.9.1](#291-ai-layout-exchange-zero-pii-for-large-trees--outer-shapes)) and for local MCP client profiles. If Ollama is offline, decoupled file exchange remains available.

---

### 2.9.3 MCP Server, Client Profiles & Tools

#### What does it do?
The **MCP Server** is an optional interface letting an AI assistant (such as Claude Desktop or Antigravity) analyze your family tree: find gaps, check plausibility, spot duplicates, or prepare chronicle drafts. It enforces a strict security model:
* **Off by default.** No network port is open until you start it manually.
* **Local only.** The server binds exclusively to your own computer (`127.0.0.1`).
* **Profile & token required.** Every client gets its own profile and access token. Profiles and tokens are stored outside your family tree database, so they never enter backups, `.lgproj` bundles, or shared network folders.
* **Core data is never directly writable.** Every AI change proposal lands in the **AI Suggestion Basket** ([Section 2.9.5](#295-ai-suggestion-basket-human-in-the-loop)).

#### How do I use it?
1. Open **⚙️ Settings** → **MCP Server**.
2. **Create a profile:** Under **Create New Client Profile**, enter a name (e.g. *Claude Desktop / Antigravity*), pick **Cloud-safe** (online service) or **Local (Ollama)**, and enable only the needed capabilities:
   * **Write design layout**
   * **Append research hints**
   * **Staging proposals (`ai_draft`)**
   * **Local media/scans (Tier 3 only)**
   Click **Create Profile**. The data exposure level is governed by the [Privacy Tiers](#294-privacy-tiers-tier-0-to-tier-3).
3. **Save the token:** The **One-Time Token** is displayed only once and never stored in plaintext. Click **Copy Token** immediately, or use **Copy mcpServers JSON** for your client configuration. If lost, click **Rotate Token** to issue a new token and invalidate the old one.
4. **Start the server:** Set **Port (127.0.0.1)** (≥ 1024) and click **Start MCP Server** (requires at least one active profile). **Start automatically on app launch** defaults to *off*.
5. **Monitor status:** While running, the header shows a green **MCP active (:Port)** pill. Clicking it opens MCP Settings; **Stop** shuts the server down.
6. **Manage profiles:** Profiles can be disabled, edited, or deleted in two steps (**Confirm Delete**).

**What can an AI assistant do?** The summary below groups available tasks by domain. What a client may actually access depends on its profile, capabilities, and privacy tier.

| Domain | Task | Effect on your data |
| :--- | :--- | :--- |
| Help & Context | Query User Guide (DE/EN), use-case playbooks, app troubleshooting, UI glossary, and active profile capabilities (incl. MCP Resources); general domain/legal rules point to current online sources | read-only (Tier 0, Zero-PII) |
| Design Studio | List designs, fetch anonymized layout envelope and wireframe image | read-only |
| Design Studio | Validate a layout solution (dry run) and apply it | apply requires **Write design layout** |
| Overview | Anonymized tree summary statistics | read-only |
| Research | List open gaps and isolated branches without real names | read-only |
| Research | Append a research hint to an existing task (tagged as AI draft; existing notes remain untouched) | requires **Append research hints** |
| Quality | Plausibility scan for biological/chronological contradictions; find probable name duplicates | read-only |
| Kinship | Find the shortest relationship path between two persons | read-only |
| Staging | Submit extracted records (e.g. church-book transcriptions), field fixes, and duplicate pairs; list own proposals | stored in suggestion basket; requires **Staging proposals** |
| Chronicle | List branches and branch dossiers for biographies; submit chapter drafts | drafts go to suggestion basket only; existing `.tex` files are never overwritten |
| Media | List metadata and contents of local scans | **Local (Ollama)** profiles on **Tier 3** with **Local media/scans** only |

#### What is the result?
Your AI client connects locally and receives only what its profile allows. Every request is recorded in the [Access Log](#296-access-log-audit-log--emergency-stop).

---

### 2.9.4 Privacy Tiers (Tier 0 to Tier 3)

#### What does it do?
Each client profile is assigned a **privacy tier** controlling how much data an AI assistant may see. Instead of real names, the AI receives stable **pseudonym tokens** (e.g. `p1`, `f1`, `b1`) that can only be mapped back to real persons inside your local database.

| Tier | Contents | Available for |
| :--- | :--- | :--- |
| **Tier 0 · Zero-PII** | Layout structure, card sizes, and anonymous tokens only (Design Studio) | Cloud-safe and local profiles |
| **Tier 1 · Anonymized** | Aggregated metrics without names, places, exact dates, notes, or media | Cloud-safe and local profiles |
| **Tier 2 · Pseudonymized** | Persons and families with pseudonyms; no real names, day-level dates, or notes; coarse region only | Cloud-safe and local profiles |
| **Tier 2b · Historical** | Clear data exclusively for long-deceased or very old persons; no notes and no restricted records | Cloud-safe profiles **with explicit opt-in only**, plus local profiles |
| **Tier 3 · Local Full** | Full read access to your local data, optionally including media and scans | **Local (Ollama)** profiles only |

#### How do I use it?
1. Choose the tier when creating or editing a profile ([Section 2.9.3](#293-mcp-server-client-profiles--tools)).
2. For a Cloud-safe profile on **Tier 2b**, confirm the **explicit opt-in**. It releases historical clear data for this profile (birth more than 110 years ago or death more than 30 years ago, with no notes and no `RESN` restriction). The profile cannot be saved without confirmation.

> [!IMPORTANT] Restriction flags always apply
> Persons marked **Private** or **Confidential** ([Section 2.1.6](#216-audit-proof-change-tracking)) as well as persons for whom legal retention periods have not clearly expired (living, recently deceased, or ambiguously dated individuals) remain hidden from Cloud-safe profiles. Even locally, private/confidential records stay protected by default. Classification is deliberately conservative and does not replace legal advice.

#### What is the result?
An AI sees at most what the selected tier permits. Every entry in the access log records how many records were returned and how many were held back.

---

### 2.9.5 AI Suggestion Basket (Human-in-the-Loop)

#### What does it do?
Every change proposal submitted by an AI is initially stored as an **unreviewed draft** in the **AI Suggestion Basket**. Your core records change only after you explicitly approve an item. Every entry carries the **AI draft (unreviewed)** badge.

Four proposal types exist:
* **Transcription Extract:** person records extracted from sources (e.g. church books).
* **Field Correction:** proposed change for a single field on a person or family.
* **Duplicate Candidate:** two entries that likely represent the same person.
* **Chronicle Draft:** text draft for a chapter of your family book.

#### How do I use it?
1. Open proposals appear as the **AI Suggestion Basket (n)** badge in the header. Click it to open **AI Suggestion Basket (Human-in-the-Loop)**.
2. Review each item. For corrections, the diff table shows **Target Field**, **Current**, and **Proposed**.
3. Decide:
   * **Accept:** Applies the change and updates the record's last-modified timestamp ([Section 2.1.6](#216-audit-proof-change-tracking)).
   * **Reject:** Discards the proposal without touching your data.
   * **Open in Merge Dialog:** For duplicate candidates, opens the merge mask ([Section 2.7.6](#276-database-cleanup--selective-person-merge)) so you can merge selectively.

> [!NOTE] Locked records
> If the target record carries the **Locked** write-protection flag, the dialog displays a warning and blocks acceptance. Unlock it deliberately first if you wish to apply the change ([Section 2.1.6](#216-audit-proof-change-tracking)).

#### What is the result?
You keep full control: nothing an AI proposes alters your dataset without explicit approval. Approved chronicle drafts can be copied into your chapter introductions ([Section 2.6.4](#264-generating-print-ready-book-chronicles-with-latex)).

---

### 2.9.6 Access Log (Audit Log) & Emergency Stop

#### What does it do?
LineageGraph logs every access from an MCP client locally and lets you shut down the server instantly at any time.

#### How do I use it?
1. **Inspect accesses:** In the **MCP Server** tab, **Local Access Log (Audit Log)** lists **Timestamp**, **Client**, **Tool**, **Tier**, **Returned / Protected**, and **Status**. Click **Refresh** to reload.
2. **Export:** Save the log to disk as JSON or CSV.
3. **Clear:** Click **Clear** and then **Confirm Clear** to remove all entries.
4. **Stop:** **Stop** closes the port. **Stop MCP (Emergency Stop)** terminates the server immediately and disables auto-start.

#### What is the result?
You can audit exactly which client received which data at any time and revoke access immediately. For the complete end-to-end workflow, see [Section 4.6](#46-ai-assistance-via-mcp-server-and-suggestion-basket).

---

# Chapter 3: Practical Tips, Safeguards & Best Practices

## 3.1 The Two-Step Safeguard Against Data Loss
Deleting a family tree accidentally could wipe out years of research. LineageGraph therefore protects you in three ways:
1. **Two separate hurdles:** A family tree is never deleted with a single click—you must explicitly confirm in two consecutive dialogs.
2. **Cancel takes priority (Autofocus):** In both dialogs, **Cancel** is highlighted and focused by default so pressing `Enter` or `Space` by reflex immediately cancels.
3. **Isolated storage:** Each family tree lives in its own `.db` file; deleting one never affects any other tree.

> [!WARNING] Limits of automatic backups
> Automatic safety backups are created only before deleting persons or branches (**Pre-Delete**), before merging individual records (**Pre-Merge**), and before restoring a backup (**Pre-Restore**). **No** automatic backup is created before a **GEDCOM import in "Completely Replace Active Tree" mode** or before a **3-Way Merge**. Always run **Create Backup Now** first ([Section 1.6](#16-storage-location-network-drives-backups--date-format)). Furthermore, a tree currently open on another computer on the network cannot be deleted ([Section 1.6.1](#161-network-drives--multi-user-collaboration)).

---

## 3.2 Why Protection Against Kinship Loops Is Essential
When entering data manually, a slip of the mouse can happen easily—accidentally picking a great-grandfather's grandson as his father.
* **The risk:** Without protection, genealogy software can enter infinite loops during generation calculations and crash.
* **LineageGraph's solution:** Before saving any parent assignment, the backend checks the entire ancestor graph and blocks circular assignments immediately with a clear error message.

---

## 3.3 Safe Handling of Person Matches During a Merge
When merging new GEDCOM data into an existing tree, follow these best practices:
* **Back up first:** The 3-Way Merge does not create an automatic backup. Create a manual snapshot with **Create Backup Now** and optionally export a GEDCOM backup before running a large merge.
* **Use the Conflicts filter:** Filter by *Conflicts Only* first and inspect differing dates or places carefully to decide which source is more reliable.
* **Welcome additions:** Empty fields in your database are filled automatically from the import without risking existing records.

---

## 3.4 Recommended Workflows for Family Research

1. **Structured Start:**
   * Create a separate family tree project for each major independent line.
   * Define your earliest known founding ancestors as **Root Ancestors** early on to benefit from automatic Henry numbering.
2. **Efficient Data Entry:**
   * Use **Table View** with **Edit Mode** for fast transcription from vital records.
   * Use the **Interactive Family Tree Canvas** for visual verification and spotting missing links.
3. **Sharing Results:**
   * For effortless family sharing: share your tree via **Share & Mobile (iOS / Android)** as an encrypted **`.lgview` file** or static **PWA web package (`.zip`)**—relatives can browse directly on phones, tablets, or desktops.
   * For milestone birthdays or reunions: design a crest poster in **Design Studio** and export high-resolution **PNG** or **SVG** artwork for printing.

---

## 3.5 Keyboard Shortcut Reference

All keyboard shortcuts in LineageGraph at a glance. On macOS, `⌘` replaces `Ctrl`. Inside text inputs, Design Studio undo/redo shortcuts are intentionally inactive so normal typing is unaffected.

### Design Studio

| Shortcut | Action | See |
| :--- | :--- | :--- |
| `Ctrl + Z` | Undo last edit | [2.4.5](#245-creating-opening-saving-and-sharing-design-states) |
| `Ctrl + Y` or `Ctrl + Shift + Z` | Redo undone edit | [2.4.5](#245-creating-opening-saving-and-sharing-design-states) |
| `Esc` | Cancel active zone drawing / exit drawing tool; clear waypoint selection; exit Split tool; otherwise clear selection | [2.4.7](#247-target-zones-auto-placement--reviews), [2.4.8](#248-fine-tuning-waypoints-levels-docking--harmonization) |
| `Enter` | Finish polygon target zone (3+ points) | [2.4.7](#247-target-zones-auto-placement--reviews) |
| `Delete` or `Backspace` | Delete selected waypoint | [2.4.8](#248-fine-tuning-waypoints-levels-docking--harmonization) |
| `Alt` + click card in subtree container | Select single card instead of container | [2.4.6](#246-hierarchical-master-and-subtree-layouts-branch-designs) |
| `Alt` + drag | Move single card inside subtree container; disable snapping while dragging connector handles | [2.4.6](#246-hierarchical-master-and-subtree-layouts-branch-designs), [2.4.8](#248-fine-tuning-waypoints-levels-docking--harmonization) |
| `Alt` + click waypoint | Remove waypoint | [2.4.8](#248-fine-tuning-waypoints-levels-docking--harmonization) |
| Double-click | Close polygon; reset waypoints/handles; open subtree in isolated studio | [2.4.6](#246-hierarchical-master-and-subtree-layouts-branch-designs), [2.4.8](#248-fine-tuning-waypoints-levels-docking--harmonization) |

### Dialogs (Modals)

| Shortcut | Action |
| :--- | :--- |
| `Esc` | Closes or cancels the open dialog (e.g. delete tree/person, merge picker, person merge, Settings, **What's New**). Blocked while an update download is in progress. |
| `Enter` / `Space` | Triggers the focused button—in delete dialogs this is always **Cancel** ([Section 3.1](#31-the-two-step-safeguard-against-data-loss)). |
| `Arrow Up` / `Arrow Down`, `Home` / `End` | Navigate the language selector ([Section 2.3.5](#235-switching-languages-german--english--french--portuguese)); `Enter` selects, `Esc` closes. |
| `Esc` while dragging a table column | Cancels column reordering ([Section 2.3.1](#231-using-the-interactive-data-table)). |

### User Guide Window

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + F` | Focuses the **Search User Guide** input and selects its text |
| `Enter` | Next match |
| `Shift + Enter` | Previous match |
| `Esc` in search input | Clears the search |

> [!NOTE] Note about `F5`
> `F5` (*Build & View*) and `Ctrl + Click` are shortcuts of your TeX editor, not LineageGraph ([Section 2.6.4.2](#2642-opening-latex-files-tex-and-typesetting-pdfs-eg-with-miktex--texstudio)). Inside the User Guide window, use the toolbar controls for font size, Table of Contents, guide language, and **Print / PDF**.

---

# Chapter 4: Practical Workflows (End-to-End Procedures)

Chapters 1 through 3 explain each feature individually. This chapter shows how to combine multiple features into complete end-to-end workflows without repeating button-level instructions; links jump straight to the relevant reference sections.

| Workflow | Typical scenario |
| :--- | :--- |
| [4.1 Data Cleanup After a GEDCOM Import](#41-data-cleanup-after-a-gedcom-import) | You imported an external or legacy GEDCOM file and want a verified dataset. |
| [4.2 Modular Multi-Volume Family Book](#42-modular-multi-volume-family-book) | You are planning a printed book spanning several lineages or volumes. |
| [4.3 Collaborative Research on a Network](#43-collaborative-research-on-a-network) | Multiple people maintain the same tree on a NAS or file server. |
| [4.4 From Dataset to Wall Poster](#44-from-dataset-to-wall-poster) | You want a print-ready chart with a crest for a family reunion. |
| [4.5 AI-Assisted Layout for Large Trees (Zero-PII)](#45-ai-assisted-layout-for-large-trees-zero-pii) | A very large dataset should be fitted into an outer shape without exposing personal data. |
| [4.6 AI Assistance via MCP Server and Suggestion Basket](#46-ai-assistance-via-mcp-server-and-suggestion-basket) | An AI assistant should detect gaps, duplicates, and issues without modifying core records directly. |

---

## 4.1 Data Cleanup After a GEDCOM Import

### Goal & Use Case
Importing a GEDCOM file from another program or relative often introduces duplicates, disconnected subtrees, inconsistent spellings, implausible links, and missing vital dates. This workflow takes you from safe import through cleanup to a verified, protected, and backed-up dataset.

### Involved Modules & Prerequisites
- **Import Wizard** and **3-Way Reconciliation** ([Section 2.5](#25-gedcom-import--3-way-data-reconciliation))
- **Research** with Gap Finder and Island Finder ([Section 2.7](#27-research-assistant--gap-finder))
- **Table** in Edit Mode and **Details Panel** ([Section 2.1.2](#212-bulk-table-editing-in-edit-mode), [Section 2.3.3](#233-the-entry-details-panel-inspector))
- **Statistics**, **Quality & Structure** tab ([Section 2.8](#28-statistics--genealogical-analytics))
- **Settings** for backups and root ancestors ([Section 1.6](#16-storage-location-network-drives-backups--date-format), [Section 2.2.1](#221-managing-root-ancestors-probands--central-branches--sub-branches))
- Prerequisite: your `.ged`, `.gedcom`, or `.gdz` file is available locally and you know whether it represents a standalone dataset or an update to an existing tree.

### Step-by-Step Workflow
1. **Back up the starting state:** Create a snapshot via **⚙️ Settings** → **Storage & Data** → **Create Backup Now** ([Section 1.6](#16-storage-location-network-drives-backups--date-format)), and optionally export a GEDCOM copy ([Section 2.6.1](#261-exporting-gedcom-subsets)).
   * *Note:* Automatic backups run only for deletions, individual person merges, and restores. Neither **Completely Replace Active Tree** nor **Execute Merge Now** creates an automatic backup.
2. **Choose import mode:** Click **Import GEDCOM File** ([Section 2.5.1](#251-importing-gedcom-files-new-project-vs-replace)).
   * For a standalone external dataset, pick **Create New Project (Separate Tree)** so your existing tree remains untouched while you clean up.
   * For an updated version of an existing tree, pick **Merge into Active Tree (Update / Merge)** and continue with step 3.
3. **Review differences instead of blindly accepting (merge only):** After **Load Comparison & Preview...**, review **Conflicts Only** and **New Persons** first ([Section 2.5.2](#252-the-smart-reconciliation-wizard-staging--matching), [Section 2.5.3](#253-differential-3-way-merge-with-conflict-resolution)). Decide field by field between **DB** and **Import**, choose how extra attributes and notes are handled (**Keep DB**, **Overwrite**, or **Append**), and unlink false matches with **Unlink match (add as new)**.
   * *Note:* Records marked **Locked** default to **DB** and are skipped by bulk adoption ([Section 2.1.6](#216-audit-proof-change-tracking)). Lock verified records before merging.
4. **Set root ancestors:** Define the earliest founding ancestors of the imported dataset as root ancestors so Henry codes, generations, and branch filters are available ([Section 2.2.1](#221-managing-root-ancestors-probands--central-branches--sub-branches), [Section 2.2.2](#222-understanding--calculating-the-henry-numbering-system)).
5. **Resolve isolated branches:** Open **🔬 Research** → **🏝️ Isolated Branches & Islands** ([Section 2.7.5](#275-detecting-and-analyzing-isolated-branches-island-finder)) and work through **💡 With Suggestions**:
   * **🔀 Duplicate:** Merge via **🔀 Merge...** ([Section 2.7.6](#276-database-cleanup--selective-person-merge)).
   * **🌿 Kinship:** Link the island directly as parent, child, or partner.
   * **Intentionally separate fragments:** Mark as **Intentionally separate** or **Ignored**.
   * True junk entries: delete with **🗑️ Delete Branch**.
   * *Note:* Every merge and deletion automatically creates a **Pre-Merge** or **Pre-Delete** backup in Settings.
6. **Fix implausible links and IDs:** Correct errors in **Table** Edit Mode ([Section 2.1.2](#212-bulk-table-editing-in-edit-mode)) and the **Details Panel** ([Section 2.1.3](#213-assigning-parents--circular-reference-protection), [Section 2.1.4](#214-maintaining-marriages-partnerships-and-divorces), [Section 2.1.5](#215-assigning-children-and-unlinking-family-connections)).
   * *Note:* ID validation checks GEDCOM format and uniqueness live; circular parent links, self-links, and duplicate parent/child assignments are rejected.
7. **Expose gaps:** Open the Gap Finder ([Section 2.7.1](#271-automatic-gap-detection--genealogical-heuristics)), adjust thresholds if needed ([Section 2.7.4](#274-configuring-thresholds--research-portals-settings)), and set statuses (**In Research**, **Completed**, **Ignored**) in each dossier ([Section 2.7.3](#273-person-centered-research-dossier-gap-matrix--batch-actions)).
8. **Verify quality:** Check completeness and implex analysis under **📊 Statistics** → **Quality & Structure**; use drilldowns to jump directly to weak records.
9. **Lock verified entries & back up:** Mark verified records as **Locked**, click **Recalculate Henry Codes** if children's birth dates changed, and run **Create Backup Now**.

### Overall Result
You obtain a deduplicated, connected, and verified family tree with valid IDs and up-to-date Henry codes. Remaining gaps are tracked as prioritized research tasks, verified records are protected, and a backup captures the clean baseline for [4.2](#42-modular-multi-volume-family-book), [4.4](#44-from-dataset-to-wall-poster), and any export in the **Export Center** ([Section 2.6](#26-export-center--chronicle-publishing)).

---

## 4.2 Modular Multi-Volume Family Book

### Goal & Use Case
For family histories spanning multiple main lines published as printed books: one volume per root ancestor, each organized into branch chapters with custom introductions. The result is an updatable LaTeX project that cleanly separates your prose from generated genealogical data.

### Involved Modules & Prerequisites
- **Settings**, **Tree & Probands** tab ([Section 2.2.1](#221-managing-root-ancestors-probands--central-branches--sub-branches))
- **Research** and **Statistics** to gauge branch readiness ([Section 2.7](#27-research-assistant--gap-finder), [Section 2.8](#28-statistics--genealogical-analytics))
- **Design Studio** subtree designs, optionally used as book source ([Section 2.4.5](#245-creating-opening-saving-and-sharing-design-states), [Section 2.4.6](#246-hierarchical-master-and-subtree-layouts-branch-designs))
- **Export Center**, **Print Format (LaTeX)** tab ([Section 2.6.4](#264-generating-print-ready-book-chronicles-with-latex))
- Prerequisite: clean dataset ([4.1](#41-data-cleanup-after-a-gedcom-import)), a TeX distribution, and a TeX editor ([Section 2.6.4.2](#2642-opening-latex-files-tex-and-typesetting-pdfs-eg-with-miktex--texstudio)).

### Step-by-Step Workflow
1. **Define volumes:** Pick which founding ancestors become separate volumes and register them under **Tree & Probands** via **Set & Calculate** ([Section 2.2.1](#221-managing-root-ancestors-probands--central-branches--sub-branches)). Assign clear names, short codes, and colors.
2. **Define chapters as branches:** Create branches and sub-branches beneath each root ancestor using **Quick create by generation** or **Define this branch** in the **Details Panel** ([Section 2.3.3](#233-the-entry-details-panel-inspector)).
   * *Note:* Removing a root ancestor later offers keeping its branches as **orphaned** (recommended). Branch editing is read-only in **Free View**.
3. **Verify numbering:** Check [Henry codes](#glossar-henry-system) in the **Table** ([Section 2.2.2](#222-understanding--calculating-the-henry-numbering-system)) and inspect each chapter with the **Branch Filter** ([Section 2.3.1](#231-using-the-interactive-data-table)).
4. **Assess chapter readiness:** Compare branches in **📊 Statistics** → **Quality & Structure** and close priority gaps per branch in **🔬 Research** ([Section 2.7.1](#271-automatic-gap-detection--genealogical-heuristics)).
5. **Optional: shape chapters in Design Studio:** Export central branches as subtree designs ([Section 2.4.6](#246-hierarchical-master-and-subtree-layouts-branch-designs)), save the state ([Section 2.4.5](#245-creating-opening-saving-and-sharing-design-states)), and select it as the LaTeX data source.
6. **Configure data source per volume:** In **Print Format (LaTeX)** → **Data Source & Lineage**, pick the volume's root ancestor (or saved design), lineage policy, and generation depth ([Section 2.6.4](#264-generating-print-ready-book-chronicles-with-latex)). Settings are stored per root ancestor.
7. **Standardize appearance:** Create one custom template under **⚙️ Appearance & Text Mask** ([Section 2.6.4.1](#2641-appearance--text-mask-latex-in-detail)) and reuse it across every volume. Enable person/place indexes, **branch continuation references**, and **implex references** so cross-links stay navigable.
8. **Initialize book folder per volume:** Pick a dedicated **book project folder** per volume, generate a compilable master file via **Initialize Starter Project (Master `.tex`)…**, and create chapter intro files under **Branches & Sub-Branches**.
9. **Sync:** Run **Sync to `export/`** (or the one-shot bundle).
   * *Note:* Sync writes exclusively inside `export/`; your master file and `texte/intros/` are never overwritten.
10. **Typeset PDF:** Open the master file in your TeX editor and compile as described in [Section 2.6.4.2](#2642-opening-latex-files-tex-and-typesetting-pdfs-eg-with-miktex--texstudio).
11. **Iterate:** Update the tree database and re-run only steps 9 and 10; prefaces and intros remain intact.

### Overall Result
Each volume has its own one-click-updatable LaTeX project with branch chapters, introductions, indexes, and cross-references. Central branches supply consistent names, codes, and colors across Table, Canvas, Design Studio, Statistics, Research, Share & Mobile (PWA), and LaTeX exports. Companion outputs include an encrypted [`.lgview` / PWA share](#265-cross-platform-sharing--mobile-ios--android--pwa) and a [wall poster](#44-from-dataset-to-wall-poster).

---

## 4.3 Collaborative Research on a Network

### Goal & Use Case
Multiple family members or researchers maintain the same tree from different computers (e.g. a NAS or Windows SMB share). This workflow covers setup, task division, conflict handling, backups, and sharing.

### Involved Modules & Prerequisites
- **Settings**, **Storage & Data** tab ([Section 1.6](#16-storage-location-network-drives-backups--date-format), [Section 1.6.1](#161-network-drives--multi-user-collaboration))
- **Research**: gap matrix, dossiers, and Island Finder ([Section 2.7](#27-research-assistant--gap-finder))
- **Table** and **Design Studio** conflict banners ([Section 2.1.2](#212-bulk-table-editing-in-edit-mode), [Section 2.4.5](#245-creating-opening-saving-and-sharing-design-states))
- **Export Center** for contributors without network access ([Section 2.6](#26-export-center--chronicle-publishing))
- Prerequisite: a writable shared folder and a reliable LAN or VPN.

### Step-by-Step Workflow
1. **Provide the share (first computer):** Enter the mapped drive or UNC path in **Storage & Data** and choose **Move data** or **Copy data** ([Section 1.6.1](#161-network-drives--multi-user-collaboration)). Back up first ([Section 1.6](#16-storage-location-network-drives-backups--date-format)).
   * *Note:* **Move data** is allowed only while no other instance is active in the previous folder.
2. **Join additional computers:** Select the same path using **Switch directory only**.
3. **Set display names:** Give every participant a unique **Display Name for Multi-User Sync** so **Parallel active** clearly identifies who is working where.
4. **Assign responsibilities:** Split work by central branch using the **Branch Filter** in **Table** ([Section 2.3.1](#231-using-the-interactive-data-table)) and **Research** ([Section 2.7.1](#271-automatic-gap-detection--genealogical-heuristics)). Agree that only one person edits a given Design Studio document at a time.
5. **Track progress:** Set active tasks to **In Research** and record sources in dossier notes ([Section 2.7.3](#273-person-centered-research-dossier-gap-matrix--batch-actions)). External updates reload automatically.
6. **Protect verified records:** Mark confirmed entries as **Locked** ([Section 2.1.6](#216-audit-proof-change-tracking)) to prevent accidental edits and bulk merge overwrites.
7. **Resolve conflicts:** Follow the conflict banners from [Section 1.6.1](#161-network-drives--multi-user-collaboration): **Discard & reload** in the table; **Save as copy**, **Load external version**, or **Overwrite anyway** in Design Studio.
8. **Back up regularly:** Run **Create Backup Now** before major edits and periodically archive everything externally via **Backup All Databases** ([Section 1.6](#16-storage-location-network-drives-backups--date-format), [Section 3.1](#31-the-two-step-safeguard-against-data-loss)).
   * *Note:* A tree open on another computer cannot be deleted. Computers silent for more than ~25 seconds drop off **Parallel active**.
9. **Mind offline fallback:** If the share is unreachable on startup, LineageGraph opens local default storage. Avoid large edits offline and click **Reconnect** once the share returns.
10. **Exchange data externally:**
    * For relatives without network access, share a [GEDCOM subset](#261-exporting-gedcom-subsets) or an encrypted [`.lgview` / PWA web package](#265-cross-platform-sharing--mobile-ios--android--pwa) with feedback form.
    * To hand off the full working state, export an encrypted **`.lgproj` bundle** ([Section 2.4.5](#245-creating-opening-saving-and-sharing-design-states)) and send the password separately; import creates a new tree.
    * Reconcile returned updates via the merge wizard ([Section 2.5.2](#252-the-smart-reconciliation-wizard-staging--matching)) and clean up per [4.1](#41-data-cleanup-after-a-gedcom-import).

### Overall Result
All contributors work safely on a shared archive with visible live activity, conflict protection, and backups feeding directly into books ([4.2](#42-modular-multi-volume-family-book)), posters ([4.4](#44-from-dataset-to-wall-poster)), and chronicles.

---

## 4.4 From Dataset to Wall Poster

### Goal & Use Case
Turn a maintained family tree into a large-format, print-ready wall chart with a family crest for a reunion or anniversary.

### Involved Modules & Prerequisites
- **Design Studio** ([Section 2.4](#24-family-tree-design-studio))
- **Export Center**, **Design Mode Image (PNG / JPG / SVG)** tab ([Section 2.6.3](#263-exporting-family-tree-images-png--jpg--svg))
- Prerequisite: clean vital data ([4.1](#41-data-cleanup-after-a-gedcom-import)), a defined root ancestor, and a crest/background image (PNG, JPG, or SVG).

### Step-by-Step Workflow
1. **Verify data:** Check the target line for missing names, dates, and implausible links ([Section 2.7.1](#271-automatic-gap-detection--genealogical-heuristics)).
2. **Create a new design:** Click **📄 New** in **Design Studio**, select the root ancestor, and name the draft ([Section 2.4.5](#245-creating-opening-saving-and-sharing-design-states)).
3. **Structure branches:** Offload large lines into subtree designs ([Section 2.4.6](#246-hierarchical-master-and-subtree-layouts-branch-designs)), review sibling groups and routing ([Section 2.4.2](#242-sibling-groups-track-routing-and-line-bridges)), and refine connectors, level gaps, and docking with the fine-tuning tools ([Section 2.4.8](#248-fine-tuning-waypoints-levels-docking--harmonization)).
4. **Style cards:** Adjust rows, bold/italic, and years-only display for poster readability ([Section 2.4.3](#243-customizing-cards-and-data-rows)).
5. **Add a crest:** Upload the background crest at suitable opacity ([Section 2.4.4](#244-embedding-background-images--family-crests)).
6. **Target zones, auto-placement & reviews:** Draw target zones and fit cards automatically ([Section 2.4.7](#247-target-zones-auto-placement--reviews)) or use AI layout exchange ([4.5](#45-ai-assisted-layout-for-large-trees-zero-pii)). Newly added persons can be fitted with **Place newly added entries** and cleared under **Reviews** (**Mark all done**).
   * *Note:* Pinned items stay fixed during auto-placement and can be cleared via **Unpin all**.
7. **Save:** Save via **💾 Save** to the tree database. Use `Ctrl + Z` / `Ctrl + Y` to undo and redo ([Section 2.4.5](#245-creating-opening-saving-and-sharing-design-states)).
8. **Export image:** Select the saved state, format, and **2x** resolution ([Section 2.6.3](#263-exporting-family-tree-images-png--jpg--svg)). **SVG** is recommended for large-format printing.
9. **Print or share:** Send the image to print, or share the layout as `.json` (or full encrypted `.lgproj` bundle).

### Overall Result
You get a print-ready poster and an updatable saved design that can also feed the LaTeX book export ([4.2](#42-modular-multi-volume-family-book)).

---

## 4.5 AI-Assisted Layout for Large Trees (Zero-PII)

### Goal & Use Case
Very large datasets (hundreds to over a thousand persons across several branches) are impractical to lay out by hand. This workflow uses AI to pack them into a custom outer shape (e.g. multiple tree crowns) **without names, places, or dates leaving your computer**.

### Involved Modules & Prerequisites
- **Design Studio**, **✨ Layout & AI** inspector tab ([Section 2.9.1](#291-ai-layout-exchange-zero-pii-for-large-trees--outer-shapes))
- **Subtree designs** per branch ([Section 2.4.6](#246-hierarchical-master-and-subtree-layouts-branch-designs))
- **Settings**, **Local AI** tab if running offline ([Section 2.9.2](#292-setting-up-local-ai-ollama))
- **Export Center** ([Section 2.6.3](#263-exporting-family-tree-images-png--jpg--svg))
- Prerequisite: clean dataset ([4.1](#41-data-cleanup-after-a-gedcom-import)), defined branches ([Section 2.2.1](#221-managing-root-ancestors-probands--central-branches--sub-branches)), and either a coding-capable AI or local Ollama.

### Step-by-Step Workflow
1. **Prepare branches individually:** Style major branches as isolated subtree designs ([Section 2.4.6](#246-hierarchical-master-and-subtree-layouts-branch-designs)), optionally optimizing each into its own silhouette before mounting into the master.
2. **Export raw bundle:** In the master design's **✨ Layout & AI** tab, click **📤 Export Bundle…**. Keep **Strict Zero-PII (Default)** and enable **🧱 Treat embedded subtrees as rigid blocks** for pre-optimized branches.
3. **Self-check payload:** Use **👁️ Show Live Payload Preview** and search a real surname to confirm *0 matches*.
   * *Note:* Only pseudonym tokens are exported; real identities remain strictly inside your local database.
4. **Optimize layout:** Choose either:
   * **File workflow:** Optimize `.lgai.json` (plus optional wireframe PNG/prompt) externally or locally, iterating as needed.
   * **Direct local AI:** Set up Ollama in **Settings → Local AI** ([Section 2.9.2](#292-setting-up-local-ai-ollama)), enter your prompt in **🔒 Direct Local AI**, and run it locally.
   * *Note:* Direct execution is locked to `127.0.0.1`; internet and LAN addresses are blocked.
5. **Apply result:** Click **📥 Import AI Layout…**, review the dry-run validation report (overlaps, containment, crossings, protected pins), and confirm **✨ Apply Layout & Populate Real Data**.
   * *Note:* Pinned items stay protected, and `Ctrl + Z` reverts the entire import.
6. **Optional: vectorize a contour mask:** Use **🖼️ Import PNG Contour Mask** to convert a silhouette locally into a polygon target zone.
7. **Touch up & save:** Fine-tune lines and cards ([Section 2.4.2](#242-sibling-groups-track-routing-and-line-bridges), [Section 2.4.3](#243-customizing-cards-and-data-rows), [Section 2.4.8](#248-fine-tuning-waypoints-levels-docking--harmonization)) and save ([Section 2.4.5](#245-creating-opening-saving-and-sharing-design-states)).
8. **Print or share:** Export lossless **SVG** for large prints ([Section 2.6.3](#263-exporting-family-tree-images-png--jpg--svg)). Remember that `.lgproj` bundles contain the full tree database ([Section 2.4.5](#245-creating-opening-saving-and-sharing-design-states)).

### Overall Result
A shape-fitted chart for large datasets created with zero personal data exposure, ready for poster printing ([4.4](#44-from-dataset-to-wall-poster)) and LaTeX publishing ([4.2](#42-modular-multi-volume-family-book)).

---

## 4.6 AI Assistance via MCP Server and Suggestion Basket

### Goal & Use Case
Let an AI assistant (e.g. Claude Desktop or Antigravity) inspect your dataset for gaps, duplicates, implausible entries, and chronicle drafts through LineageGraph's local MCP server. The AI sees only what its profile allows and **can never modify core records directly**—every proposal lands in the **AI Suggestion Basket** for your approval.

### Involved Modules & Prerequisites
- **Settings**, **MCP Server** tab ([Section 2.9.3](#293-mcp-server-client-profiles--tools), [Section 2.9.6](#296-access-log-audit-log--emergency-stop)) and optionally **Local AI** ([Section 2.9.2](#292-setting-up-local-ai-ollama))
- **AI Suggestion Basket** in the header ([Section 2.9.5](#295-ai-suggestion-basket-human-in-the-loop))
- **Research** and **Merge Mask** ([Section 2.7](#27-research-assistant--gap-finder), [Section 2.7.6](#276-database-cleanup--selective-person-merge))
- Prerequisite: an MCP-capable AI client on the same computer and a current backup ([Section 1.6](#16-storage-location-network-drives-backups--date-format)).

### Step-by-Step Workflow
1. **Back up first:** Run **Create Backup Now**.
2. **Create a profile:** Open **⚙️ Settings** → **MCP Server**, name the profile, pick **Cloud-safe** or **Local (Ollama)**, enable only needed capabilities, and click **Create Profile** ([Section 2.9.4](#294-privacy-tiers-tier-0-to-tier-3)).
   * *Note:* Cloud-safe profiles receive at most pseudonymized or opted-in historical data; **Tier 3** and local media/scans are restricted to local Ollama profiles. Restricted (`RESN`) records remain protected.
3. **Save the token:** Copy the **One-Time Token** immediately or use **Copy mcpServers JSON**. Rotate it anytime with **Rotate Token**.
4. **Start the server:** Click **Start MCP Server** (local `127.0.0.1` only; auto-start stays off unless needed). The green **MCP active (:Port)** pill shows live status and provides **Stop**.
5. **Run AI analysis:** Ask your assistant to list gaps ([Section 2.7.1](#271-automatic-gap-detection--genealogical-heuristics)), find name duplicates, run plausibility checks, or draft branch chapters using pseudonyms.
6. **Review proposals:** Open **AI Suggestion Basket (n)**, inspect each **AI draft (unreviewed)** (**Current** vs. **Proposed**), and click **Accept**, **Reject**, or **Open in Merge Dialog** ([Section 2.7.6](#276-database-cleanup--selective-person-merge)).
   * *Note:* Acceptance is blocked for **Locked** records ([Section 2.1.6](#216-audit-proof-change-tracking)); accepted changes update the record's timestamp.
7. **Check the access log:** Inspect, export (JSON/CSV), or clear the **Local Access Log** anytime.
8. **Stop the server:** Shut it down when finished, or trigger **Stop MCP (Emergency Stop)** to halt it immediately and disable auto-start.

### Overall Result
You gain AI-assisted analysis and drafting while preserving human approval over every core change. Approved edits flow into research, statistics, and exports; approved chronicle drafts support your family book ([4.2](#42-modular-multi-volume-family-book)). MCP credentials never enter backups, `.lgproj` bundles, or shared network folders.

---

# Appendix: Glossary of Genealogical & Technical Terms

This glossary explains key genealogical concepts alongside specific features and conventions in LineageGraph.

---

## A.1 Core Genealogical Terms

### <a id="glossar-proband"></a>Proband (Starting Person / Root Ancestor)
* **Genealogical definition:**  
  In traditional genealogy, a **proband** (from Latin *probandus* = "the one to be examined") is the primary reference person of a genealogical chart:
  * In an **ancestor chart (pedigree)**, the proband is the person in the youngest generation (Kekule number `1`), tracing parents (`2`, `3`), grandparents (`4`–`7`), and earlier ancestors backward in time.
  * In a **descendant chart**, the proband stands at the origin of the chart and all descending generations (children, grandchildren, great-grandchildren) derive from them.
* **Role in LineageGraph:**  
  LineageGraph uses **Proband** and **Root Ancestor** synonymously as the active reference person:
  1. **Root of numbering:** Each proband acts as the origin for [Henry numbering](#glossar-henry-system) with a custom starting code (`1`, `A`, etc.).
  2. **One-click perspective switch:** Each proband gets a dedicated tab in the header bar to scope the tree, table filters, and branch views.
  3. **Scope for research & exports:** Gap analysis, LaTeX book chronicles, and mobile `.lgview`/PWA exports can be scoped directly to a proband's descendants or ancestors.

---

### <a id="glossar-stammahn"></a>Root Ancestor / Founding Ancestor (Stammahn)
* **Definition:**  
  The earliest documented ancestral couple or individual from whom a family or surname line descends in a direct line.
* **In LineageGraph:**  
  Founding ancestors form the root nodes of the tree graph. Defining them as probands lets you divide large datasets cleanly into clear family branches.

---

### <a id="glossar-zirkelbezug"></a>Circular Reference (Kinship Loop / Cycle)
* **Definition:**  
  A logical data error where a person is linked directly or indirectly as an ancestor of their own ancestors (e.g. a grandfather linked as the son of his own grandson)—forming a closed cycle in a directed graph.
* **In LineageGraph:**  
  Because cycles would cause infinite loops in generation calculations, LineageGraph runs a cycle check before saving any parent-child link and blocks impossible assignments automatically.

---

### <a id="glossar-isolierter-zweig"></a>Isolated Branch (Island)
* **Definition:**  
  An individual or connected group of relatives in the database with no blood or marriage connection to the main family tree—commonly caused by partial imports, stray archive finds, or separate research notes.
* **In LineageGraph:**  
  The built-in **Island Finder** (under *Research*) detects all connected components of the family graph, identifies the main tree, and suggests likely links using surnames, dates, and places.

---

## A.2 Kinship Analysis & Calculations

### <a id="glossar-henry-system"></a>Henry System (Henry Numbering)
* **Definition:**  
  A standardized descendant numbering system introduced by Reginald Buchanan Henry in 1935.
* **How it works:**  
  * The proband / root ancestor receives code `1`.
  * The first child receives `11`, the second `12`, the third `13`, etc.
  * Children of child `12` receive `121`, `122`, `123`.
  * From the 10th child onward, letters are used (`A` for 10th, `B` for 11th) so each character position uniquely represents one generation.
* **In LineageGraph:**  
  Henry codes are computed automatically while sorting siblings chronologically by birth date.

---

### <a id="glossar-verwandtschaftspfad"></a>Shortest Relationship Path (Shortest Path)
* **Definition:**  
  The minimum number of genealogical edges (parent, child, and marriage links) required to connect any two individuals in a database.
* **In LineageGraph:**  
  Using graph shortest-path algorithms (A* / BFS), the app computes the shortest chain in real time (e.g. *"maternal great-great-grandfather"* or *"sister-in-law via brother's marriage"*) and highlights it on the canvas.

---

### <a id="glossar-konsanguinitaet"></a>Consanguinity (Blood Relation) vs. <a id="glossar-affinitaet"></a>Affinity (Relation by Marriage)
* **Consanguinity:**  
  Kinship through biological descent from at least one shared ancestor (parents, siblings, aunts, cousins).
* **Affinity:**  
  Kinship established through marriage or partnership (parents-in-law, step-siblings, aunts/uncles by marriage).
* **In LineageGraph:**  
  During pathfinding, the *"Via Spouses"* toggle controls whether affinity edges are included or only direct bloodlines are searched.

---

## A.3 Data Integrity, Reconciliation & Research

### <a id="glossar-gedcom"></a>GEDCOM (GEnealogical Data COMmunication)
* **Definition:**  
  The leading international file format (`.ged`, or `.gdz` compressed GEDZIP archive), developed by *FamilySearch*, for exchanging raw genealogical data across applications and portals.
* **In LineageGraph:**  
  Supports full import across **GEDCOM 5.5, 5.5.1, 5.5EL, 5.5.5, and 7.0.x** (`.ged`/`.gedcom`/`.gdz`) as well as scoped export in the modern **GEDCOM 7.0** standard (`.ged` and `.gdz`) including alternate names, structured events, negative assertions (`NO`), associations (`ASSO`), external IDs (`EXID`), privacy/write-protection flags (`RESN`), and unmarried partnerships (`1 NO MARR`).

---

### <a id="glossar-3-wege-merge"></a>3-Way Merge (Differential Data Reconciliation)
* **Definition:**  
  A reconciliation method comparing an existing database against a newly imported GEDCOM file so additions are merged automatically and conflicts are surfaced transparently.
* **In LineageGraph:**  
  Rather than blindly overwriting existing records, the merge wizard compares values field by field and lets you pick which value to keep.

---

### <a id="glossar-lueckenheuristik"></a>Gap Heuristics & Research Status
* **Definition:**  
  Genealogical plausibility rules and patterns that uncover incomplete historical records.
* **In LineageGraph:**  
  The Research Assistant continuously checks heuristics such as:
  * Missing death dates for persons born over 110 years ago (`MISSING_DEATH`).
  * Sibling birth gaps exceeding 3.5 years (`CHILD_GAP`).
  * Missing parent links at ancestral dead ends (`MISSING_PARENTS`).
  * Missing places where dates are recorded (`MISSING_PLACE`).
  Each finding tracks a status (`Open`, `In Progress`, `Completed`, `Ignored`) and personal notes.

---

### <a id="glossar-quellen"></a>Primary and Secondary Sources
* **Primary sources:**  
  Original records created close to the event (church baptism, marriage, and burial registers; civil birth and death certificates; wills). They carry the highest evidential weight.
* **Secondary sources:**  
  Later compilations, family books, or oral histories (local heritage books, other researchers' trees, forum posts). They offer valuable leads that should always be verified against primary records.

---

### <a id="glossar-mcp"></a>MCP (Model Context Protocol)
* **Definition:**  
  An open standard allowing AI assistants to invoke well-defined tools exposed by an application.
* **In LineageGraph:**  
  The optional local MCP server bound to `127.0.0.1` is disabled by default and exposes only the operations authorized by client profile, token, and privacy tier ([Section 2.9.3](#293-mcp-server-client-profiles--tools)).

---

### <a id="glossar-pseudonym-token"></a>Pseudonym Token
* **Definition:**  
  An opaque placeholder (e.g. `p1`, `f1`, `b1`) replacing a real name or internal identifier during data exchange.
* **In LineageGraph:**  
  Both AI Layout Exchange and the MCP server send only stable pseudonym tokens to external services; the mapping back to real persons stays strictly inside your local database.

---

### <a id="glossar-tier"></a>Privacy Tier (Tier)
* **Definition:**  
  A binding access level governing how much detail an MCP client profile may see ([Section 2.9.4](#294-privacy-tiers-tier-0-to-tier-3)).
* **In LineageGraph:**  
  Spans from **Tier 0 · Zero-PII** (layout structure only) through **Tier 1** (metrics), **Tier 2** (pseudonymized), and **Tier 2b** (historical with opt-in) to **Tier 3 · Local Full** (local Ollama profiles only).

---

### <a id="glossar-staging"></a>Staging / AI Draft
* **Definition:**  
  A holding area where proposed changes are collected and reviewed before entering the core dataset.
* **In LineageGraph:**  
  All AI-submitted extracts, field fixes, duplicate pairs, and chronicle drafts land tagged as **AI draft (unreviewed)** inside the **AI Suggestion Basket** and take effect only after explicit approval ([Section 2.9.5](#295-ai-suggestion-basket-human-in-the-loop)).

---

## A.4 Display, Export & Archival Formats

### <a id="glossar-latex"></a>LaTeX & PDF Typesetting
* **Definition:**  
  A professional, source-based typesetting system widely used in academic and book publishing. It separates content from layout and calculates margins, hyphenation, and typography automatically.
* **In LineageGraph:**  
  Generates compilable `.tex` book projects (2+1 model) for ancestor and descendant chronicles including name normalization, indexes, and genealogical symbols (`*`, `†`, `≈`, `⚭`, `⚮`, `⚯`), ready to compile into PDFs using MiKTeX and TeXstudio.

---

### <a id="glossar-lgview"></a>Encrypted Tree Container (`.lgview`) & Zero-Knowledge PWA
* **Definition:**  
  A client-side **AES-256-GCM** encrypted data package (PBKDF2-SHA256 + Gzip) decrypted exclusively inside the recipient's local browser (iOS Safari, Android Chrome/Edge/Firefox, Desktop) via a stateless Progressive Web App (PWA).
* **In LineageGraph:**  
  Enables privacy-compliant cross-platform sharing over messengers, email, or self-hosted `.zip` web packages—complete with 3 privacy levels for living persons, offline support (`Service Worker` + `IndexedDB`), multi-tree storage, *My Start*, *Relationship Finder*, *2D QR Code Scanner* (`<Base-URL>#rel=<Henry-Code>`), and serverless hybrid feedback.

---

### <a id="glossar-svg"></a>Vector Graphics (SVG) vs. Raster Graphics (PNG / JPG)
* **SVG (Scalable Vector Graphics):**  
  An image format built from mathematical lines and curves. SVG trees can be enlarged to any size (such as A0 wall posters) without pixelation.
* **PNG / JPG (Raster Graphics):**  
  Pixel-based formats. PNG supports transparency and crisp edges for digital layouts and collages; JPG is suited for photos and compact prints. LineageGraph offers high-resolution export (2x print quality) for all three formats.
