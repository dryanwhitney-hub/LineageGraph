use rusqlite::{Connection, Result};
use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

#[cfg(target_os = "windows")]
const DRIVE_REMOTE: u32 = 4;

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn GetDriveTypeW(lpRootPathName: *const u16) -> u32;
}

/// Checks whether a filesystem path points to a network location (UNC path or mapped network drive).
pub fn is_network_path(path: &Path) -> bool {
    let raw = path.to_string_lossy();
    let trimmed = raw.trim();

    if trimmed.starts_with(r"\\?\UNC\")
        || trimmed.starts_with(r"\\?\unc\")
        || trimmed.starts_with("//")
    {
        return true;
    }

    if let Some(after_prefix) = trimmed.strip_prefix(r"\\?\") {
        // Extended-length local drive path like \\?\C:\... -> extract drive letter below
        return check_windows_drive_remote(after_prefix);
    }

    if trimmed.starts_with(r"\\") {
        return true;
    }

    check_windows_drive_remote(trimmed)
}

#[cfg(target_os = "windows")]
fn check_windows_drive_remote(path_str: &str) -> bool {
    let bytes = path_str.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let drive_letter = (bytes[0] as char).to_ascii_uppercase();
        let root = format!("{}:\\", drive_letter);
        let wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();
        let drive_type = unsafe { GetDriveTypeW(wide.as_ptr()) };
        return drive_type == DRIVE_REMOTE;
    }
    false
}

#[cfg(not(target_os = "windows"))]
fn check_windows_drive_remote(_path_str: &str) -> bool {
    false
}

pub fn init_database(db_path: &Path) -> Result<Connection> {
    let conn = Connection::open(db_path)?;
    conn.busy_timeout(Duration::from_millis(10_000))?;

    if is_network_path(db_path) {
        let wal_path = std::path::PathBuf::from(format!("{}-wal", db_path.to_string_lossy()));
        if wal_path.exists() {
            let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        }
        conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA locking_mode = NORMAL;")?;
    } else if conn.execute_batch("PRAGMA journal_mode = WAL;").is_err() {
        conn.execute_batch("PRAGMA journal_mode = DELETE;")?;
    }

    conn.execute_batch(
        "
        PRAGMA locking_mode = NORMAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA foreign_keys = ON;
    ",
    )?;

    setup_schema(conn)
}

/// Starts an IMMEDIATE transaction so SQLite acquires a RESERVED lock upfront
/// and waits up to `busy_timeout` instead of failing immediately with SQLITE_BUSY
/// when upgrading from a SHARED lock across multiple clients.
pub fn begin_write_tx(conn: &mut Connection) -> Result<rusqlite::Transaction<'_>> {
    conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
}

/// Flushes any pending WAL frames and resets the database to rollback journal mode (`DELETE`)
/// so the `.db` file is completely self-contained before copying or moving across directories.
pub fn prepare_db_for_transfer(db_path: &Path) -> Result<()> {
    if !db_path.exists() {
        return Ok(());
    }
    let conn = Connection::open(db_path)?;
    conn.busy_timeout(Duration::from_millis(5000))?;
    conn.execute_batch(
        "
        PRAGMA wal_checkpoint(TRUNCATE);
        PRAGMA journal_mode = DELETE;
    ",
    )?;
    drop(conn);
    Ok(())
}

pub fn init_in_memory_database() -> Result<Connection> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    setup_schema(conn)
}

fn setup_schema(conn: Connection) -> Result<Connection> {
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS individuals (
            id TEXT PRIMARY KEY,
            xref_id TEXT NOT NULL,
            given_name TEXT,
            surname TEXT,
            sex TEXT,
            henry_code TEXT, /* Legacy, wird nicht mehr primär für die Probanden-Logik genutzt */
            generation INTEGER DEFAULT 0,
            json_data TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS families (
            id TEXT PRIMARY KEY,
            xref_id TEXT NOT NULL,
            husband_id TEXT,
            wife_id TEXT,
            marriage_date TEXT,
            divorce_date TEXT,
            is_divorced BOOLEAN DEFAULT 0, /* NEU: Expliziter Status für Scheidung */
            json_data TEXT NOT NULL,
            FOREIGN KEY (husband_id) REFERENCES individuals(id) ON DELETE SET NULL,
            FOREIGN KEY (wife_id) REFERENCES individuals(id) ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS parent_child (
            family_id TEXT NOT NULL,
            child_id TEXT NOT NULL,
            PRIMARY KEY (family_id, child_id),
            FOREIGN KEY (family_id) REFERENCES families(id) ON DELETE CASCADE,
            FOREIGN KEY (child_id) REFERENCES individuals(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS events (
            id TEXT PRIMARY KEY,
            owner_id TEXT NOT NULL,
            owner_type TEXT NOT NULL,
            tag TEXT NOT NULL,
            date_str TEXT,
            place TEXT,
            json_data TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS root_ancestors (
            person_id TEXT PRIMARY KEY,
            starting_code TEXT NOT NULL,
            name TEXT NOT NULL DEFAULT '',
            short_code TEXT NOT NULL DEFAULT '',
            color TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            FOREIGN KEY(person_id) REFERENCES individuals(id) ON DELETE CASCADE
        );

        -- Speichert den Henry Code pro Person und Proband getrennt (n:m Beziehung)
        CREATE TABLE IF NOT EXISTS proband_henry_codes (
            proband_id TEXT NOT NULL,
            person_id TEXT NOT NULL,
            henry_code TEXT NOT NULL,
            generation INTEGER NOT NULL,
            PRIMARY KEY (proband_id, person_id),
            FOREIGN KEY(proband_id) REFERENCES root_ancestors(person_id) ON DELETE CASCADE,
            FOREIGN KEY(person_id) REFERENCES individuals(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_individuals_henry ON individuals(henry_code);
        CREATE INDEX IF NOT EXISTS idx_individuals_surname ON individuals(surname);
        CREATE INDEX IF NOT EXISTS idx_families_husband ON families(husband_id);
        CREATE INDEX IF NOT EXISTS idx_families_wife ON families(wife_id);
        CREATE INDEX IF NOT EXISTS idx_parent_child_child ON parent_child(child_id);
        CREATE INDEX IF NOT EXISTS idx_proband_henry_person ON proband_henry_codes(person_id);

        CREATE TABLE IF NOT EXISTS design_layouts (
            id TEXT PRIMARY KEY,
            proband_id TEXT NOT NULL,
            name TEXT NOT NULL,
            created_at TEXT NOT NULL,
            layout_data TEXT NOT NULL,
            layout_type TEXT DEFAULT 'master',
            anchor_person_id TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_design_layouts_proband ON design_layouts(proband_id);

        CREATE TABLE IF NOT EXISTS latex_export_templates (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            created_at TEXT NOT NULL,
            config_data TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS latex_book_configs (
            root_person_id TEXT PRIMARY KEY,
            selected_branch_ids_json TEXT NOT NULL DEFAULT '[]',
            excluded_branch_ids_json TEXT NOT NULL DEFAULT '[]',
            branches_migrated INTEGER NOT NULL DEFAULT 0,
            lineage_policy TEXT NOT NULL DEFAULT 'patrilinear',
            template_id TEXT NOT NULL DEFAULT 'builtin_book_classic',
            template_config_json TEXT,
            max_generations INTEGER NOT NULL DEFAULT 20,
            include_ancestors_block INTEGER NOT NULL DEFAULT 0,
            export_locale TEXT NOT NULL DEFAULT 'auto',
            book_title TEXT NOT NULL DEFAULT '',
            book_subtitle TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL,
            FOREIGN KEY(root_person_id) REFERENCES individuals(id) ON UPDATE CASCADE ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS lineage_branches (
            id TEXT PRIMARY KEY,
            root_person_id TEXT NOT NULL,
            anchor_person_id TEXT NOT NULL,
            name TEXT NOT NULL DEFAULT '',
            short_code TEXT NOT NULL DEFAULT '',
            color TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            UNIQUE(root_person_id, anchor_person_id),
            FOREIGN KEY(root_person_id) REFERENCES individuals(id) ON UPDATE CASCADE ON DELETE CASCADE,
            FOREIGN KEY(anchor_person_id) REFERENCES individuals(id) ON UPDATE CASCADE ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_lineage_branches_root ON lineage_branches(root_person_id);
        CREATE INDEX IF NOT EXISTS idx_lineage_branches_anchor ON lineage_branches(anchor_person_id);

        CREATE TABLE IF NOT EXISTS research_tasks (
            id TEXT PRIMARY KEY,
            person_id TEXT NOT NULL,
            gap_type TEXT NOT NULL,
            context_json TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'open',
            priority_score INTEGER NOT NULL DEFAULT 50,
            notes TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (person_id) REFERENCES individuals(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_research_tasks_person ON research_tasks(person_id);
        CREATE INDEX IF NOT EXISTS idx_research_tasks_status ON research_tasks(status);

        CREATE TABLE IF NOT EXISTS isolated_branch_states (
            anchor_person_id TEXT PRIMARY KEY,
            status TEXT NOT NULL DEFAULT 'open',
            notes TEXT,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (anchor_person_id) REFERENCES individuals(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_isolated_branch_states_status ON isolated_branch_states(status);

        -- =====================================================================
        -- Design Studio v2: Inhaltsadressierte Assets & Relationen
        -- =====================================================================
        CREATE TABLE IF NOT EXISTS media_assets (
            id TEXT PRIMARY KEY,
            file_name TEXT NOT NULL,
            mime_type TEXT NOT NULL,
            width INTEGER NOT NULL,
            height INTEGER NOT NULL,
            byte_size INTEGER NOT NULL,
            data BLOB NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS design_documents (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            root_person_id TEXT NOT NULL,
            document_kind TEXT NOT NULL DEFAULT 'master',
            growth_direction TEXT NOT NULL DEFAULT 'bottom_up',
            lineage_policy TEXT NOT NULL DEFAULT 'patrilinear',
            routing_style TEXT NOT NULL DEFAULT 'orthogonal_bus',
            enable_line_bridges INTEGER NOT NULL DEFAULT 1,
            card_density_profile TEXT NOT NULL DEFAULT 'standard',
            card_config_json TEXT NOT NULL,
            bg_asset_id TEXT,
            bg_config_json TEXT,
            placement_settings_json TEXT NOT NULL DEFAULT '{}',
            known_person_ids_json TEXT NOT NULL DEFAULT '[]',
            show_master_root_tree INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY(root_person_id) REFERENCES individuals(id) ON UPDATE CASCADE ON DELETE CASCADE,
            FOREIGN KEY(bg_asset_id) REFERENCES media_assets(id) ON DELETE SET NULL
        );
        CREATE INDEX IF NOT EXISTS idx_design_docs_root ON design_documents(root_person_id);
        CREATE INDEX IF NOT EXISTS idx_design_docs_kind ON design_documents(document_kind);

        CREATE TABLE IF NOT EXISTS design_target_zones (
            id TEXT NOT NULL,
            document_id TEXT NOT NULL,
            name TEXT NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0,
            shape_kind TEXT NOT NULL,
            shape_json TEXT NOT NULL,
            guide_axis_json TEXT,
            allow_auto_rotation INTEGER NOT NULL DEFAULT 0,
            target_fill_ratio REAL NOT NULL DEFAULT 0.65,
            PRIMARY KEY (document_id, id),
            FOREIGN KEY(document_id) REFERENCES design_documents(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_design_target_zones_doc ON design_target_zones(document_id);

        CREATE TABLE IF NOT EXISTS design_person_rules (
            document_id TEXT NOT NULL,
            person_id TEXT NOT NULL,
            is_hidden INTEGER NOT NULL DEFAULT 0,
            custom_group_key TEXT,
            level_offset INTEGER NOT NULL DEFAULT 0,
            implex_active_parent_id TEXT,
            split_children_by_marriage INTEGER NOT NULL DEFAULT 0,
            override_offset_x REAL NOT NULL DEFAULT 0.0,
            override_offset_y REAL NOT NULL DEFAULT 0.0,
            override_rotation_deg REAL NOT NULL DEFAULT 0.0,
            override_scale REAL NOT NULL DEFAULT 1.0,
            is_pinned INTEGER NOT NULL DEFAULT 0,
            needs_review INTEGER NOT NULL DEFAULT 0,
            review_reason TEXT,
            auto_placed_at TEXT,
            PRIMARY KEY (document_id, person_id),
            FOREIGN KEY(document_id) REFERENCES design_documents(id) ON DELETE CASCADE,
            FOREIGN KEY(person_id) REFERENCES individuals(id) ON UPDATE CASCADE ON DELETE CASCADE,
            FOREIGN KEY(implex_active_parent_id) REFERENCES individuals(id) ON UPDATE CASCADE ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS design_group_rules (
            document_id TEXT NOT NULL,
            group_key TEXT NOT NULL,
            anchor_parent_id TEXT,
            max_columns_per_row INTEGER,
            relative_delta_x REAL NOT NULL DEFAULT 0.0,
            dock_target_group_key TEXT,
            custom_member_ids_json TEXT,
            level_override INTEGER,
            detach_from_level_band INTEGER NOT NULL DEFAULT 0,
            target_zone_id TEXT,
            auto_x REAL,
            auto_y REAL,
            auto_rotation_deg REAL NOT NULL DEFAULT 0.0,
            auto_scale REAL NOT NULL DEFAULT 1.0,
            override_offset_x REAL NOT NULL DEFAULT 0.0,
            override_offset_y REAL NOT NULL DEFAULT 0.0,
            override_rotation_deg REAL NOT NULL DEFAULT 0.0,
            override_scale REAL NOT NULL DEFAULT 1.0,
            is_pinned INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (document_id, group_key),
            FOREIGN KEY(document_id) REFERENCES design_documents(id) ON DELETE CASCADE,
            FOREIGN KEY(anchor_parent_id) REFERENCES individuals(id) ON UPDATE CASCADE ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS design_subtree_mounts (
            parent_document_id TEXT NOT NULL,
            anchor_person_id TEXT NOT NULL,
            sub_document_id TEXT NOT NULL,
            display_mode TEXT NOT NULL DEFAULT 'inline',
            relative_delta_x REAL NOT NULL DEFAULT 0.0,
            target_zone_id TEXT,
            detach_from_level_bands INTEGER NOT NULL DEFAULT 0,
            auto_x REAL NOT NULL DEFAULT 0.0,
            auto_y REAL NOT NULL DEFAULT 0.0,
            auto_rotation_deg REAL NOT NULL DEFAULT 0.0,
            auto_scale REAL NOT NULL DEFAULT 1.0,
            override_offset_x REAL NOT NULL DEFAULT 0.0,
            override_offset_y REAL NOT NULL DEFAULT 0.0,
            override_rotation_deg REAL NOT NULL DEFAULT 0.0,
            override_scale REAL NOT NULL DEFAULT 1.0,
            is_pinned INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (parent_document_id, anchor_person_id),
            FOREIGN KEY(parent_document_id) REFERENCES design_documents(id) ON DELETE CASCADE,
            FOREIGN KEY(anchor_person_id) REFERENCES individuals(id) ON UPDATE CASCADE ON DELETE CASCADE,
            FOREIGN KEY(sub_document_id) REFERENCES design_documents(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS design_edge_waypoints (
            document_id TEXT NOT NULL,
            edge_key TEXT NOT NULL,
            parent_person_id TEXT NOT NULL,
            lane_offset_delta REAL NOT NULL DEFAULT 0.0,
            vertical_channel_delta_x REAL NOT NULL DEFAULT 0.0,
            bus_offset_delta REAL NOT NULL DEFAULT 0.0,
            custom_waypoints_json TEXT NOT NULL DEFAULT '[]',
            is_pinned INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (document_id, edge_key),
            FOREIGN KEY(document_id) REFERENCES design_documents(id) ON DELETE CASCADE,
            FOREIGN KEY(parent_person_id) REFERENCES individuals(id) ON UPDATE CASCADE ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS design_ai_token_map (
            document_id TEXT NOT NULL,
            entity_kind TEXT NOT NULL,
            real_id TEXT NOT NULL,
            token_id TEXT NOT NULL,
            created_at TEXT NOT NULL,
            PRIMARY KEY (document_id, entity_kind, real_id),
            UNIQUE (document_id, token_id),
            FOREIGN KEY(document_id) REFERENCES design_documents(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_design_ai_tokens_doc ON design_ai_token_map(document_id);
    ")?;

    // Migration für Individuals-Tabelle (Lebensdaten)
    let columns: Vec<String> = {
        let mut stmt = conn.prepare("PRAGMA table_info(individuals)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        rows.filter_map(Result::ok).collect()
    };

    if !columns.contains(&"birth_date".to_string()) {
        conn.execute("ALTER TABLE individuals ADD COLUMN birth_date TEXT", [])?;
    }
    if !columns.contains(&"birth_place".to_string()) {
        conn.execute("ALTER TABLE individuals ADD COLUMN birth_place TEXT", [])?;
    }
    if !columns.contains(&"death_date".to_string()) {
        conn.execute("ALTER TABLE individuals ADD COLUMN death_date TEXT", [])?;
    }
    if !columns.contains(&"death_place".to_string()) {
        conn.execute("ALTER TABLE individuals ADD COLUMN death_place TEXT", [])?;
    }

    // Migration für Families-Tabelle (Ehe- und Scheidungsdaten)
    let fam_columns: Vec<String> = {
        let mut stmt = conn.prepare("PRAGMA table_info(families)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        rows.filter_map(Result::ok).collect()
    };

    if !fam_columns.contains(&"marriage_date".to_string()) {
        conn.execute("ALTER TABLE families ADD COLUMN marriage_date TEXT", [])?;
    }
    if !fam_columns.contains(&"divorce_date".to_string()) {
        conn.execute("ALTER TABLE families ADD COLUMN divorce_date TEXT", [])?;
    }
    // NEU: Migration für das Scheidungs-Flag
    if !fam_columns.contains(&"is_divorced".to_string()) {
        conn.execute("ALTER TABLE families ADD COLUMN is_divorced BOOLEAN DEFAULT 0", [])?;
    }

    // Migration für design_layouts (layout_type, anchor_person_id)
    let dsg_columns: Vec<String> = {
        let mut stmt = conn.prepare("PRAGMA table_info(design_layouts)")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
        rows.filter_map(Result::ok).collect()
    };
    if !dsg_columns.contains(&"layout_type".to_string()) {
        conn.execute("ALTER TABLE design_layouts ADD COLUMN layout_type TEXT DEFAULT 'master'", [])?;
    }
    if !dsg_columns.contains(&"anchor_person_id".to_string()) {
        conn.execute("ALTER TABLE design_layouts ADD COLUMN anchor_person_id TEXT", [])?;
    }

    ensure_design_v3_schema(&conn)?;
    ensure_gedcom7_schema(&conn)?;
    ensure_mcp_foundation_schema(&conn)?;

    let _ = crate::design_repo::migrate_legacy_design_layouts(&conn);

    Ok(conn)
}

/// Idempotente Migration für das DSGVO-/PStG-konforme MCP-Fundament (Stufe 1):
/// Baumweiter stabiler Pseudonym-Tresor (`mcp_token_map`) sowie lokales
/// Zugriffs-Audit-Protokoll (`mcp_audit_log`). Beide Tabellen werden bei
/// `.lgproj`-Exporten vollständig geleert.
pub fn ensure_mcp_foundation_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS mcp_token_map (
            entity_kind TEXT NOT NULL,
            real_id TEXT NOT NULL,
            token_id TEXT NOT NULL,
            created_at TEXT NOT NULL,
            PRIMARY KEY (entity_kind, real_id),
            UNIQUE (token_id)
        );
        CREATE INDEX IF NOT EXISTS idx_mcp_token_map_kind ON mcp_token_map(entity_kind);

        CREATE TABLE IF NOT EXISTS mcp_audit_log (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp TEXT NOT NULL,
            client_profile_id TEXT NOT NULL,
            client_profile_name TEXT NOT NULL,
            tool_name TEXT NOT NULL,
            tier_used TEXT NOT NULL,
            records_returned INTEGER NOT NULL DEFAULT 0,
            redacted_living_count INTEGER NOT NULL DEFAULT 0,
            redacted_resn_count INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL,
            detail TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_mcp_audit_log_ts ON mcp_audit_log(timestamp);

        CREATE TABLE IF NOT EXISTS ai_staging_proposals (
            id TEXT PRIMARY KEY,
            proposal_kind TEXT NOT NULL,
            client_profile_name TEXT NOT NULL,
            tier_used TEXT NOT NULL,
            provenance_flag TEXT NOT NULL DEFAULT 'ai_draft',
            target_real_id TEXT,
            title TEXT NOT NULL,
            rationale TEXT NOT NULL DEFAULT '',
            payload_json TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending',
            created_at TEXT NOT NULL,
            reviewed_at TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_ai_staging_status ON ai_staging_proposals(status, created_at);
        ",
    )?;
    Ok(())
}

/// Idempotente Migration für GEDCOM 7.0.x Strukturen (Phase 1+2):
/// Mehrfachnamen, typisierte Ereignisse/Attribute/NO-Aussagen, PEDI/STAT,
/// Assoziationen (ASSO+ROLE), externe IDs (EXID/REFN) und Datenschutz (RESN).
pub fn ensure_gedcom7_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS person_names (
            id TEXT PRIMARY KEY,
            person_id TEXT NOT NULL,
            is_primary INTEGER NOT NULL DEFAULT 0,
            sort_order INTEGER NOT NULL DEFAULT 0,
            full_value TEXT,
            name_type TEXT,
            type_phrase TEXT,
            given_name TEXT,
            surname TEXT,
            prefix TEXT,
            nickname TEXT,
            surname_prefix TEXT,
            suffix TEXT,
            lang TEXT,
            json_data TEXT NOT NULL DEFAULT '{}',
            FOREIGN KEY (person_id) REFERENCES individuals(id) ON UPDATE CASCADE ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_person_names_person ON person_names(person_id);

        CREATE TABLE IF NOT EXISTS associations (
            id TEXT PRIMARY KEY,
            owner_id TEXT NOT NULL,
            owner_type TEXT NOT NULL DEFAULT 'INDI',
            event_id TEXT,
            target_person_id TEXT,
            target_phrase TEXT,
            role TEXT,
            role_phrase TEXT,
            notes TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_associations_owner ON associations(owner_id, owner_type);
        CREATE INDEX IF NOT EXISTS idx_associations_target ON associations(target_person_id);

        CREATE TABLE IF NOT EXISTS external_ids (
            id TEXT PRIMARY KEY,
            owner_id TEXT NOT NULL,
            owner_type TEXT NOT NULL DEFAULT 'INDI',
            kind TEXT NOT NULL,
            value TEXT NOT NULL,
            type_uri TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_external_ids_owner ON external_ids(owner_id, owner_type);
        CREATE INDEX IF NOT EXISTS idx_events_owner ON events(owner_id, owner_type);
        ",
    )?;

    let ind_cols = table_column_names(conn, "individuals")?;
    if !ind_cols.contains("restriction") {
        conn.execute("ALTER TABLE individuals ADD COLUMN restriction TEXT", [])?;
    }
    if !ind_cols.contains("uid") {
        conn.execute("ALTER TABLE individuals ADD COLUMN uid TEXT", [])?;
    }

    let fam_cols = table_column_names(conn, "families")?;
    if !fam_cols.contains("marriage_place") {
        conn.execute("ALTER TABLE families ADD COLUMN marriage_place TEXT", [])?;
    }
    if !fam_cols.contains("marriage_type") {
        conn.execute("ALTER TABLE families ADD COLUMN marriage_type TEXT", [])?;
    }
    if !fam_cols.contains("restriction") {
        conn.execute("ALTER TABLE families ADD COLUMN restriction TEXT", [])?;
    }
    if !fam_cols.contains("is_unmarried") {
        conn.execute(
            "ALTER TABLE families ADD COLUMN is_unmarried INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }
    if !fam_cols.contains("is_separated") {
        conn.execute(
            "ALTER TABLE families ADD COLUMN is_separated INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }
    if !fam_cols.contains("separation_date") {
        conn.execute("ALTER TABLE families ADD COLUMN separation_date TEXT", [])?;
    }

    let pc_cols = table_column_names(conn, "parent_child")?;
    if !pc_cols.contains("pedigree") {
        conn.execute(
            "ALTER TABLE parent_child ADD COLUMN pedigree TEXT DEFAULT 'BIRTH'",
            [],
        )?;
    }
    if !pc_cols.contains("pedigree_phrase") {
        conn.execute(
            "ALTER TABLE parent_child ADD COLUMN pedigree_phrase TEXT",
            [],
        )?;
    }
    if !pc_cols.contains("status") {
        conn.execute("ALTER TABLE parent_child ADD COLUMN status TEXT", [])?;
    }

    let ev_cols = table_column_names(conn, "events")?;
    for (col, ddl) in [
        ("event_kind", "ALTER TABLE events ADD COLUMN event_kind TEXT NOT NULL DEFAULT 'event'"),
        ("event_type", "ALTER TABLE events ADD COLUMN event_type TEXT"),
        ("value_text", "ALTER TABLE events ADD COLUMN value_text TEXT"),
        ("sort_date", "ALTER TABLE events ADD COLUMN sort_date TEXT"),
        ("date_time", "ALTER TABLE events ADD COLUMN date_time TEXT"),
        ("place_lat", "ALTER TABLE events ADD COLUMN place_lat REAL"),
        ("place_lng", "ALTER TABLE events ADD COLUMN place_lng REAL"),
        ("cause", "ALTER TABLE events ADD COLUMN cause TEXT"),
        ("age", "ALTER TABLE events ADD COLUMN age TEXT"),
        ("agency", "ALTER TABLE events ADD COLUMN agency TEXT"),
        ("restriction", "ALTER TABLE events ADD COLUMN restriction TEXT"),
        ("is_primary", "ALTER TABLE events ADD COLUMN is_primary INTEGER NOT NULL DEFAULT 0"),
        ("sort_order", "ALTER TABLE events ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0"),
    ] {
        if !ev_cols.contains(col) {
            conn.execute(ddl, [])?;
        }
    }

    Ok(())
}

fn table_column_names(conn: &Connection, table_name: &str) -> Result<HashSet<String>> {
    let sql = format!("PRAGMA table_info({})", table_name);
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
    Ok(rows.filter_map(Result::ok).collect())
}

/// Idempotente Migration bestehender Design-Studio-v2-Datenbanken auf Schema v3.
pub fn ensure_design_v3_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS design_target_zones (
            id TEXT NOT NULL,
            document_id TEXT NOT NULL,
            name TEXT NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0,
            shape_kind TEXT NOT NULL,
            shape_json TEXT NOT NULL,
            guide_axis_json TEXT,
            allow_auto_rotation INTEGER NOT NULL DEFAULT 0,
            target_fill_ratio REAL NOT NULL DEFAULT 0.65,
            PRIMARY KEY (document_id, id),
            FOREIGN KEY(document_id) REFERENCES design_documents(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_design_target_zones_doc ON design_target_zones(document_id);
        ",
    )?;

    let doc_cols = table_column_names(conn, "design_documents")?;
    if !doc_cols.contains("placement_settings_json") {
        conn.execute(
            "ALTER TABLE design_documents ADD COLUMN placement_settings_json TEXT NOT NULL DEFAULT '{}'",
            [],
        )?;
    }
    if !doc_cols.contains("known_person_ids_json") {
        conn.execute(
            "ALTER TABLE design_documents ADD COLUMN known_person_ids_json TEXT NOT NULL DEFAULT '[]'",
            [],
        )?;
    }
    if !doc_cols.contains("show_master_root_tree") {
        conn.execute(
            "ALTER TABLE design_documents ADD COLUMN show_master_root_tree INTEGER NOT NULL DEFAULT 1",
            [],
        )?;
    }

    let pr_cols = table_column_names(conn, "design_person_rules")?;
    for (col, ddl) in [
        ("override_offset_x", "ALTER TABLE design_person_rules ADD COLUMN override_offset_x REAL NOT NULL DEFAULT 0.0"),
        ("override_offset_y", "ALTER TABLE design_person_rules ADD COLUMN override_offset_y REAL NOT NULL DEFAULT 0.0"),
        ("override_rotation_deg", "ALTER TABLE design_person_rules ADD COLUMN override_rotation_deg REAL NOT NULL DEFAULT 0.0"),
        ("override_scale", "ALTER TABLE design_person_rules ADD COLUMN override_scale REAL NOT NULL DEFAULT 1.0"),
        ("is_pinned", "ALTER TABLE design_person_rules ADD COLUMN is_pinned INTEGER NOT NULL DEFAULT 0"),
        ("needs_review", "ALTER TABLE design_person_rules ADD COLUMN needs_review INTEGER NOT NULL DEFAULT 0"),
        ("review_reason", "ALTER TABLE design_person_rules ADD COLUMN review_reason TEXT"),
        ("auto_placed_at", "ALTER TABLE design_person_rules ADD COLUMN auto_placed_at TEXT"),
    ] {
        if !pr_cols.contains(col) {
            conn.execute(ddl, [])?;
        }
    }

    let gr_cols = table_column_names(conn, "design_group_rules")?;
    let gr_added_offset_x = !gr_cols.contains("override_offset_x");
    for (col, ddl) in [
        ("detach_from_level_band", "ALTER TABLE design_group_rules ADD COLUMN detach_from_level_band INTEGER NOT NULL DEFAULT 0"),
        ("target_zone_id", "ALTER TABLE design_group_rules ADD COLUMN target_zone_id TEXT"),
        ("auto_x", "ALTER TABLE design_group_rules ADD COLUMN auto_x REAL"),
        ("auto_y", "ALTER TABLE design_group_rules ADD COLUMN auto_y REAL"),
        ("auto_rotation_deg", "ALTER TABLE design_group_rules ADD COLUMN auto_rotation_deg REAL NOT NULL DEFAULT 0.0"),
        ("auto_scale", "ALTER TABLE design_group_rules ADD COLUMN auto_scale REAL NOT NULL DEFAULT 1.0"),
        ("override_offset_x", "ALTER TABLE design_group_rules ADD COLUMN override_offset_x REAL NOT NULL DEFAULT 0.0"),
        ("override_offset_y", "ALTER TABLE design_group_rules ADD COLUMN override_offset_y REAL NOT NULL DEFAULT 0.0"),
        ("override_rotation_deg", "ALTER TABLE design_group_rules ADD COLUMN override_rotation_deg REAL NOT NULL DEFAULT 0.0"),
        ("override_scale", "ALTER TABLE design_group_rules ADD COLUMN override_scale REAL NOT NULL DEFAULT 1.0"),
        ("is_pinned", "ALTER TABLE design_group_rules ADD COLUMN is_pinned INTEGER NOT NULL DEFAULT 0"),
    ] {
        if !gr_cols.contains(col) {
            conn.execute(ddl, [])?;
        }
    }
    if gr_added_offset_x {
        conn.execute(
            "UPDATE design_group_rules SET override_offset_x = relative_delta_x WHERE relative_delta_x != 0.0",
            [],
        )?;
    }

    let sm_cols = table_column_names(conn, "design_subtree_mounts")?;
    let sm_added_offset_x = !sm_cols.contains("override_offset_x");
    for (col, ddl) in [
        ("target_zone_id", "ALTER TABLE design_subtree_mounts ADD COLUMN target_zone_id TEXT"),
        ("detach_from_level_bands", "ALTER TABLE design_subtree_mounts ADD COLUMN detach_from_level_bands INTEGER NOT NULL DEFAULT 0"),
        ("auto_x", "ALTER TABLE design_subtree_mounts ADD COLUMN auto_x REAL NOT NULL DEFAULT 0.0"),
        ("auto_y", "ALTER TABLE design_subtree_mounts ADD COLUMN auto_y REAL NOT NULL DEFAULT 0.0"),
        ("auto_rotation_deg", "ALTER TABLE design_subtree_mounts ADD COLUMN auto_rotation_deg REAL NOT NULL DEFAULT 0.0"),
        ("auto_scale", "ALTER TABLE design_subtree_mounts ADD COLUMN auto_scale REAL NOT NULL DEFAULT 1.0"),
        ("override_offset_x", "ALTER TABLE design_subtree_mounts ADD COLUMN override_offset_x REAL NOT NULL DEFAULT 0.0"),
        ("override_offset_y", "ALTER TABLE design_subtree_mounts ADD COLUMN override_offset_y REAL NOT NULL DEFAULT 0.0"),
        ("override_rotation_deg", "ALTER TABLE design_subtree_mounts ADD COLUMN override_rotation_deg REAL NOT NULL DEFAULT 0.0"),
        ("override_scale", "ALTER TABLE design_subtree_mounts ADD COLUMN override_scale REAL NOT NULL DEFAULT 1.0"),
        ("is_pinned", "ALTER TABLE design_subtree_mounts ADD COLUMN is_pinned INTEGER NOT NULL DEFAULT 0"),
    ] {
        if !sm_cols.contains(col) {
            conn.execute(ddl, [])?;
        }
    }
    if sm_added_offset_x {
        conn.execute(
            "UPDATE design_subtree_mounts SET override_offset_x = relative_delta_x WHERE relative_delta_x != 0.0",
            [],
        )?;
    }

    let ew_cols = table_column_names(conn, "design_edge_waypoints")?;
    for (col, ddl) in [
        ("bus_offset_delta", "ALTER TABLE design_edge_waypoints ADD COLUMN bus_offset_delta REAL NOT NULL DEFAULT 0.0"),
        ("custom_waypoints_json", "ALTER TABLE design_edge_waypoints ADD COLUMN custom_waypoints_json TEXT NOT NULL DEFAULT '[]'"),
        ("is_pinned", "ALTER TABLE design_edge_waypoints ADD COLUMN is_pinned INTEGER NOT NULL DEFAULT 0"),
    ] {
        if !ew_cols.contains(col) {
            conn.execute(ddl, [])?;
        }
    }

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS design_ai_token_map (
            document_id TEXT NOT NULL,
            entity_kind TEXT NOT NULL,
            real_id TEXT NOT NULL,
            token_id TEXT NOT NULL,
            created_at TEXT NOT NULL,
            PRIMARY KEY (document_id, entity_kind, real_id),
            UNIQUE (document_id, token_id),
            FOREIGN KEY(document_id) REFERENCES design_documents(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_design_ai_tokens_doc ON design_ai_token_map(document_id);",
    )?;

    let ra_cols = table_column_names(conn, "root_ancestors")?;
    if !ra_cols.is_empty() {
        for (col, ddl) in [
            ("name", "ALTER TABLE root_ancestors ADD COLUMN name TEXT NOT NULL DEFAULT ''"),
            ("short_code", "ALTER TABLE root_ancestors ADD COLUMN short_code TEXT NOT NULL DEFAULT ''"),
            ("color", "ALTER TABLE root_ancestors ADD COLUMN color TEXT NOT NULL DEFAULT ''"),
            ("notes", "ALTER TABLE root_ancestors ADD COLUMN notes TEXT NOT NULL DEFAULT ''"),
        ] {
            if !ra_cols.contains(col) {
                conn.execute(ddl, [])?;
            }
        }
    }

    let lbc_cols = table_column_names(conn, "latex_book_configs")?;
    let lb_cols = table_column_names(conn, "lineage_branches")?;
    if !lbc_cols.is_empty() {
        if !lbc_cols.contains("template_config_json") {
            conn.execute(
                "ALTER TABLE latex_book_configs ADD COLUMN template_config_json TEXT",
                [],
            )?;
        }
        if !lbc_cols.contains("excluded_branch_ids_json") {
            conn.execute(
                "ALTER TABLE latex_book_configs ADD COLUMN excluded_branch_ids_json TEXT NOT NULL DEFAULT '[]'",
                [],
            )?;
        }
        if !lbc_cols.contains("branches_migrated") {
            conn.execute(
                "ALTER TABLE latex_book_configs ADD COLUMN branches_migrated INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }

        // One-time idempotent migration of selected_branch_ids_json -> lineage_branches
        if !lb_cols.is_empty() {
            let pending_migrations: Vec<(String, String, String)> = {
                let mut stmt = conn.prepare(
                    "SELECT root_person_id, selected_branch_ids_json, updated_at
                     FROM latex_book_configs
                     WHERE COALESCE(branches_migrated, 0) = 0",
                )?;
                let rows = stmt.query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                })?;
                rows.filter_map(Result::ok).collect()
            };

            for (root_person_id, json_str, updated_at) in pending_migrations {
                if let Ok(anchor_ids) = serde_json::from_str::<Vec<String>>(&json_str) {
                    for anchor_id in anchor_ids {
                        let anchor_trimmed = anchor_id.trim();
                        if anchor_trimmed.is_empty() || anchor_trimmed == root_person_id {
                            continue;
                        }
                        // Ensure both referenced individuals exist before inserting into lineage_branches
                        let root_exists: bool = conn
                            .query_row(
                                "SELECT EXISTS(SELECT 1 FROM individuals WHERE id = ?1)",
                                [&root_person_id],
                                |r| r.get(0),
                            )
                            .unwrap_or(false);
                        let anchor_exists: bool = conn
                            .query_row(
                                "SELECT EXISTS(SELECT 1 FROM individuals WHERE id = ?1)",
                                [anchor_trimmed],
                                |r| r.get(0),
                            )
                            .unwrap_or(false);
                        if root_exists && anchor_exists {
                            let branch_id = uuid::Uuid::new_v4().to_string();
                            let ts = if updated_at.trim().is_empty() {
                                chrono::Utc::now().to_rfc3339()
                            } else {
                                updated_at.clone()
                            };
                            conn.execute(
                                "INSERT OR IGNORE INTO lineage_branches
                                 (id, root_person_id, anchor_person_id, name, short_code, color, notes, created_at, updated_at)
                                 VALUES (?1, ?2, ?3, '', '', '', '', ?4, ?4)",
                                rusqlite::params![branch_id, root_person_id, anchor_trimmed, ts],
                            )?;
                        }
                    }
                }
                conn.execute(
                    "UPDATE latex_book_configs SET branches_migrated = 1 WHERE root_person_id = ?1",
                    [&root_person_id],
                )?;
            }
        }
    }

    Ok(())
}

/// Generiert den nächsten Henry-Code ohne Punkt (z.B. 1, 11, 1A)
pub fn generate_next_henry_code(parent_code: &str, child_index: usize) -> String {
    let suffix = match child_index {
        1..=9 => child_index.to_string(),
        10 => "A".to_string(),
        11 => "B".to_string(),
        12 => "C".to_string(),
        13 => "D".to_string(),
        14 => "E".to_string(),
        15 => "F".to_string(),
        16 => "G".to_string(),
        17 => "H".to_string(),
        18 => "I".to_string(),
        19 => "J".to_string(),
        20 => "K".to_string(),
        _ => format!("X{}", child_index),
    };

    if parent_code.is_empty() {
        suffix
    } else {
        format!("{}{}", parent_code, suffix)
    }
}

/// Ermittelt die nächste freie/inkrementelle XREF-ID für eine Person basierend auf dem höchsten vorhandenen Wert
pub fn get_next_individual_id(conn: &Connection) -> Result<String, String> {
    let mut stmt = conn
        .prepare("SELECT id FROM individuals")
        .map_err(|e| e.to_string())?;
    let ids: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();

    let mut max_num: Option<u64> = None;
    let mut best_prefix = "I".to_string();

    for id in &ids {
        let trimmed = id.trim().trim_matches('@');
        if let Some(digit_start) = trimmed.find(|c: char| c.is_ascii_digit()) {
            let (prefix, rest) = trimmed.split_at(digit_start);
            if rest.chars().all(|c| c.is_ascii_digit()) {
                if let Ok(num) = rest.parse::<u64>() {
                    match max_num {
                        None => {
                            max_num = Some(num);
                            best_prefix = prefix.to_string();
                        }
                        Some(curr_max) if num > curr_max => {
                            max_num = Some(num);
                            best_prefix = prefix.to_string();
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    match max_num {
        Some(max) => Ok(format!("{}{}", best_prefix, max + 1)),
        None => Ok("I1".to_string()),
    }
}

