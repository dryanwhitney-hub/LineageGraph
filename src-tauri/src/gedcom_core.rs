use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::Path;

const MAX_GEDCOM_BYTES: u64 = 256 * 1024 * 1024; // 256 MB Schutzlimit (z. B. gegen ZIP-Bomben)

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GedcomVersion {
    V5_5,
    V5_5_1,
    V5_5El,
    V5_5_5,
    V7_0,
    Unknown,
}

impl GedcomVersion {
    pub fn display_label(&self, raw_vers: Option<&str>) -> String {
        match self {
            GedcomVersion::V5_5 => "GEDCOM 5.5".to_string(),
            GedcomVersion::V5_5_1 => "GEDCOM 5.5.1".to_string(),
            GedcomVersion::V5_5El => "GEDCOM 5.5EL".to_string(),
            GedcomVersion::V5_5_5 => "GEDCOM 5.5.5".to_string(),
            GedcomVersion::V7_0 => match raw_vers {
                Some(v) if !v.trim().is_empty() => format!("GEDCOM {}", v.trim()),
                _ => "GEDCOM 7.0".to_string(),
            },
            GedcomVersion::Unknown => match raw_vers {
                Some(v) if !v.trim().is_empty() => format!("GEDCOM {}", v.trim()),
                _ => "GEDCOM (Unbekannt)".to_string(),
            },
        }
    }

    pub fn is_v7(self) -> bool {
        matches!(self, GedcomVersion::V7_0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedName {
    pub is_primary: bool,
    pub full_value: String,
    pub name_type: Option<String>,
    pub type_phrase: Option<String>,
    pub given_name: Option<String>,
    pub surname: Option<String>,
    pub prefix: Option<String>,
    pub nickname: Option<String>,
    pub surname_prefix: Option<String>,
    pub suffix: Option<String>,
    pub lang: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedAssociation {
    pub target_xref: Option<String>,
    pub target_phrase: Option<String>,
    pub role: Option<String>,
    pub role_phrase: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedEvent {
    pub tag: String,
    pub event_kind: String, // "event" | "attribute" | "non_event"
    pub event_type: Option<String>,
    pub value_text: Option<String>,
    pub date_str: Option<String>,
    pub sort_date: Option<String>,
    pub date_time: Option<String>,
    pub place: Option<String>,
    pub place_lat: Option<f64>,
    pub place_lng: Option<f64>,
    pub cause: Option<String>,
    pub age: Option<String>,
    pub agency: Option<String>,
    pub restriction: Option<String>,
    pub notes: Option<String>,
    pub associations: Vec<ParsedAssociation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedFamcLink {
    pub family_xref: String,
    pub pedigree: String, // BIRTH | ADOPTED | FOSTER | SEALING | OTHER
    pub pedigree_phrase: Option<String>,
    pub status: Option<String>, // PROVEN | CHALLENGED | DISPROVEN
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedExternalId {
    pub kind: String, // EXID | REFN | UID
    pub value: String,
    pub type_uri: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ParsedIndividual {
    pub xref: String,
    pub given_name: Option<String>,
    pub surname: Option<String>,
    pub sex: String,
    pub birth_date: Option<String>,
    pub birth_place: Option<String>,
    pub death_date: Option<String>,
    pub death_place: Option<String>,
    pub uid: Option<String>,
    pub restriction: Option<String>,
    pub json_data: serde_json::Value,
    pub famc: Vec<String>,
    pub famc_links: Vec<ParsedFamcLink>,
    pub fams: Vec<String>,
    pub names: Vec<ParsedName>,
    pub events: Vec<ParsedEvent>,
    pub associations: Vec<ParsedAssociation>,
    pub external_ids: Vec<ParsedExternalId>,
}

#[derive(Debug, Clone)]
pub struct ParsedFamily {
    pub xref: String,
    pub husband_xref: Option<String>,
    pub wife_xref: Option<String>,
    pub marriage_date: Option<String>,
    pub marriage_place: Option<String>,
    pub marriage_type: Option<String>,
    pub divorce_date: Option<String>,
    pub is_divorced: bool,
    pub is_unmarried: bool,
    pub is_separated: bool,
    pub separation_date: Option<String>,
    pub restriction: Option<String>,
    pub json_data: serde_json::Value,
    pub children_xrefs: Vec<String>,
    pub events: Vec<ParsedEvent>,
}

#[derive(Debug, Clone)]
pub struct ParsedGedcom {
    pub version: GedcomVersion,
    pub version_label: String,
    pub encoding_label: String,
    pub is_gedzip: bool,
    pub warnings: Vec<String>,
    pub individuals: Vec<ParsedIndividual>,
    pub families: Vec<ParsedFamily>,
}

#[derive(Debug, Clone)]
struct RawLine {
    level: u8,
    tag: String,
    value: Option<String>,
}

#[derive(Debug, Clone)]
struct RawRecord {
    xref: String,
    tag: String,
    value: Option<String>,
    lines: Vec<RawLine>,
}

#[derive(Debug, Clone)]
struct L1Node {
    tag: String,
    value: String,
    has_value: bool,
    sublines: Vec<RawLine>,
}

/// Liest Rohbytes aus einer `.ged`/`.gedcom`-Datei oder einem GEDZIP-Archiv (`.gdz`).
fn read_gedcom_raw_bytes(path: &Path) -> Result<(Vec<u8>, bool), String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("Fehler beim Öffnen: {}", e))?;
    if meta.len() > MAX_GEDCOM_BYTES {
        return Err("GEDCOM-Datei überschreitet das zulässige Größenlimit von 256 MB.".to_string());
    }

    let mut file = File::open(path).map_err(|e| format!("Fehler beim Öffnen: {}", e))?;
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.read_to_end(&mut bytes)
        .map_err(|e| format!("Fehler beim Lesen: {}", e))?;

    let is_gdz_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("gdz"));
    let is_zip_magic = bytes.len() >= 4 && bytes[0..4] == [0x50, 0x4B, 0x03, 0x04];

    if is_gdz_ext || is_zip_magic {
        let cursor = Cursor::new(bytes);
        let mut archive = zip::ZipArchive::new(cursor)
            .map_err(|e| format!("Ungültiges GEDZIP-Archiv (.gdz): {}", e))?;

        let mut preferred_idx: Option<usize> = None;
        let mut fallback_idx: Option<usize> = None;

        for i in 0..archive.len() {
            let entry = archive
                .by_index(i)
                .map_err(|e| format!("Fehler beim Lesen des GEDZIP-Eintrags: {}", e))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry
                .name()
                .map_err(|e| format!("Fehler beim Lesen des GEDZIP-Eintragsnamens: {}", e))?
                .replace('\\', "/");
            if name.starts_with("__MACOSX/") {
                continue;
            }
            if name.eq_ignore_ascii_case("gedcom.ged") {
                preferred_idx = Some(i);
                break;
            }
            let lower = name.to_ascii_lowercase();
            if lower.ends_with("/gedcom.ged") && preferred_idx.is_none() {
                preferred_idx = Some(i);
            } else if (lower.ends_with(".ged") || lower.ends_with(".gedcom")) && fallback_idx.is_none()
            {
                fallback_idx = Some(i);
            }
        }

        let target_idx = preferred_idx.or(fallback_idx).ok_or_else(|| {
            "Im GEDZIP-Archiv wurde keine GEDCOM-Datei (gedcom.ged / *.ged) gefunden.".to_string()
        })?;

        let entry = archive
            .by_index(target_idx)
            .map_err(|e| format!("Fehler beim Öffnen von gedcom.ged im Archiv: {}", e))?;
        if entry.size() > MAX_GEDCOM_BYTES {
            return Err("Entpackte gedcom.ged überschreitet das Größenlimit von 256 MB.".to_string());
        }

        let mut ged_bytes = Vec::new();
        entry
            .take(MAX_GEDCOM_BYTES + 1)
            .read_to_end(&mut ged_bytes)
            .map_err(|e| format!("Fehler beim Entpacken von gedcom.ged: {}", e))?;
        if ged_bytes.len() as u64 > MAX_GEDCOM_BYTES {
            return Err("Entpackte gedcom.ged überschreitet das Größenlimit von 256 MB.".to_string());
        }
        Ok((ged_bytes, true))
    } else {
        Ok((bytes, false))
    }
}

/// Ermittelt einen Hinweis auf `1 CHAR ...` aus den ersten Bytes (ASCII-Scan).
fn detect_header_char_hint(bytes: &[u8]) -> Option<String> {
    let preview_len = bytes.len().min(8192);
    let lossy = String::from_utf8_lossy(&bytes[..preview_len]);
    for line in lossy.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("1 CHAR ") {
            return Some(rest.trim().to_ascii_uppercase());
        }
        if trimmed == "0 TRLR" || (trimmed.starts_with("0 @") && !trimmed.contains("HEAD")) {
            break;
        }
    }
    None
}

/// Dekodiert UTF-16 (LE oder BE) zu String.
fn decode_utf16(bytes: &[u8], little_endian: bool) -> Result<String, String> {
    if bytes.len() % 2 != 0 {
        return Err("Ungültige UTF-16-Byte-Länge in GEDCOM-Datei.".to_string());
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| {
            if little_endian {
                u16::from_le_bytes([c[0], c[1]])
            } else {
                u16::from_be_bytes([c[0], c[1]])
            }
        })
        .collect();
    let s = String::from_utf16(&units)
        .map_err(|e| format!("Ungültige UTF-16-Kodierung in GEDCOM-Datei: {}", e))?;
    Ok(s.strip_prefix('\u{FEFF}').unwrap_or(&s).to_string())
}

/// Dekodiert Windows-1252 (CP1252) / Latin-1 Bytes zu UTF-8 String.
fn decode_windows_1252(bytes: &[u8]) -> String {
    const CP1252_80_9F: [char; 32] = [
        '\u{20AC}', '\u{FFFD}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{FFFD}',
        '\u{017D}', '\u{FFFD}', '\u{FFFD}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}',
        '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}',
        '\u{0153}', '\u{FFFD}', '\u{017E}', '\u{0178}',
    ];
    let mut out = String::with_capacity(bytes.len());
    for &b in bytes {
        match b {
            0x00..=0x7F => out.push(b as char),
            0x80..=0x9F => out.push(CP1252_80_9F[(b - 0x80) as usize]),
            0xA0..=0xFF => out.push(b as char),
        }
    }
    out
}

/// Wandelt gängige ANSEL-Kombinationsdiakritika (0xE0..0xFE vor Basiszeichen) und Sonderzeichen in Unicode um.
fn decode_ansel(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b < 0x80 {
            out.push(b as char);
            i += 1;
            continue;
        }

        // ANSEL-Kombinationszeichen (stehen vor dem Basisbuchstaben)
        if (0xE0..=0xFE).contains(&b) && i + 1 < bytes.len() {
            let next = bytes[i + 1];
            let composed = match (b, next) {
                // Trema / Umlaut (0xE8)
                (0xE8, b'a') => Some('ä'),
                (0xE8, b'A') => Some('Ä'),
                (0xE8, b'o') => Some('ö'),
                (0xE8, b'O') => Some('Ö'),
                (0xE8, b'u') => Some('ü'),
                (0xE8, b'U') => Some('Ü'),
                (0xE8, b'e') => Some('ë'),
                (0xE8, b'E') => Some('Ë'),
                (0xE8, b'i') => Some('ï'),
                (0xE8, b'I') => Some('Ï'),
                (0xE8, b'y') => Some('ÿ'),
                // Gravis (0xE1)
                (0xE1, b'a') => Some('à'),
                (0xE1, b'A') => Some('À'),
                (0xE1, b'e') => Some('è'),
                (0xE1, b'E') => Some('È'),
                (0xE1, b'i') => Some('ì'),
                (0xE1, b'I') => Some('Ì'),
                (0xE1, b'o') => Some('ò'),
                (0xE1, b'O') => Some('Ò'),
                (0xE1, b'u') => Some('ù'),
                (0xE1, b'U') => Some('Ù'),
                // Akut (0xE2)
                (0xE2, b'a') => Some('á'),
                (0xE2, b'A') => Some('Á'),
                (0xE2, b'e') => Some('é'),
                (0xE2, b'E') => Some('É'),
                (0xE2, b'i') => Some('í'),
                (0xE2, b'I') => Some('Í'),
                (0xE2, b'o') => Some('ó'),
                (0xE2, b'O') => Some('Ó'),
                (0xE2, b'u') => Some('ú'),
                (0xE2, b'U') => Some('Ú'),
                (0xE2, b'y') => Some('ý'),
                (0xE2, b'Y') => Some('Ý'),
                // Zirkumflex (0xE3)
                (0xE3, b'a') => Some('â'),
                (0xE3, b'A') => Some('Â'),
                (0xE3, b'e') => Some('ê'),
                (0xE3, b'E') => Some('Ê'),
                (0xE3, b'i') => Some('î'),
                (0xE3, b'I') => Some('Î'),
                (0xE3, b'o') => Some('ô'),
                (0xE3, b'O') => Some('Ô'),
                (0xE3, b'u') => Some('û'),
                (0xE3, b'U') => Some('Û'),
                // Tilde (0xE4)
                (0xE4, b'a') => Some('ã'),
                (0xE4, b'A') => Some('Ã'),
                (0xE4, b'n') => Some('ñ'),
                (0xE4, b'N') => Some('Ñ'),
                (0xE4, b'o') => Some('õ'),
                (0xE4, b'O') => Some('Õ'),
                // Ring (0xEA)
                (0xEA, b'a') => Some('å'),
                (0xEA, b'A') => Some('Å'),
                // Cedilla (0xF0)
                (0xF0, b'c') => Some('ç'),
                (0xF0, b'C') => Some('Ç'),
                _ => None,
            };
            if let Some(ch) = composed {
                out.push(ch);
                i += 2;
                continue;
            }
        }

        // ANSEL-Sonderzeichen (ohne Kombination)
        let mapped = match b {
            0xA1 => 'Ł',
            0xA2 => 'Ø',
            0xA3 => 'Đ',
            0xA4 => 'Þ',
            0xA5 => 'Æ',
            0xA6 => 'Œ',
            0xA8 => '·',
            0xAA => '®',
            0xAB => '±',
            0xB1 => 'ł',
            0xB2 => 'ø',
            0xB3 => 'đ',
            0xB4 => 'þ',
            0xB5 => 'æ',
            0xB6 => 'œ',
            0xB9 => '£',
            0xBA => 'ð',
            0xC3 => '©',
            0xC5 => '¿',
            0xC6 => '¡',
            0xCF => 'ß', // In vielen historischen GEDCOM-Exporten für Eszett genutzt
            _ => b as char,
        };
        out.push(mapped);
        i += 1;
    }
    out
}

/// Dekodiert GEDCOM-Rohbytes mit automatischem Encoding-Fallback (UTF-8/BOM, UTF-16 LE/BE, ANSEL, Windows-1252).
fn decode_gedcom_bytes(bytes: &[u8]) -> Result<(String, String, Vec<String>), String> {
    let mut warnings = Vec::new();

    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let text = std::str::from_utf8(&bytes[3..])
            .map_err(|_| "Ungültige UTF-8-Bytefolge nach UTF-8-BOM.".to_string())?;
        return Ok((text.to_string(), "UTF-8 (BOM)".to_string(), warnings));
    }

    if bytes.starts_with(&[0xFF, 0xFE]) {
        let text = decode_utf16(&bytes[2..], true)?;
        return Ok((text, "UTF-16 LE".to_string(), warnings));
    }

    if bytes.starts_with(&[0xFE, 0xFF]) {
        let text = decode_utf16(&bytes[2..], false)?;
        return Ok((text, "UTF-16 BE".to_string(), warnings));
    }

    // Heuristik für UTF-16 ohne BOM bei ASCII-Zeilenanfang ("0 ")
    if bytes.len() >= 4 && bytes[0] == b'0' && bytes[1] == 0 && bytes[3] == 0 {
        if let Ok(text) = decode_utf16(bytes, true) {
            return Ok((text, "UTF-16 LE".to_string(), warnings));
        }
    }
    if bytes.len() >= 4 && bytes[0] == 0 && bytes[1] == b'0' && bytes[2] == 0 {
        if let Ok(text) = decode_utf16(bytes, false) {
            return Ok((text, "UTF-16 BE".to_string(), warnings));
        }
    }

    if let Ok(utf8_text) = std::str::from_utf8(bytes) {
        return Ok((utf8_text.to_string(), "UTF-8".to_string(), warnings));
    }

    // Automatischer Fallback bei Nicht-UTF-8-Dateien
    let char_hint = detect_header_char_hint(bytes);
    if char_hint.as_deref() == Some("ANSEL") {
        let decoded = decode_ansel(bytes);
        warnings.push(
            "Automatischer Zeichensatz-Fallback: ANSEL wurde nach UTF-8 konvertiert.".to_string(),
        );
        return Ok((decoded, "ANSEL (Fallback)".to_string(), warnings));
    }

    let decoded = decode_windows_1252(bytes);
    let label = match char_hint.as_deref() {
        Some(c) if !c.is_empty() => format!("{} -> Windows-1252 (Fallback)", c),
        _ => "Windows-1252 / Latin-1 (Fallback)".to_string(),
    };
    warnings.push(
        "Automatischer Zeichensatz-Fallback: Datei war nicht UTF-8-kodiert und wurde als Windows-1252 / Latin-1 eingelesen.".to_string(),
    );
    Ok((decoded, label, warnings))
}

/// Parst eine einzelne GEDCOM-Zeile unter Beibehaltung signifikanter Leerzeichen im Wert (wichtig für CONC).
fn parse_gedcom_line(raw_line: &str) -> Option<(u8, String, Option<String>)> {
    let without_eol = raw_line.trim_end_matches(&['\r', '\n'][..]);
    let trimmed_start = without_eol
        .trim_start_matches('\u{FEFF}')
        .trim_start_matches(|c: char| c == ' ' || c == '\t');
    if trimmed_start.trim().is_empty() {
        return None;
    }

    let space_idx = trimmed_start.find(' ')?;
    let level = trimmed_start[..space_idx].parse::<u8>().ok()?;
    let after_level = trimmed_start[space_idx + 1..].trim_start_matches(' ');
    if after_level.is_empty() {
        return None;
    }

    if let Some(next_space) = after_level.find(' ') {
        let token = after_level[..next_space].trim();
        let rest = &after_level[next_space + 1..];
        let val = if rest.is_empty() {
            None
        } else {
            Some(rest.to_string())
        };
        Some((level, token.to_string(), val))
    } else {
        Some((level, after_level.trim().to_string(), None))
    }
}

fn unescape_gedcom_text(text: &str, version: GedcomVersion) -> String {
    if version.is_v7() {
        if let Some(stripped) = text.strip_prefix("@@") {
            format!("@{}", stripped)
        } else {
            text.to_string()
        }
    } else {
        text.replace("@@", "@")
    }
}

fn extract_xref(raw: &str) -> Option<String> {
    let cleaned = raw.trim().replace('@', "");
    let trimmed = cleaned.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("VOID") {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn is_pointer_ref(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.starts_with('@') && t.ends_with('@') && !t.starts_with("@@") && t.len() >= 3 {
        extract_xref(t)
    } else {
        None
    }
}

fn detect_version_and_warnings(
    records: &[RawRecord],
    warnings: &mut Vec<String>,
) -> (GedcomVersion, Option<String>) {
    let mut raw_vers: Option<String> = None;
    let mut header_char: Option<String> = None;

    if let Some(head) = records.iter().find(|r| r.tag == "HEAD") {
        let mut in_gedc = false;
        for line in &head.lines {
            if line.level == 1 {
                in_gedc = line.tag == "GEDC";
                if line.tag == "CHAR" {
                    header_char = line.value.as_ref().map(|v| v.trim().to_ascii_uppercase());
                }
            } else if in_gedc && line.level == 2 && line.tag == "VERS" {
                raw_vers = line.value.as_ref().map(|v| v.trim().to_string());
            }
        }
    }

    let has_el_loc = records.iter().any(|r| r.tag == "_LOC");

    let version = if let Some(ref v) = raw_vers {
        if v.starts_with("7.") || v == "7" {
            GedcomVersion::V7_0
        } else if v == "5.5.5" {
            GedcomVersion::V5_5_5
        } else if has_el_loc {
            GedcomVersion::V5_5El
        } else if v == "5.5.1" {
            GedcomVersion::V5_5_1
        } else if v == "5.5" {
            GedcomVersion::V5_5
        } else {
            warnings.push(format!(
                "Unbekannte GEDCOM-Header-Version '{}' erkannt; Import erfolgt kompatibilitätsbasiert.",
                v
            ));
            GedcomVersion::Unknown
        }
    } else if has_el_loc {
        GedcomVersion::V5_5El
    } else {
        GedcomVersion::Unknown
    };

    if version == GedcomVersion::V7_0 && header_char.as_deref().is_some_and(|c| c != "UTF-8") {
        warnings.push(format!(
            "GEDCOM-7.0-Datei enthält veralteten CHAR-Eintrag ({}).",
            header_char.unwrap_or_default()
        ));
    }

    (version, raw_vers)
}

/// Baut aus den Level-1- und Sub-Zeilen eines Records strukturierte L1Nodes inkl. CONT/CONC-Zusammenführung.
fn collect_l1_nodes(lines: &[RawLine], version: GedcomVersion) -> Vec<L1Node> {
    let mut nodes: Vec<L1Node> = Vec::new();
    for line in lines {
        if line.level == 1 {
            if (line.tag == "CONT" || line.tag == "CONC") && !nodes.is_empty() {
                if let Some(last) = nodes.last_mut() {
                    let chunk = line
                        .value
                        .as_deref()
                        .map(|v| unescape_gedcom_text(v, version))
                        .unwrap_or_default();
                    if line.tag == "CONT" {
                        last.value.push('\n');
                    }
                    last.value.push_str(&chunk);
                    last.has_value = true;
                    continue;
                }
            }
            let val = line
                .value
                .as_deref()
                .map(|v| unescape_gedcom_text(v, version))
                .unwrap_or_default();
            nodes.push(L1Node {
                tag: line.tag.clone(),
                value: val,
                has_value: line.value.is_some(),
                sublines: Vec::new(),
            });
        } else if line.level == 2 && (line.tag == "CONT" || line.tag == "CONC") {
            if let Some(last) = nodes.last_mut() {
                if last.sublines.is_empty() {
                    let chunk = line
                        .value
                        .as_deref()
                        .map(|v| unescape_gedcom_text(v, version))
                        .unwrap_or_default();
                    if line.tag == "CONT" {
                        if last.has_value {
                            last.value.push('\n');
                        }
                    }
                    last.value.push_str(&chunk);
                    last.has_value = true;
                    continue;
                }
                last.sublines.push(line.clone());
            }
        } else if line.level >= 2 {
            if let Some(last) = nodes.last_mut() {
                last.sublines.push(line.clone());
            }
        }
    }
    nodes
}

/// Sammelt Level-2-Tags eines L1Node unter Berücksichtigung von Level-3+ CONT/CONC.
fn collect_l2_entries(sublines: &[RawLine], version: GedcomVersion) -> Vec<(String, String, Vec<RawLine>)> {
    let mut entries: Vec<(String, String, Vec<RawLine>)> = Vec::new();
    for line in sublines {
        if line.level == 2 {
            let val = line
                .value
                .as_deref()
                .map(|v| unescape_gedcom_text(v, version))
                .unwrap_or_default();
            entries.push((line.tag.clone(), val, Vec::new()));
        } else if line.level >= 3 {
            if let Some(last) = entries.last_mut() {
                if line.level == 3 && (line.tag == "CONT" || line.tag == "CONC") {
                    let chunk = line
                        .value
                        .as_deref()
                        .map(|v| unescape_gedcom_text(v, version))
                        .unwrap_or_default();
                    if line.tag == "CONT" {
                        last.1.push('\n');
                    }
                    last.1.push_str(&chunk);
                } else {
                    last.2.push(line.clone());
                }
            }
        }
    }
    entries
}

/// Kombiniert ein GEDCOM-7.0 `DATE` + untergeordnetes `PHRASE` zu einem kompatiblen internen Datumsstring.
fn merge_date_and_phrase(date_val: &str, deep_lines: &[RawLine], version: GedcomVersion) -> Option<String> {
    let trimmed_date = date_val.trim();
    let phrase_opt = deep_lines
        .iter()
        .find(|l| l.level == 3 && l.tag == "PHRASE")
        .and_then(|l| l.value.as_deref())
        .map(|v| unescape_gedcom_text(v, version).trim().to_string())
        .filter(|s| !s.is_empty());

    match (trimmed_date.is_empty(), phrase_opt) {
        (true, Some(phrase)) => Some(format!("({})", phrase)),
        (false, Some(phrase)) => {
            if trimmed_date.to_ascii_uppercase().starts_with("INT ") {
                Some(trimmed_date.to_string())
            } else {
                Some(format!("INT {} ({})", trimmed_date, phrase))
            }
        }
        (false, None) => Some(trimmed_date.to_string()),
        (true, None) => None,
    }
}

const INDI_EVENT_TAGS: &[&str] = &[
    "ADOP", "BAPM", "BARM", "BASM", "BIRT", "BLES", "BURI", "CENS", "CHR", "CHRA", "CONF", "CREM",
    "DEAT", "EMIG", "EVEN", "FCOM", "GRAD", "IMMI", "NATU", "ORDN", "PROB", "RETI", "WILL",
];

const INDI_ATTR_TAGS: &[&str] = &[
    "CAST", "DSCR", "EDUC", "FACT", "IDNO", "NATI", "NCHI", "NMR", "OCCU", "PROP", "RELI", "RESI",
    "SSN", "TITL",
];

const FAM_EVENT_TAGS: &[&str] = &[
    "ANUL", "CENS", "DIV", "DIVF", "ENGA", "EVEN", "MARB", "MARC", "MARL", "MARR", "MARS", "RESI",
];

const FAM_ATTR_TAGS: &[&str] = &["FACT", "NCHI"];

fn parse_gedcom_coord(raw: &str) -> Option<f64> {
    let t = raw.trim().to_ascii_uppercase();
    if t.is_empty() {
        return None;
    }
    let (sign, num_str) = if let Some(rest) = t.strip_prefix('N').or_else(|| t.strip_prefix('E')) {
        (1.0, rest.trim())
    } else if let Some(rest) = t.strip_prefix('S').or_else(|| t.strip_prefix('W')) {
        (-1.0, rest.trim())
    } else {
        (1.0, t.as_str())
    };
    num_str.parse::<f64>().ok().map(|v| v * sign)
}

fn normalize_resn(raw: &str) -> Option<String> {
    let mut tokens: Vec<&'static str> = Vec::new();
    for part in raw.split(|c: char| c == ',' || c.is_whitespace()) {
        match part.trim().to_ascii_uppercase().as_str() {
            "CONFIDENTIAL" => {
                if !tokens.contains(&"CONFIDENTIAL") {
                    tokens.push("CONFIDENTIAL");
                }
            }
            "LOCKED" => {
                if !tokens.contains(&"LOCKED") {
                    tokens.push("LOCKED");
                }
            }
            "PRIVACY" => {
                if !tokens.contains(&"PRIVACY") {
                    tokens.push("PRIVACY");
                }
            }
            _ => {}
        }
    }
    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(", "))
    }
}

fn parse_event_from_node(
    node: &L1Node,
    l2_entries: &[(String, String, Vec<RawLine>)],
    event_kind: &str,
    tag_override: Option<String>,
    locations: &HashMap<String, String>,
    shared_notes: &HashMap<String, (String, Option<String>, Option<String>)>,
    version: GedcomVersion,
) -> ParsedEvent {
    let mut event_type: Option<String> = None;
    let mut date_str: Option<String> = None;
    let mut sort_date: Option<String> = None;
    let mut date_time: Option<String> = None;
    let mut place: Option<String> = None;
    let mut place_lat: Option<f64> = None;
    let mut place_lng: Option<f64> = None;
    let mut cause: Option<String> = None;
    let mut age: Option<String> = None;
    let mut agency: Option<String> = None;
    let mut restriction: Option<String> = None;
    let mut notes_list: Vec<String> = Vec::new();
    let mut associations: Vec<ParsedAssociation> = Vec::new();

    for (l2_tag, l2_val, deep_lines) in l2_entries {
        match l2_tag.as_str() {
            "TYPE" => {
                let v = l2_val.trim();
                if !v.is_empty() {
                    event_type = Some(v.to_string());
                }
            }
            "DATE" => {
                date_str = merge_date_and_phrase(l2_val, deep_lines, version);
                if let Some(t) = deep_lines
                    .iter()
                    .find(|l| l.level == 3 && l.tag == "TIME")
                    .and_then(|l| l.value.as_deref())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                {
                    date_time = Some(t);
                }
            }
            "SDATE" => {
                let v = l2_val.trim();
                if !v.is_empty() {
                    sort_date = Some(v.to_string());
                }
            }
            "PLAC" => {
                let mut resolved = l2_val.trim().to_string();
                if resolved.is_empty() {
                    if let Some(loc_ref) = deep_lines
                        .iter()
                        .find(|l| l.level == 3 && l.tag == "_LOC")
                        .and_then(|l| l.value.as_deref())
                        .and_then(extract_xref)
                    {
                        if let Some(loc_name) = locations.get(&loc_ref) {
                            resolved = loc_name.clone();
                        }
                    }
                }
                if !resolved.is_empty() {
                    place = Some(resolved);
                }
                for dl in deep_lines {
                    if dl.tag == "LATI" {
                        if let Some(v) = dl.value.as_deref().and_then(parse_gedcom_coord) {
                            place_lat = Some(v);
                        }
                    } else if dl.tag == "LONG" {
                        if let Some(v) = dl.value.as_deref().and_then(parse_gedcom_coord) {
                            place_lng = Some(v);
                        }
                    }
                }
            }
            "_LOC" => {
                if place.is_none() {
                    if let Some(loc_ref) = extract_xref(l2_val) {
                        if let Some(loc_name) = locations.get(&loc_ref) {
                            place = Some(loc_name.clone());
                        }
                    }
                }
            }
            "CAUS" => {
                let v = l2_val.trim();
                if !v.is_empty() {
                    cause = Some(v.to_string());
                }
            }
            "AGE" => {
                let v = l2_val.trim();
                if !v.is_empty() {
                    age = Some(v.to_string());
                }
            }
            "AGNC" => {
                let v = l2_val.trim();
                if !v.is_empty() {
                    agency = Some(v.to_string());
                }
            }
            "RESN" => {
                restriction = normalize_resn(l2_val);
            }
            "NOTE" | "SNOTE" => {
                let resolved = if let Some(ptr) = is_pointer_ref(l2_val) {
                    shared_notes.get(&ptr).map(|(t, _, _)| t.clone())
                } else if !l2_val.trim().is_empty() {
                    Some(l2_val.clone())
                } else {
                    None
                };
                if let Some(nt) = resolved {
                    notes_list.push(nt);
                }
            }
            "ASSO" => {
                let target_xref = extract_xref(l2_val);
                let mut target_phrase: Option<String> = None;
                let mut role: Option<String> = None;
                let mut role_phrase: Option<String> = None;
                let mut asso_notes: Vec<String> = Vec::new();
                let mut last_l3_tag = String::new();

                for dl in deep_lines {
                    if dl.level == 3 {
                        last_l3_tag = dl.tag.clone();
                        match dl.tag.as_str() {
                            "PHRASE" => {
                                target_phrase = dl
                                    .value
                                    .as_deref()
                                    .map(|v| unescape_gedcom_text(v, version).trim().to_string())
                                    .filter(|s| !s.is_empty());
                            }
                            "ROLE" | "RELA" => {
                                role = dl
                                    .value
                                    .as_deref()
                                    .map(|v| unescape_gedcom_text(v, version).trim().to_ascii_uppercase())
                                    .filter(|s| !s.is_empty());
                            }
                            "NOTE" | "SNOTE" => {
                                if let Some(v) = dl.value.as_deref() {
                                    let resolved = if let Some(ptr) = is_pointer_ref(v) {
                                        shared_notes.get(&ptr).map(|(t, _, _)| t.clone())
                                    } else {
                                        Some(unescape_gedcom_text(v, version))
                                    };
                                    if let Some(nt) = resolved.filter(|s| !s.trim().is_empty()) {
                                        asso_notes.push(nt);
                                    }
                                }
                            }
                            _ => {}
                        }
                    } else if dl.level == 4 && dl.tag == "PHRASE" && (last_l3_tag == "ROLE" || last_l3_tag == "RELA") {
                        role_phrase = dl
                            .value
                            .as_deref()
                            .map(|v| unescape_gedcom_text(v, version).trim().to_string())
                            .filter(|s| !s.is_empty());
                    }
                }
                if target_xref.is_some() || target_phrase.is_some() {
                    associations.push(ParsedAssociation {
                        target_xref,
                        target_phrase,
                        role,
                        role_phrase,
                        notes: if asso_notes.is_empty() {
                            None
                        } else {
                            Some(asso_notes.join("\n"))
                        },
                    });
                }
            }
            _ => {}
        }
    }

    let raw_val = node.value.trim();
    let value_text = if event_kind == "non_event" {
        None
    } else if !raw_val.is_empty() && !(event_kind == "event" && raw_val.eq_ignore_ascii_case("Y")) {
        Some(raw_val.to_string())
    } else {
        None
    };

    ParsedEvent {
        tag: tag_override.unwrap_or_else(|| node.tag.clone()),
        event_kind: event_kind.to_string(),
        event_type,
        value_text,
        date_str,
        sort_date,
        date_time,
        place,
        place_lat,
        place_lng,
        cause,
        age,
        agency,
        restriction,
        notes: if notes_list.is_empty() {
            None
        } else {
            Some(notes_list.join("\n\n"))
        },
        associations,
    }
}

/// Parst eine beliebige GEDCOM-Datei (`.ged`, `.gedcom`, `.gdz`) aller unterstützten Versionen (5.5 – 7.0.x).
pub fn parse_gedcom_file(path: &Path) -> Result<ParsedGedcom, String> {
    let (raw_bytes, is_gedzip) = read_gedcom_raw_bytes(path)?;
    let (text, encoding_label, mut warnings) = decode_gedcom_bytes(&raw_bytes)?;

    let trimmed_doc = text.trim_start_matches('\u{FEFF}').trim_start();
    if trimmed_doc.starts_with("<?xml") || trimmed_doc.to_ascii_lowercase().starts_with("<gedcom") {
        return Err(
            "GEDCOM 6.0 (XML/GEDXML) wird nicht unterstützt. Bitte exportieren Sie als GEDCOM 5.5, 5.5.1, 5.5.5, 7.0 oder GEDZIP (.gdz)."
                .to_string(),
        );
    }

    let mut records: Vec<RawRecord> = Vec::new();
    let mut current_record: Option<RawRecord> = None;

    for raw_line in text.lines() {
        let Some((level, token, value)) = parse_gedcom_line(raw_line) else {
            continue;
        };

        if level == 0 {
            if let Some(rec) = current_record.take() {
                records.push(rec);
            }
            if token.starts_with('@') && token.ends_with('@') {
                let xref = token.replace('@', "").trim().to_string();
                if let Some(val_str) = value {
                    if let Some(sp) = val_str.find(' ') {
                        let tag = val_str[..sp].trim().to_string();
                        let rec_val = val_str[sp + 1..].to_string();
                        current_record = Some(RawRecord {
                            xref,
                            tag,
                            value: Some(rec_val),
                            lines: Vec::new(),
                        });
                    } else {
                        current_record = Some(RawRecord {
                            xref,
                            tag: val_str.trim().to_string(),
                            value: None,
                            lines: Vec::new(),
                        });
                    }
                }
            } else {
                current_record = Some(RawRecord {
                    xref: String::new(),
                    tag: token,
                    value,
                    lines: Vec::new(),
                });
            }
        } else if let Some(ref mut rec) = current_record {
            rec.lines.push(RawLine {
                level,
                tag: token,
                value,
            });
        }
    }
    if let Some(rec) = current_record {
        records.push(rec);
    }

    let (version, raw_vers) = detect_version_and_warnings(&records, &mut warnings);
    let version_label = version.display_label(raw_vers.as_deref());

    // 1. Lookup-Tabellen für geteilte Notizen (5.5.x NOTE & 7.0 SNOTE inkl. MIME/LANG) und 5.5EL _LOC aufbauen
    let mut shared_notes: HashMap<String, (String, Option<String>, Option<String>)> = HashMap::new();
    let mut locations: HashMap<String, String> = HashMap::new();

    for rec in &records {
        if (rec.tag == "NOTE" || rec.tag == "SNOTE") && !rec.xref.is_empty() {
            let mut note_text = rec
                .value
                .as_deref()
                .map(|v| unescape_gedcom_text(v, version))
                .unwrap_or_default();
            let mut note_mime: Option<String> = None;
            let mut note_lang: Option<String> = None;
            for line in &rec.lines {
                if line.level == 1 && (line.tag == "CONT" || line.tag == "CONC") {
                    let chunk = line
                        .value
                        .as_deref()
                        .map(|v| unescape_gedcom_text(v, version))
                        .unwrap_or_default();
                    if line.tag == "CONT" && (!note_text.is_empty() || !chunk.is_empty()) {
                        note_text.push('\n');
                    }
                    note_text.push_str(&chunk);
                } else if line.level == 1 && line.tag == "MIME" {
                    note_mime = line.value.as_ref().map(|v| v.trim().to_string()).filter(|s| !s.is_empty());
                } else if line.level == 1 && line.tag == "LANG" {
                    note_lang = line.value.as_ref().map(|v| v.trim().to_string()).filter(|s| !s.is_empty());
                }
            }
            if !note_text.trim().is_empty() {
                shared_notes.insert(rec.xref.clone(), (note_text, note_mime, note_lang));
            }
        } else if rec.tag == "_LOC" && !rec.xref.is_empty() {
            let nodes = collect_l1_nodes(&rec.lines, version);
            if let Some(name_node) = nodes.iter().find(|n| n.tag == "NAME") {
                let loc_name = name_node.value.trim();
                if !loc_name.is_empty() {
                    locations.insert(rec.xref.clone(), loc_name.to_string());
                }
            }
        }
    }

    // 2. Personen (INDI) und Familien (FAM) extrahieren
    let mut individuals: Vec<ParsedIndividual> = Vec::new();
    let mut families: Vec<ParsedFamily> = Vec::new();

    for rec in &records {
        if rec.tag == "INDI" && !rec.xref.is_empty() {
            let xref = rec.xref.clone();
            let nodes = collect_l1_nodes(&rec.lines, version);

            let mut given_name: Option<String> = None;
            let mut surname: Option<String> = None;
            let mut sex = "U".to_string();
            let mut birth_date: Option<String> = None;
            let mut birth_place: Option<String> = None;
            let mut death_date: Option<String> = None;
            let mut death_place: Option<String> = None;
            let mut restriction: Option<String> = None;
            let mut famc: Vec<String> = Vec::new();
            let mut famc_links: Vec<ParsedFamcLink> = Vec::new();
            let mut fams: Vec<String> = Vec::new();
            let mut names: Vec<ParsedName> = Vec::new();
            let mut events: Vec<ParsedEvent> = Vec::new();
            let mut associations: Vec<ParsedAssociation> = Vec::new();
            let mut external_ids: Vec<ParsedExternalId> = Vec::new();
            let mut collected_notes: Vec<String> = Vec::new();
            let mut note_mime: Option<String> = None;
            let mut note_lang: Option<String> = None;

            let mut root_obj = serde_json::Map::new();

            for node in &nodes {
                let l2_entries = collect_l2_entries(&node.sublines, version);
                let mut l1_map = serde_json::Map::new();

                if node.has_value {
                    l1_map.insert("_val".to_string(), serde_json::Value::String(node.value.clone()));
                }

                for (l2_tag, l2_val, deep_lines) in &l2_entries {
                    if !l2_val.is_empty() {
                        l1_map.insert(l2_tag.clone(), serde_json::Value::String(l2_val.clone()));
                    }
                    for dl in deep_lines {
                        if !matches!(dl.tag.as_str(), "CONT" | "CONC" | "PHRASE" | "_LOC") {
                            if let Some(ref dv) = dl.value {
                                l1_map.insert(
                                    dl.tag.clone(),
                                    serde_json::Value::String(unescape_gedcom_text(dv, version)),
                                );
                            }
                        }
                    }
                    if l2_tag == "DATE" {
                        if let Some(combined) = merge_date_and_phrase(l2_val, deep_lines, version) {
                            l1_map.insert("DATE".to_string(), serde_json::Value::String(combined.clone()));
                            if node.tag == "BIRT" && birth_date.is_none() {
                                birth_date = Some(combined);
                            } else if node.tag == "DEAT" && death_date.is_none() {
                                death_date = Some(combined);
                            }
                        }
                    } else if l2_tag == "PLAC" {
                        let mut resolved_place = l2_val.trim().to_string();
                        if resolved_place.is_empty() {
                            if let Some(loc_ref) = deep_lines
                                .iter()
                                .find(|l| l.level == 3 && l.tag == "_LOC")
                                .and_then(|l| l.value.as_deref())
                                .and_then(extract_xref)
                            {
                                if let Some(loc_name) = locations.get(&loc_ref) {
                                    resolved_place = loc_name.clone();
                                }
                            }
                        }
                        if !resolved_place.is_empty() {
                            l1_map.insert(
                                "PLAC".to_string(),
                                serde_json::Value::String(resolved_place.clone()),
                            );
                            if node.tag == "BIRT" && birth_place.is_none() {
                                birth_place = Some(resolved_place);
                            } else if node.tag == "DEAT" && death_place.is_none() {
                                death_place = Some(resolved_place);
                            }
                        }
                    } else if l2_tag == "_LOC" {
                        if let Some(loc_ref) = extract_xref(l2_val) {
                            if let Some(loc_name) = locations.get(&loc_ref) {
                                if node.tag == "BIRT" && birth_place.is_none() {
                                    birth_place = Some(loc_name.clone());
                                    l1_map.insert(
                                        "PLAC".to_string(),
                                        serde_json::Value::String(loc_name.clone()),
                                    );
                                } else if node.tag == "DEAT" && death_place.is_none() {
                                    death_place = Some(loc_name.clone());
                                    l1_map.insert(
                                        "PLAC".to_string(),
                                        serde_json::Value::String(loc_name.clone()),
                                    );
                                }
                            }
                        }
                    }
                }

                // Verlustfreie Extraktion wiederholbarer Ereignisse / Attribute / Negationen
                if INDI_EVENT_TAGS.contains(&node.tag.as_str()) {
                    events.push(parse_event_from_node(
                        node,
                        &l2_entries,
                        "event",
                        None,
                        &locations,
                        &shared_notes,
                        version,
                    ));
                } else if INDI_ATTR_TAGS.contains(&node.tag.as_str()) {
                    events.push(parse_event_from_node(
                        node,
                        &l2_entries,
                        "attribute",
                        None,
                        &locations,
                        &shared_notes,
                        version,
                    ));
                } else if node.tag == "NO" {
                    let negated_tag = node.value.trim().to_ascii_uppercase();
                    if !negated_tag.is_empty() {
                        events.push(parse_event_from_node(
                            node,
                            &l2_entries,
                            "non_event",
                            Some(negated_tag),
                            &locations,
                            &shared_notes,
                            version,
                        ));
                    }
                }

                match node.tag.as_str() {
                    "SEX" => {
                        let s = node.value.trim().to_ascii_uppercase();
                        if matches!(s.as_str(), "M" | "F" | "X" | "U") {
                            sex = s;
                        }
                    }
                    "RESN" => {
                        if let Some(r) = normalize_resn(&node.value) {
                            restriction = Some(r);
                        }
                    }
                    "FAMC" => {
                        if let Some(fid) = extract_xref(&node.value) {
                            if !famc.contains(&fid) {
                                famc.push(fid.clone());
                            }
                            let mut pedigree = "BIRTH".to_string();
                            let mut pedigree_phrase: Option<String> = None;
                            let mut status: Option<String> = None;
                            for (l2_tag, l2_val, deep_lines) in &l2_entries {
                                if l2_tag == "PEDI" && !l2_val.trim().is_empty() {
                                    pedigree = l2_val.trim().to_ascii_uppercase();
                                    pedigree_phrase = deep_lines
                                        .iter()
                                        .find(|l| l.level == 3 && l.tag == "PHRASE")
                                        .and_then(|l| l.value.as_deref())
                                        .map(|v| unescape_gedcom_text(v, version).trim().to_string())
                                        .filter(|s| !s.is_empty());
                                } else if l2_tag == "STAT" && !l2_val.trim().is_empty() {
                                    status = Some(l2_val.trim().to_ascii_uppercase());
                                }
                            }
                            famc_links.push(ParsedFamcLink {
                                family_xref: fid,
                                pedigree,
                                pedigree_phrase,
                                status,
                            });
                        }
                    }
                    "FAMS" => {
                        if let Some(fid) = extract_xref(&node.value) {
                            if !fams.contains(&fid) {
                                fams.push(fid);
                            }
                        }
                    }
                    "NAME" => {
                        let is_primary = names.is_empty();
                        let n_parts: Vec<&str> = node.value.split('/').collect();
                        let mut p_given = if !n_parts.is_empty() && !n_parts[0].trim().is_empty() {
                            Some(n_parts[0].trim().to_string())
                        } else {
                            None
                        };
                        let mut p_surname = if n_parts.len() > 1 && !n_parts[1].trim().is_empty() {
                            Some(n_parts[1].trim().to_string())
                        } else {
                            None
                        };
                        let mut name_type: Option<String> = None;
                        let mut type_phrase: Option<String> = None;
                        let mut prefix: Option<String> = None;
                        let mut nickname: Option<String> = None;
                        let mut surname_prefix: Option<String> = None;
                        let mut suffix: Option<String> = None;
                        let mut lang: Option<String> = None;
                        let mut extra_marnm: Vec<String> = Vec::new();
                        let mut extra_aka: Vec<String> = Vec::new();

                        for (l2_tag, l2_val, deep_lines) in &l2_entries {
                            let v = l2_val.trim();
                            if v.is_empty() {
                                continue;
                            }
                            match l2_tag.as_str() {
                                "GIVN" if p_given.is_none() => p_given = Some(v.to_string()),
                                "SURN" if p_surname.is_none() => p_surname = Some(v.to_string()),
                                "TYPE" => {
                                    name_type = Some(v.to_ascii_uppercase());
                                    type_phrase = deep_lines
                                        .iter()
                                        .find(|l| l.level == 3 && l.tag == "PHRASE")
                                        .and_then(|l| l.value.as_deref())
                                        .map(|s| unescape_gedcom_text(s, version).trim().to_string())
                                        .filter(|s| !s.is_empty());
                                }
                                "NPFX" => prefix = Some(v.to_string()),
                                "NICK" => nickname = Some(v.to_string()),
                                "SPFX" => surname_prefix = Some(v.to_string()),
                                "NSFX" => suffix = Some(v.to_string()),
                                "LANG" => lang = Some(v.to_string()),
                                "_MARNM" => extra_marnm.push(v.to_string()),
                                "_AKA" => extra_aka.push(v.to_string()),
                                _ => {}
                            }
                        }

                        if is_primary {
                            if given_name.is_none() {
                                given_name = p_given.clone();
                            }
                            if surname.is_none() {
                                surname = p_surname.clone();
                            }
                        }

                        names.push(ParsedName {
                            is_primary,
                            full_value: node.value.trim().to_string(),
                            name_type,
                            type_phrase,
                            given_name: p_given.clone(),
                            surname: p_surname,
                            prefix,
                            nickname,
                            surname_prefix,
                            suffix,
                            lang: lang.clone(),
                        });

                        for marnm in extra_marnm {
                            let (m_given, m_surn, m_full) = if marnm.contains('/') {
                                let parts: Vec<&str> = marnm.split('/').collect();
                                let g = parts
                                    .first()
                                    .map(|s| s.trim())
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_string)
                                    .or_else(|| p_given.clone());
                                let s = parts
                                    .get(1)
                                    .map(|s| s.trim())
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_string);
                                (g, s, marnm)
                            } else {
                                let full = match p_given.as_deref() {
                                    Some(g) if !g.is_empty() => format!("{} /{}/", g, marnm),
                                    _ => format!("/{}/", marnm),
                                };
                                (p_given.clone(), Some(marnm), full)
                            };
                            names.push(ParsedName {
                                is_primary: false,
                                full_value: m_full,
                                name_type: Some("MARRIED".to_string()),
                                type_phrase: None,
                                given_name: m_given,
                                surname: m_surn,
                                prefix: None,
                                nickname: None,
                                surname_prefix: None,
                                suffix: None,
                                lang: lang.clone(),
                            });
                        }

                        for aka in extra_aka {
                            let (a_given, a_surn, a_full) = if aka.contains('/') {
                                let parts: Vec<&str> = aka.split('/').collect();
                                let g = parts
                                    .first()
                                    .map(|s| s.trim())
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_string);
                                let s = parts
                                    .get(1)
                                    .map(|s| s.trim())
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_string);
                                (g, s, aka)
                            } else {
                                (None, Some(aka.clone()), aka)
                            };
                            names.push(ParsedName {
                                is_primary: false,
                                full_value: a_full,
                                name_type: Some("AKA".to_string()),
                                type_phrase: None,
                                given_name: a_given,
                                surname: a_surn,
                                prefix: None,
                                nickname: None,
                                surname_prefix: None,
                                suffix: None,
                                lang: lang.clone(),
                            });
                        }
                    }
                    "ASSO" => {
                        let target_xref = extract_xref(&node.value);
                        let mut target_phrase: Option<String> = None;
                        let mut role: Option<String> = None;
                        let mut role_phrase: Option<String> = None;
                        let mut asso_notes: Vec<String> = Vec::new();

                        for (l2_tag, l2_val, deep_lines) in &l2_entries {
                            match l2_tag.as_str() {
                                "PHRASE" if !l2_val.trim().is_empty() => {
                                    target_phrase = Some(l2_val.trim().to_string());
                                }
                                "ROLE" | "RELA" if !l2_val.trim().is_empty() => {
                                    role = Some(l2_val.trim().to_ascii_uppercase());
                                    role_phrase = deep_lines
                                        .iter()
                                        .find(|l| l.level == 3 && l.tag == "PHRASE")
                                        .and_then(|l| l.value.as_deref())
                                        .map(|s| unescape_gedcom_text(s, version).trim().to_string())
                                        .filter(|s| !s.is_empty());
                                }
                                "NOTE" | "SNOTE" => {
                                    let resolved = if let Some(ptr) = is_pointer_ref(l2_val) {
                                        shared_notes.get(&ptr).map(|(t, _, _)| t.clone())
                                    } else if !l2_val.trim().is_empty() {
                                        Some(l2_val.clone())
                                    } else {
                                        None
                                    };
                                    if let Some(nt) = resolved {
                                        asso_notes.push(nt);
                                    }
                                }
                                _ => {}
                            }
                        }
                        if target_xref.is_some() || target_phrase.is_some() {
                            associations.push(ParsedAssociation {
                                target_xref,
                                target_phrase,
                                role,
                                role_phrase,
                                notes: if asso_notes.is_empty() {
                                    None
                                } else {
                                    Some(asso_notes.join("\n"))
                                },
                            });
                        }
                    }
                    "EXID" | "REFN" | "UID" | "_UID" => {
                        let val = node.value.trim();
                        if !val.is_empty() {
                            let type_uri = l2_entries
                                .iter()
                                .find(|(t, _, _)| t == "TYPE")
                                .map(|(_, v, _)| v.trim().to_string())
                                .filter(|s| !s.is_empty());
                            let kind = if node.tag == "_UID" {
                                "UID".to_string()
                            } else {
                                node.tag.clone()
                            };
                            external_ids.push(ParsedExternalId {
                                kind,
                                value: val.to_string(),
                                type_uri,
                            });
                        }
                    }
                    "NOTE" | "SNOTE" => {
                        let resolved_note = if let Some(ptr) = is_pointer_ref(&node.value) {
                            shared_notes.get(&ptr).cloned()
                        } else if !node.value.trim().is_empty() {
                            let m = l2_entries
                                .iter()
                                .find(|(t, _, _)| t == "MIME")
                                .map(|(_, v, _)| v.trim().to_string())
                                .filter(|s| !s.is_empty());
                            let l = l2_entries
                                .iter()
                                .find(|(t, _, _)| t == "LANG")
                                .map(|(_, v, _)| v.trim().to_string())
                                .filter(|s| !s.is_empty());
                            Some((node.value.clone(), m, l))
                        } else {
                            None
                        };
                        if let Some((nt, m, l)) = resolved_note {
                            collected_notes.push(nt);
                            if note_mime.is_none() && m.is_some() {
                                note_mime = m;
                            }
                            if note_lang.is_none() && l.is_some() {
                                note_lang = l;
                            }
                        }
                        continue;
                    }
                    _ => {}
                }

                // Primäre json_data-Kompatibilität: bestehende erste Einträge nicht durch leere Zweiteinträge überschreiben
                if !root_obj.contains_key(&node.tag) || matches!(node.tag.as_str(), "CHAN" | "UID" | "_UID") {
                    root_obj.insert(node.tag.clone(), serde_json::Value::Object(l1_map));
                }
            }

            if !collected_notes.is_empty() {
                let mut note_obj = serde_json::Map::new();
                note_obj.insert(
                    "_val".to_string(),
                    serde_json::Value::String(collected_notes.join("\n\n")),
                );
                if let Some(ref m) = note_mime {
                    note_obj.insert("MIME".to_string(), serde_json::Value::String(m.clone()));
                }
                if let Some(ref l) = note_lang {
                    note_obj.insert("LANG".to_string(), serde_json::Value::String(l.clone()));
                }
                root_obj.insert("NOTE".to_string(), serde_json::Value::Object(note_obj));
            }

            let uid = external_ids
                .iter()
                .find(|e| e.kind == "UID")
                .map(|e| e.value.clone())
                .or_else(|| {
                    root_obj
                        .get("UID")
                        .or_else(|| root_obj.get("_UID"))
                        .and_then(|v| v.get("_val"))
                        .and_then(|s| s.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                });

            individuals.push(ParsedIndividual {
                xref,
                given_name,
                surname,
                sex,
                birth_date,
                birth_place,
                death_date,
                death_place,
                uid,
                restriction,
                json_data: serde_json::Value::Object(root_obj),
                famc,
                famc_links,
                fams,
                names,
                events,
                associations,
                external_ids,
            });
        } else if rec.tag == "FAM" && !rec.xref.is_empty() {
            let xref = rec.xref.clone();
            let nodes = collect_l1_nodes(&rec.lines, version);

            let mut husband_xref: Option<String> = None;
            let mut wife_xref: Option<String> = None;
            let mut marriage_date: Option<String> = None;
            let mut marriage_place: Option<String> = None;
            let mut marriage_type: Option<String> = None;
            let mut divorce_date: Option<String> = None;
            let mut is_divorced = false;
            let mut is_unmarried = false;
            let mut is_separated = false;
            let mut separation_date: Option<String> = None;
            let mut restriction: Option<String> = None;
            let mut children_xrefs: Vec<String> = Vec::new();
            let mut events: Vec<ParsedEvent> = Vec::new();
            let mut collected_notes: Vec<String> = Vec::new();
            let mut seen_children: HashSet<String> = HashSet::new();

            let mut root_obj = serde_json::Map::new();

            for node in &nodes {
                let l2_entries = collect_l2_entries(&node.sublines, version);
                let mut l1_map = serde_json::Map::new();

                if node.has_value {
                    l1_map.insert("_val".to_string(), serde_json::Value::String(node.value.clone()));
                }

                for (l2_tag, l2_val, deep_lines) in &l2_entries {
                    if !l2_val.is_empty() {
                        l1_map.insert(l2_tag.clone(), serde_json::Value::String(l2_val.clone()));
                    }
                    for dl in deep_lines {
                        if !matches!(dl.tag.as_str(), "CONT" | "CONC" | "PHRASE" | "_LOC") {
                            if let Some(ref dv) = dl.value {
                                l1_map.insert(
                                    dl.tag.clone(),
                                    serde_json::Value::String(unescape_gedcom_text(dv, version)),
                                );
                            }
                        }
                    }
                    if l2_tag == "DATE" {
                        if let Some(combined) = merge_date_and_phrase(l2_val, deep_lines, version) {
                            l1_map.insert("DATE".to_string(), serde_json::Value::String(combined.clone()));
                            if node.tag == "MARR" && marriage_date.is_none() {
                                marriage_date = Some(combined);
                            } else if (node.tag == "DIV" || node.tag == "ANUL") && divorce_date.is_none() {
                                divorce_date = Some(combined);
                                is_divorced = true;
                            }
                        }
                    } else if l2_tag == "PLAC" && node.tag == "MARR" && marriage_place.is_none() {
                        let p = l2_val.trim();
                        if !p.is_empty() {
                            marriage_place = Some(p.to_string());
                        }
                    } else if l2_tag == "TYPE" && node.tag == "MARR" && marriage_type.is_none() {
                        let t = l2_val.trim();
                        if !t.is_empty() {
                            let lower = t.to_ascii_lowercase();
                            if matches!(
                                lower.as_str(),
                                "unmarried" | "nichtehelich" | "nicht-ehelich" | "not married"
                            ) {
                                is_unmarried = true;
                            } else {
                                marriage_type = Some(t.to_string());
                            }
                        }
                    }
                }

                // 1 EVEN mit 2 TYPE Separation / Trennung -> Trennung einer Partnerschaft
                if node.tag == "EVEN" {
                    let is_sep_type = l2_entries.iter().any(|(t, v, _)| {
                        t == "TYPE"
                            && matches!(
                                v.trim().to_ascii_lowercase().as_str(),
                                "separation" | "trennung"
                            )
                    });
                    if is_sep_type {
                        is_separated = true;
                        if separation_date.is_none() {
                            for (l2_tag, l2_val, deep_lines) in &l2_entries {
                                if l2_tag == "DATE" {
                                    if let Some(combined) =
                                        merge_date_and_phrase(l2_val, deep_lines, version)
                                    {
                                        separation_date = Some(combined);
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }

                if FAM_EVENT_TAGS.contains(&node.tag.as_str()) {
                    events.push(parse_event_from_node(
                        node,
                        &l2_entries,
                        "event",
                        None,
                        &locations,
                        &shared_notes,
                        version,
                    ));
                } else if FAM_ATTR_TAGS.contains(&node.tag.as_str()) {
                    events.push(parse_event_from_node(
                        node,
                        &l2_entries,
                        "attribute",
                        None,
                        &locations,
                        &shared_notes,
                        version,
                    ));
                } else if node.tag == "NO" {
                    let negated_tag = node.value.trim().to_ascii_uppercase();
                    if negated_tag == "MARR" {
                        is_unmarried = true;
                    }
                    if !negated_tag.is_empty() {
                        events.push(parse_event_from_node(
                            node,
                            &l2_entries,
                            "non_event",
                            Some(negated_tag),
                            &locations,
                            &shared_notes,
                            version,
                        ));
                    }
                }

                match node.tag.as_str() {
                    "_STAT" => {
                        let st = node.value.trim().to_ascii_uppercase();
                        if st == "NOT MARRIED" || st == "UNMARRIED" {
                            is_unmarried = true;
                        }
                    }
                    "HUSB" => {
                        husband_xref = extract_xref(&node.value);
                    }
                    "WIFE" => {
                        wife_xref = extract_xref(&node.value);
                    }
                    "CHIL" => {
                        if let Some(cid) = extract_xref(&node.value) {
                            if seen_children.insert(cid.clone()) {
                                children_xrefs.push(cid);
                            }
                        }
                    }
                    "DIV" | "ANUL" => {
                        is_divorced = true;
                    }
                    "RESN" => {
                        if let Some(r) = normalize_resn(&node.value) {
                            restriction = Some(r);
                        }
                    }
                    "NOTE" | "SNOTE" => {
                        let resolved_note = if let Some(ptr) = is_pointer_ref(&node.value) {
                            shared_notes.get(&ptr).map(|(t, _, _)| t.clone())
                        } else if !node.value.trim().is_empty() {
                            Some(node.value.clone())
                        } else {
                            None
                        };
                        if let Some(nt) = resolved_note {
                            collected_notes.push(nt);
                        }
                        continue;
                    }
                    _ => {}
                }

                if !root_obj.contains_key(&node.tag) {
                    root_obj.insert(node.tag.clone(), serde_json::Value::Object(l1_map));
                }
            }

            if !collected_notes.is_empty() {
                root_obj.insert(
                    "NOTE".to_string(),
                    serde_json::json!({ "_val": collected_notes.join("\n\n") }),
                );
            }

            families.push(ParsedFamily {
                xref,
                husband_xref,
                wife_xref,
                marriage_date,
                marriage_place,
                marriage_type,
                divorce_date,
                is_divorced,
                is_unmarried,
                is_separated,
                separation_date,
                restriction,
                json_data: serde_json::Value::Object(root_obj),
                children_xrefs,
                events,
            });
        }
    }

    Ok(ParsedGedcom {
        version,
        version_label,
        encoding_label,
        is_gedzip,
        warnings,
        individuals,
        families,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_parse_gedcom_551_conc_cont_and_shared_note() {
        let content = "\u{FEFF}0 HEAD\n\
1 GEDC\n\
2 VERS 5.5.1\n\
2 FORM LINEAGE-LINKED\n\
1 CHAR UTF-8\n\
0 @N1@ NOTE Erste Zeile\n\
1 CONT Zweite Zeile\n\
1 CONC  fortgesetzt\n\
0 @I1@ INDI\n\
1 NAME Max /Mustermann/\n\
1 SEX M\n\
1 NOTE @N1@\n\
1 EMAIL info@@example.com\n\
0 TRLR\n";

        let path = std::env::temp_dir().join("test_core_551.ged");
        std::fs::write(&path, content).unwrap();
        let parsed = parse_gedcom_file(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        assert_eq!(parsed.version, GedcomVersion::V5_5_1);
        assert_eq!(parsed.encoding_label, "UTF-8 (BOM)");
        assert_eq!(parsed.individuals.len(), 1);
        let p = &parsed.individuals[0];
        assert_eq!(
            p.json_data["NOTE"]["_val"],
            "Erste Zeile\nZweite Zeile fortgesetzt"
        );
        assert_eq!(p.json_data["EMAIL"]["_val"], "info@example.com");
    }

    #[test]
    fn test_parse_gedcom_70_snote_phrase_void_uid_and_sex_x() {
        let content = "0 HEAD\n\
1 GEDC\n\
2 VERS 7.0.18\n\
0 @N10@ SNOTE Geteilte 7.0 Notiz\n\
1 CONT Absatz 2\n\
0 @I1@ INDI\n\
1 NAME Alex /Weber/\n\
1 SEX X\n\
1 UID 550e8400-e29b-41d4-a716-446655440000\n\
1 BIRT\n\
2 DATE\n\
3 PHRASE Frühjahr 1920\n\
1 DEAT\n\
2 DATE 1995\n\
3 PHRASE etwa 1995\n\
1 EMAIL @@leading\n\
1 NOTE Lokale Notiz\n\
1 SNOTE @N10@\n\
0 @F1@ FAM\n\
1 HUSB @I1@\n\
1 WIFE @VOID@\n\
1 CHIL @VOID@\n\
0 TRLR\n";

        let path = std::env::temp_dir().join("test_core_70.ged");
        std::fs::write(&path, content).unwrap();
        let parsed = parse_gedcom_file(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        assert_eq!(parsed.version, GedcomVersion::V7_0);
        assert_eq!(parsed.version_label, "GEDCOM 7.0.18");
        let p = &parsed.individuals[0];
        assert_eq!(p.sex, "X");
        assert_eq!(
            p.uid.as_deref(),
            Some("550e8400-e29b-41d4-a716-446655440000")
        );
        assert_eq!(p.birth_date.as_deref(), Some("(Frühjahr 1920)"));
        assert_eq!(p.death_date.as_deref(), Some("INT 1995 (etwa 1995)"));
        assert_eq!(p.json_data["EMAIL"]["_val"], "@leading");
        assert_eq!(
            p.json_data["NOTE"]["_val"],
            "Lokale Notiz\n\nGeteilte 7.0 Notiz\nAbsatz 2"
        );
        let fam = &parsed.families[0];
        assert_eq!(fam.husband_xref.as_deref(), Some("I1"));
        assert_eq!(fam.wife_xref, None);
        assert!(fam.children_xrefs.is_empty());
    }

    #[test]
    fn test_parse_gedcom_55el_locations() {
        let content = "0 HEAD\n\
1 GEDC\n\
2 VERS 5.5.1\n\
0 @L1@ _LOC\n\
1 NAME Münster, Westfalen\n\
0 @I1@ INDI\n\
1 NAME Anna /Froning/\n\
1 BIRT\n\
2 DATE 1900\n\
2 PLAC\n\
3 _LOC @L1@\n\
0 TRLR\n";

        let path = std::env::temp_dir().join("test_core_55el.ged");
        std::fs::write(&path, content).unwrap();
        let parsed = parse_gedcom_file(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        assert_eq!(parsed.version, GedcomVersion::V5_5El);
        assert_eq!(
            parsed.individuals[0].birth_place.as_deref(),
            Some("Münster, Westfalen")
        );
    }

    #[test]
    fn test_parse_gedcom_windows1252_and_utf16_fallback_and_xml_rejection() {
        // 1. Windows-1252 (ä = 0xE4, ü = 0xFC, ß = 0xDF)
        let mut win1252 = b"0 HEAD\n1 CHAR ANSI\n0 @I1@ INDI\n1 NAME J\xFCrgen /M\xFCller-Wei\xDF/\n0 TRLR\n".to_vec();
        let p_win = std::env::temp_dir().join("test_core_cp1252.ged");
        std::fs::write(&p_win, &win1252).unwrap();
        let parsed_win = parse_gedcom_file(&p_win).unwrap();
        let _ = std::fs::remove_file(&p_win);
        assert_eq!(parsed_win.individuals[0].given_name.as_deref(), Some("Jürgen"));
        assert_eq!(parsed_win.individuals[0].surname.as_deref(), Some("Müller-Weiß"));
        assert!(!parsed_win.warnings.is_empty());

        // 2. UTF-16 LE mit BOM (GEDCOM 5.5.5)
        let text_555 = "0 HEAD\n1 GEDC\n2 VERS 5.5.5\n1 CHAR UTF-16\n0 @I1@ INDI\n1 NAME Clara /Bäcker/\n0 TRLR\n";
        let mut utf16_bytes = vec![0xFFu8, 0xFEu8];
        for unit in text_555.encode_utf16() {
            utf16_bytes.extend_from_slice(&unit.to_le_bytes());
        }
        let p_u16 = std::env::temp_dir().join("test_core_555_utf16.ged");
        std::fs::write(&p_u16, &utf16_bytes).unwrap();
        let parsed_u16 = parse_gedcom_file(&p_u16).unwrap();
        let _ = std::fs::remove_file(&p_u16);
        assert_eq!(parsed_u16.version, GedcomVersion::V5_5_5);
        assert_eq!(parsed_u16.encoding_label, "UTF-16 LE");
        assert_eq!(parsed_u16.individuals[0].surname.as_deref(), Some("Bäcker"));

        // 3. GEDCOM 6.0 XML Ablehnung
        win1252.clear();
        let p_xml = std::env::temp_dir().join("test_core_60.ged");
        std::fs::write(&p_xml, "<?xml version=\"1.0\"?><GEDCOM></GEDCOM>").unwrap();
        let err = parse_gedcom_file(&p_xml).unwrap_err();
        let _ = std::fs::remove_file(&p_xml);
        assert!(err.contains("GEDCOM 6.0"));
    }

    #[test]
    fn test_parse_gedzip_archive() {
        let ged = "0 HEAD\n1 GEDC\n2 VERS 7.0\n0 @I1@ INDI\n1 NAME Marie /Curie/\n0 TRLR\n";
        let p_gdz = std::env::temp_dir().join("test_core_archive.gdz");
        {
            let f = File::create(&p_gdz).unwrap();
            let mut zip = zip::ZipWriter::new(f);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            zip.start_file("gedcom.ged", options).unwrap();
            zip.write_all(ged.as_bytes()).unwrap();
            zip.finish().unwrap();
        }
        let parsed = parse_gedcom_file(&p_gdz).unwrap();
        let _ = std::fs::remove_file(&p_gdz);
        assert!(parsed.is_gedzip);
        assert_eq!(parsed.version, GedcomVersion::V7_0);
        assert_eq!(parsed.individuals[0].given_name.as_deref(), Some("Marie"));
    }

    #[test]
    fn test_parse_gedcom_551_marnm_aka_anul_and_div_y() {
        let ged = "\
0 HEAD
1 GEDC
2 VERS 5.5.1
0 @I1@ INDI
1 NAME Anna Maria /Meyer/
2 _MARNM Froning
2 _AKA Hofname Schulte
0 @I2@ INDI
1 NAME Johann /Froning/
0 @F1@ FAM
1 HUSB @I2@
1 WIFE @I1@
1 MARR
2 DATE 18 MAY 1845
1 DIV Y
0 @F2@ FAM
1 HUSB @I2@
1 WIFE @I1@
1 ANUL
2 DATE 1852
0 TRLR
";
        let path = std::env::temp_dir().join("test_core_marnm_aka_anul.ged");
        std::fs::write(&path, ged).unwrap();
        let parsed = parse_gedcom_file(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        let anna = parsed.individuals.iter().find(|i| i.xref == "I1").unwrap();
        assert_eq!(anna.names.len(), 3);
        assert!(anna.names[0].is_primary);
        assert_eq!(anna.names[1].name_type.as_deref(), Some("MARRIED"));
        assert_eq!(anna.names[1].surname.as_deref(), Some("Froning"));
        assert_eq!(anna.names[1].given_name.as_deref(), Some("Anna Maria"));
        assert_eq!(anna.names[2].name_type.as_deref(), Some("AKA"));
        assert_eq!(anna.names[2].surname.as_deref(), Some("Hofname Schulte"));

        let f1 = parsed.families.iter().find(|f| f.xref == "F1").unwrap();
        assert!(f1.is_divorced);
        assert_eq!(f1.divorce_date, None);

        let f2 = parsed.families.iter().find(|f| f.xref == "F2").unwrap();
        assert!(f2.is_divorced);
        assert_eq!(f2.divorce_date.as_deref(), Some("1852"));
    }
}
