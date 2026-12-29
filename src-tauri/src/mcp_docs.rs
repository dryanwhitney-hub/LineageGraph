//! Eingebettete Zero-PII-Dokumentations- & Kontext-Engine für den lokalen MCP-Server (`Tier 0`).
//!
//! Alle Quellen werden zur Compile-Zeit per `include_str!` eingebettet und
//! einmalig per `OnceLock` indiziert:
//! - `docs/user-guide/USER_GUIDE.de.md` & `USER_GUIDE.en.md`
//! - `docs/ai-context/use_cases.json`
//! - `docs/ai-context/app_troubleshooting.json`
//! - `docs/ai-context/ui_glossary.json`
//!
//! Keine personenbezogenen Daten, keine Laufzeit-Dateisystempfade, keine neuen Dependencies.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::OnceLock;

pub const USER_GUIDE_DE: &str = include_str!("../../docs/user-guide/USER_GUIDE.de.md");
pub const USER_GUIDE_EN: &str = include_str!("../../docs/user-guide/USER_GUIDE.en.md");
pub const USE_CASES_JSON: &str = include_str!("../../docs/ai-context/use_cases.json");
pub const APP_TROUBLESHOOTING_JSON: &str =
    include_str!("../../docs/ai-context/app_troubleshooting.json");
pub const UI_GLOSSARY_JSON: &str = include_str!("../../docs/ai-context/ui_glossary.json");

pub const MAX_SECTION_BYTES: usize = 24 * 1024;
const MAX_SNIPPET_CHARS: usize = 400;

pub const RESOURCE_URI_GUIDE_DE: &str = "lineagegraph://docs/user-guide/de";
pub const RESOURCE_URI_GUIDE_EN: &str = "lineagegraph://docs/user-guide/en";
pub const RESOURCE_URI_USE_CASES: &str = "lineagegraph://docs/use-cases";
pub const RESOURCE_URI_TROUBLESHOOTING: &str = "lineagegraph://docs/troubleshooting";
pub const RESOURCE_URI_UI_GLOSSARY: &str = "lineagegraph://docs/ui-glossary";

#[derive(Debug, Clone)]
pub struct GuideSection {
    pub id: String,
    pub title: String,
    pub level: u8,
    pub parent_id: Option<String>,
    pub chapter: Option<String>,
    pub breadcrumb: Vec<String>,
    pub content_markdown: String,
    pub char_count: usize,
    pub glossary_anchors: Vec<String>,
}

#[derive(Debug)]
struct GuideIndex {
    lang: &'static str,
    sections: Vec<GuideSection>,
    by_id: HashMap<String, usize>,
    by_anchor: HashMap<String, usize>,
}

static GUIDE_DE: OnceLock<GuideIndex> = OnceLock::new();
static GUIDE_EN: OnceLock<GuideIndex> = OnceLock::new();
static USE_CASES_VAL: OnceLock<Value> = OnceLock::new();
static TROUBLESHOOTING_VAL: OnceLock<Value> = OnceLock::new();
static UI_GLOSSARY_VAL: OnceLock<Value> = OnceLock::new();

pub fn normalize_lang(raw: Option<&str>) -> &'static str {
    match raw.unwrap_or("de").trim().to_ascii_lowercase().as_str() {
        "en" | "en-us" | "en-gb" => "en",
        _ => "de",
    }
}

pub fn available_languages() -> &'static [&'static str] {
    &["de", "en"]
}

fn guide_index(lang: &str) -> &'static GuideIndex {
    match normalize_lang(Some(lang)) {
        "en" => GUIDE_EN.get_or_init(|| parse_guide("en", USER_GUIDE_EN)),
        _ => GUIDE_DE.get_or_init(|| parse_guide("de", USER_GUIDE_DE)),
    }
}

fn use_cases_value() -> &'static Value {
    USE_CASES_VAL.get_or_init(|| {
        serde_json::from_str(USE_CASES_JSON).unwrap_or_else(|_| json!({ "use_cases": [] }))
    })
}

fn troubleshooting_value() -> &'static Value {
    TROUBLESHOOTING_VAL.get_or_init(|| {
        serde_json::from_str(APP_TROUBLESHOOTING_JSON).unwrap_or_else(|_| json!({ "clusters": [] }))
    })
}

fn ui_glossary_value() -> &'static Value {
    UI_GLOSSARY_VAL.get_or_init(|| {
        serde_json::from_str(UI_GLOSSARY_JSON).unwrap_or_else(|_| json!({}))
    })
}

pub fn external_knowledge_policy(lang: &str) -> Value {
    let l = normalize_lang(Some(lang));
    troubleshooting_value()
        .get("external_knowledge_policy")
        .and_then(|v| v.get(l).or_else(|| v.get("de")))
        .cloned()
        .unwrap_or(Value::Null)
}

pub fn ui_vs_mcp_matrix() -> Value {
    ui_glossary_value()
        .get("ui_vs_mcp_matrix")
        .cloned()
        .unwrap_or_else(|| json!([]))
}

fn strip_html_tags(input: &str) -> String {
    let mut current = input.to_string();
    loop {
        let mut out = String::with_capacity(current.len());
        let mut in_tag = false;
        let mut removed = false;
        for ch in current.chars() {
            match ch {
                '<' => {
                    in_tag = true;
                    removed = true;
                }
                '>' if in_tag => {
                    in_tag = false;
                }
                _ if !in_tag => out.push(ch),
                _ => {}
            }
        }
        if !removed || out == current {
            return out;
        }
        current = out;
    }
}

fn unescape_html_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

/// GitHub-kompatible Slug-Erzeugung passend zu `scripts/vite-plugin-user-guide.ts`
/// und `scripts/check-user-guide.mjs` (inkl. Unicode-Buchstaben, Bindestrichen
/// und Duplikatsuffixen `-1`, `-2`, ...).
pub fn github_slug(raw_text: &str, seen: &mut HashMap<String, usize>) -> String {
    let plain = unescape_html_entities(&strip_html_tags(raw_text))
        .trim()
        .to_lowercase();

    let mut slug = String::with_capacity(plain.len());
    for ch in plain.chars() {
        if ch.is_alphanumeric() || ch == ' ' || ch == '-' {
            slug.push(if ch == ' ' { '-' } else { ch });
        }
    }
    if slug.is_empty() {
        slug.push_str("section");
    }

    let count = seen.entry(slug.clone()).or_insert(0);
    let result = if *count == 0 {
        slug
    } else {
        format!("{}-{}", slug, *count)
    };
    *count += 1;
    result
}

/// Entfernt den statischen Inhaltsverzeichnis-Block (analog `vite-plugin-user-guide.ts`).
fn strip_static_toc_section(markdown: &str) -> String {
    if let (Some(start), Some(end)) = (markdown.find("<!-- TOC:START -->"), markdown.find("<!-- TOC:END -->")) {
        if end > start {
            let after_end = end + "<!-- TOC:END -->".len();
            let rest = markdown[after_end..].strip_prefix("\r\n").or_else(|| markdown[after_end..].strip_prefix('\n')).unwrap_or(&markdown[after_end..]);
            return format!("{}{}", &markdown[..start], rest);
        }
    }
    // Fallback: "## Inhaltsverzeichnis" / "## Table of Contents" bis zur nächsten "---"-Linie
    let toc_markers = [
        "## Inhaltsverzeichnis",
        "## Table of Contents",
        "## Sommaire",
        "## Índice",
    ];
    for marker in toc_markers {
        if let Some(pos) = markdown.find(marker) {
            let line_start = markdown[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0);
            if line_start == pos {
                let search_from = pos + marker.len();
                let mut offset = search_from;
                for line in markdown[search_from..].split_inclusive('\n') {
                    let trimmed = line.trim();
                    offset += line.len();
                    if trimmed == "---" {
                        return format!("{}{}", &markdown[..pos], &markdown[offset..]);
                    }
                }
            }
        }
    }
    markdown.to_string()
}

fn extract_anchors(line: &str) -> Vec<String> {
    let mut anchors = Vec::new();
    let mut rest = line;
    while let Some(idx) = rest.find("id=\"") {
        let after = &rest[idx + 4..];
        if let Some(end) = after.find('"') {
            let val = after[..end].trim();
            if !val.is_empty() {
                anchors.push(val.to_string());
            }
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    anchors
}

fn parse_heading(line: &str) -> Option<(u8, &str)> {
    let bytes = line.as_bytes();
    let mut hashes = 0usize;
    while hashes < bytes.len() && bytes[hashes] == b'#' {
        hashes += 1;
    }
    if hashes == 0 || hashes > 3 || hashes >= bytes.len() || bytes[hashes] != b' ' {
        return None;
    }
    let text = line[hashes + 1..].trim();
    if text.is_empty() {
        return None;
    }
    Some((hashes as u8, text))
}

fn parse_guide(lang: &'static str, raw_markdown: &str) -> GuideIndex {
    let cleaned = strip_static_toc_section(raw_markdown);
    let mut sections: Vec<GuideSection> = Vec::new();
    let mut seen_slugs: HashMap<String, usize> = HashMap::new();
    let mut skipped_doc_title = false;
    let mut stack: Vec<(u8, String, String)> = Vec::new(); // (level, id, title)
    let mut in_code_fence = false;

    let mut current_idx: Option<usize> = None;
    let mut current_body = String::new();
    let mut current_anchors: Vec<String> = Vec::new();

    let flush = |sections: &mut Vec<GuideSection>,
                 current_idx: &mut Option<usize>,
                 current_body: &mut String,
                 current_anchors: &mut Vec<String>| {
        if let Some(idx) = current_idx.take() {
            let body = current_body.trim().to_string();
            let char_count = body.chars().count();
            sections[idx].content_markdown = body;
            sections[idx].char_count = char_count;
            sections[idx].glossary_anchors = std::mem::take(current_anchors);
            current_body.clear();
        }
    };

    for raw_line in cleaned.lines() {
        let trimmed = raw_line.trim_start();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            if current_idx.is_some() {
                current_body.push_str(raw_line);
                current_body.push('\n');
            }
            continue;
        }

        if !in_code_fence {
            if let Some((depth, heading_raw)) = parse_heading(raw_line) {
                let id = github_slug(heading_raw, &mut seen_slugs);
                let title = unescape_html_entities(&strip_html_tags(heading_raw))
                    .trim()
                    .to_string();

                if depth == 1 && !skipped_doc_title {
                    skipped_doc_title = true;
                    continue;
                }

                flush(
                    &mut sections,
                    &mut current_idx,
                    &mut current_body,
                    &mut current_anchors,
                );

                while stack.last().map(|(lvl, _, _)| *lvl >= depth).unwrap_or(false) {
                    stack.pop();
                }
                let parent_id = stack.last().map(|(_, pid, _)| pid.clone());
                let chapter = stack
                    .iter()
                    .find(|(lvl, _, _)| *lvl == 1)
                    .map(|(_, _, t)| t.clone())
                    .or_else(|| if depth == 1 { Some(title.clone()) } else { None });
                let mut breadcrumb: Vec<String> =
                    stack.iter().map(|(_, _, t)| t.clone()).collect();
                breadcrumb.push(title.clone());

                let mut anchors = extract_anchors(heading_raw);
                anchors.retain(|a| a.starts_with("glossar-") || a.starts_with("glossary-"));

                let idx = sections.len();
                sections.push(GuideSection {
                    id: id.clone(),
                    title: title.clone(),
                    level: depth,
                    parent_id,
                    chapter,
                    breadcrumb,
                    content_markdown: String::new(),
                    char_count: 0,
                    glossary_anchors: Vec::new(),
                });
                current_idx = Some(idx);
                current_anchors.extend(anchors);
                stack.push((depth, id, title));
                continue;
            }
        }

        if current_idx.is_some() {
            for a in extract_anchors(raw_line) {
                if a.starts_with("glossar-") || a.starts_with("glossary-") {
                    current_anchors.push(a);
                }
            }
            current_body.push_str(raw_line);
            current_body.push('\n');
        }
    }

    flush(
        &mut sections,
        &mut current_idx,
        &mut current_body,
        &mut current_anchors,
    );

    let mut by_id = HashMap::with_capacity(sections.len());
    let mut by_anchor = HashMap::new();
    for (idx, sec) in sections.iter().enumerate() {
        by_id.insert(sec.id.clone(), idx);
        for a in &sec.glossary_anchors {
            by_anchor.entry(a.clone()).or_insert(idx);
        }
    }

    GuideIndex {
        lang,
        sections,
        by_id,
        by_anchor,
    }
}

fn tokenize_query(query: &str) -> Vec<String> {
    query
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
        .map(str::trim)
        .filter(|t| t.chars().count() >= 2)
        .map(|s| s.to_string())
        .collect()
}

fn make_snippet(content: &str, needle: &str) -> String {
    let flat = content.replace('\n', " ").replace('\r', " ");
    let lower = flat.to_lowercase();
    let needle_lower = needle.to_lowercase();
    let match_char_idx = lower
        .find(&needle_lower)
        .map(|byte_idx| lower[..byte_idx].chars().count())
        .unwrap_or(0);

    let chars: Vec<char> = flat.chars().collect();
    if chars.len() <= MAX_SNIPPET_CHARS {
        return flat.trim().to_string();
    }

    let start = match_char_idx.saturating_sub(MAX_SNIPPET_CHARS / 3);
    let end = (start + MAX_SNIPPET_CHARS).min(chars.len());
    let mut snippet: String = chars[start..end].iter().collect();
    snippet = snippet.trim().to_string();
    if start > 0 {
        snippet.insert(0, '…');
    }
    if end < chars.len() {
        snippet.push('…');
    }
    snippet
}

pub fn get_toc(lang: Option<&str>, max_depth: u8, chapter_filter: Option<&str>) -> Value {
    let idx = guide_index(lang.unwrap_or("de"));
    let depth_cap = max_depth.clamp(1, 3);
    let filter_lower = chapter_filter
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty());

    let mut items = Vec::new();
    for sec in &idx.sections {
        if sec.level > depth_cap {
            continue;
        }
        if let Some(ref f) = filter_lower {
            let in_chapter = sec
                .chapter
                .as_deref()
                .map(|c| c.to_lowercase().contains(f))
                .unwrap_or(false);
            let in_title = sec.title.to_lowercase().contains(f);
            let in_id = sec.id.to_lowercase().contains(f);
            if !in_chapter && !in_title && !in_id {
                continue;
            }
        }
        items.push(json!({
            "section_id": sec.id,
            "title": sec.title,
            "level": sec.level,
            "parent_id": sec.parent_id,
            "chapter": sec.chapter,
            "char_count": sec.char_count
        }));
    }

    json!({
        "lang": idx.lang,
        "max_depth": depth_cap,
        "count": items.len(),
        "items": items
    })
}

fn score_text(haystack_lower: &str, tokens: &[String], phrase_lower: &str, weight: usize, cap: usize) -> usize {
    let mut score = 0usize;
    if !phrase_lower.is_empty() && phrase_lower.chars().count() >= 3 && haystack_lower.contains(phrase_lower) {
        score += weight * 2;
    }
    for tok in tokens {
        let hits = haystack_lower.matches(tok.as_str()).count().min(cap);
        score += hits * weight;
    }
    score
}

pub fn search_guide(
    query: &str,
    lang: Option<&str>,
    limit: usize,
    include_playbooks: bool,
) -> Result<Value, String> {
    let q = query.trim();
    if q.is_empty() {
        return Err("Suchbegriff (query) darf nicht leer sein.".to_string());
    }
    let idx = guide_index(lang.unwrap_or("de"));
    let lim = limit.clamp(1, 15);
    let phrase_lower = q.to_lowercase();
    let tokens = tokenize_query(q);
    let eff_tokens = if tokens.is_empty() {
        vec![phrase_lower.clone()]
    } else {
        tokens
    };

    let mut ranked: Vec<(usize, &GuideSection, String)> = Vec::new();
    for sec in &idx.sections {
        let title_l = sec.title.to_lowercase();
        let id_l = sec.id.to_lowercase();
        let body_l = sec.content_markdown.to_lowercase();
        let anchors_l = sec.glossary_anchors.join(" ").to_lowercase();

        let s = score_text(&title_l, &eff_tokens, &phrase_lower, 5, 2)
            + score_text(&id_l, &eff_tokens, &phrase_lower, 3, 2)
            + score_text(&anchors_l, &eff_tokens, &phrase_lower, 3, 2)
            + score_text(&body_l, &eff_tokens, &phrase_lower, 1, 5);

        if s > 0 {
            let needle = eff_tokens
                .iter()
                .find(|t| body_l.contains(t.as_str()))
                .map(|s| s.as_str())
                .unwrap_or(q);
            let snippet = make_snippet(&sec.content_markdown, needle);
            ranked.push((s, sec, snippet));
        }
    }

    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.level.cmp(&b.1.level)));
    ranked.truncate(lim);

    let hits: Vec<Value> = ranked
        .into_iter()
        .map(|(score, sec, snippet)| {
            json!({
                "section_id": sec.id,
                "title": sec.title,
                "chapter": sec.chapter,
                "level": sec.level,
                "score": score,
                "snippet": snippet
            })
        })
        .collect();

    let mut playbooks = Vec::new();
    if include_playbooks {
        if let Some(arr) = use_cases_value().get("use_cases").and_then(|v| v.as_array()) {
            let mut pb_ranked: Vec<(usize, Value)> = Vec::new();
            for uc in arr {
                let raw_l = uc.to_string().to_lowercase();
                let s = score_text(&raw_l, &eff_tokens, &phrase_lower, 2, 3);
                if s > 0 {
                    let title = uc
                        .get("title")
                        .and_then(|t| t.get(idx.lang).or_else(|| t.get("de")))
                        .cloned()
                        .unwrap_or(Value::Null);
                    let summary = uc
                        .get("summary")
                        .and_then(|t| t.get(idx.lang).or_else(|| t.get("de")))
                        .cloned()
                        .unwrap_or(Value::Null);
                    pb_ranked.push((
                        s,
                        json!({
                            "id": uc.get("id").cloned().unwrap_or(Value::Null),
                            "category": uc.get("category").cloned().unwrap_or(Value::Null),
                            "execution_mode": uc.get("execution_mode").cloned().unwrap_or(Value::Null),
                            "title": title,
                            "summary": summary,
                            "score": s
                        }),
                    ));
                }
            }
            pb_ranked.sort_by(|a, b| b.0.cmp(&a.0));
            pb_ranked.truncate(5);
            playbooks = pb_ranked.into_iter().map(|(_, v)| v).collect();
        }
    }

    Ok(json!({
        "lang": idx.lang,
        "query": q,
        "count": hits.len(),
        "results": hits,
        "matching_playbooks": playbooks,
        "external_knowledge_note": external_knowledge_policy(idx.lang)
    }))
}

pub fn get_section(
    section_id: &str,
    lang: Option<&str>,
    include_children: bool,
) -> Result<Value, String> {
    let key = section_id.trim();
    if key.is_empty() {
        return Err("section_id darf nicht leer sein.".to_string());
    }
    let idx = guide_index(lang.unwrap_or("de"));
    let target_pos = idx
        .by_id
        .get(key)
        .or_else(|| idx.by_anchor.get(key))
        .copied()
        .ok_or_else(|| {
            format!(
                "Abschnitt oder Glossar-Anker '{}' im User Guide ({}) nicht gefunden.",
                key, idx.lang
            )
        })?;

    let sec = &idx.sections[target_pos];
    let mut content = sec.content_markdown.clone();
    let mut truncated = false;
    let mut included_children: Vec<String> = Vec::new();

    if include_children {
        let base_level = sec.level;
        for child in idx.sections.iter().skip(target_pos + 1) {
            if child.level <= base_level {
                break;
            }
            let heading_prefix = "#".repeat(child.level as usize);
            let block = format!("\n\n{} {}\n\n{}", heading_prefix, child.title, child.content_markdown);
            if content.len() + block.len() > MAX_SECTION_BYTES {
                truncated = true;
                break;
            }
            content.push_str(&block);
            included_children.push(child.id.clone());
        }
    }

    if content.len() > MAX_SECTION_BYTES {
        let mut end = MAX_SECTION_BYTES;
        while !content.is_char_boundary(end) && end > 0 {
            end -= 1;
        }
        content.truncate(end);
        truncated = true;
    }

    let child_ids: Vec<Value> = idx
        .sections
        .iter()
        .skip(target_pos + 1)
        .take_while(|c| c.level > sec.level)
        .filter(|c| c.parent_id.as_deref() == Some(sec.id.as_str()))
        .map(|c| json!({ "section_id": c.id, "title": c.title, "level": c.level }))
        .collect();

    Ok(json!({
        "lang": idx.lang,
        "section_id": sec.id,
        "title": sec.title,
        "level": sec.level,
        "chapter": sec.chapter,
        "breadcrumb": sec.breadcrumb,
        "truncated": truncated,
        "max_bytes": MAX_SECTION_BYTES,
        "included_children": included_children,
        "child_sections": child_ids,
        "content_markdown": content
    }))
}

pub fn get_guidance(
    topic: &str,
    id: Option<&str>,
    query: Option<&str>,
    lang: Option<&str>,
) -> Result<Value, String> {
    let l = normalize_lang(lang);
    let id_filter = id.map(str::trim).filter(|s| !s.is_empty());
    let query_lower = query
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty());

    match topic.trim().to_ascii_lowercase().as_str() {
        "use_cases" => {
            let root = use_cases_value();
            let arr = root
                .get("use_cases")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let filtered: Vec<Value> = arr
                .into_iter()
                .filter(|item| {
                    if let Some(target_id) = id_filter {
                        return item.get("id").and_then(|v| v.as_str()) == Some(target_id);
                    }
                    if let Some(ref q) = query_lower {
                        return item.to_string().to_lowercase().contains(q);
                    }
                    true
                })
                .collect();

            if id_filter.is_some() && filtered.is_empty() {
                return Err(format!("Use-Case-Playbook '{}' nicht gefunden.", id_filter.unwrap_or("")));
            }
            Ok(json!({
                "topic": "use_cases",
                "lang": l,
                "hybrid_policy": root.get("hybrid_policy").and_then(|v| v.get(l).or_else(|| v.get("de"))).cloned().unwrap_or(Value::Null),
                "external_knowledge_note": root.get("external_knowledge_note").and_then(|v| v.get(l).or_else(|| v.get("de"))).cloned().unwrap_or(Value::Null),
                "count": filtered.len(),
                "items": filtered
            }))
        }
        "troubleshooting" => {
            let root = troubleshooting_value();
            let arr = root
                .get("clusters")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let filtered: Vec<Value> = arr
                .into_iter()
                .filter(|item| {
                    if let Some(target_id) = id_filter {
                        return item.get("id").and_then(|v| v.as_str()) == Some(target_id);
                    }
                    if let Some(ref q) = query_lower {
                        return item.to_string().to_lowercase().contains(q);
                    }
                    true
                })
                .collect();

            if id_filter.is_some() && filtered.is_empty() {
                return Err(format!("Troubleshooting-Cluster '{}' nicht gefunden.", id_filter.unwrap_or("")));
            }
            Ok(json!({
                "topic": "troubleshooting",
                "lang": l,
                "external_knowledge_policy": external_knowledge_policy(l),
                "count": filtered.len(),
                "items": filtered
            }))
        }
        "ui_glossary" => {
            let root = ui_glossary_value();
            if let Some(target_id) = id_filter {
                let area = root
                    .get("ui_areas")
                    .and_then(|v| v.as_array())
                    .and_then(|arr| {
                        arr.iter()
                            .find(|item| item.get("id").and_then(|v| v.as_str()) == Some(target_id))
                            .cloned()
                    });
                if let Some(a) = area {
                    return Ok(json!({
                        "topic": "ui_glossary",
                        "lang": l,
                        "item": a
                    }));
                }
                return Err(format!("UI-Bereich '{}' nicht gefunden.", target_id));
            }
            if let Some(ref q) = query_lower {
                let areas: Vec<Value> = root
                    .get("ui_areas")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter(|i| i.to_string().to_lowercase().contains(q))
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
                let terms: Vec<Value> = root
                    .get("terms")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter(|i| i.to_string().to_lowercase().contains(q))
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
                let matrix: Vec<Value> = root
                    .get("ui_vs_mcp_matrix")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter(|i| i.to_string().to_lowercase().contains(q))
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
                return Ok(json!({
                    "topic": "ui_glossary",
                    "lang": l,
                    "query": q,
                    "ui_areas": areas,
                    "ui_vs_mcp_matrix": matrix,
                    "terms": terms
                }));
            }
            Ok(json!({
                "topic": "ui_glossary",
                "lang": l,
                "ui_areas": root.get("ui_areas").cloned().unwrap_or_else(|| json!([])),
                "ui_vs_mcp_matrix": root.get("ui_vs_mcp_matrix").cloned().unwrap_or_else(|| json!([])),
                "terms": root.get("terms").cloned().unwrap_or_else(|| json!([]))
            }))
        }
        other => Err(format!(
            "Unbekanntes topic '{}'. Erlaubt sind: 'use_cases', 'troubleshooting', 'ui_glossary'.",
            other
        )),
    }
}

pub fn list_resources() -> Value {
    json!([
        {
            "uri": RESOURCE_URI_GUIDE_DE,
            "name": "User Guide (DE)",
            "description": "Vollständiges LineageGraph-Anwenderhandbuch auf Deutsch (Tier 0, Zero-PII).",
            "mimeType": "text/markdown"
        },
        {
            "uri": RESOURCE_URI_GUIDE_EN,
            "name": "User Guide (EN)",
            "description": "Complete LineageGraph user guide in English (Tier 0, Zero-PII).",
            "mimeType": "text/markdown"
        },
        {
            "uri": RESOURCE_URI_USE_CASES,
            "name": "Use-Case Routing Playbooks",
            "description": "Schlanke Routing-Playbooks für 13 Kern-Use-Cases mit UI-vs.-MCP-Aufteilung (Tier 0, Zero-PII).",
            "mimeType": "application/json"
        },
        {
            "uri": RESOURCE_URI_TROUBLESHOOTING,
            "name": "App Troubleshooting & Boundaries",
            "description": "LineageGraph-spezifische Grenzen, Diagnose-Cluster und Verweis auf Online-Quellen für allgemeines Fach-/Rechtswissen.",
            "mimeType": "application/json"
        },
        {
            "uri": RESOURCE_URI_UI_GLOSSARY,
            "name": "UI Map, Capability Matrix & Glossary",
            "description": "UI-Bereiche, UI-vs.-MCP-Fähigkeitsmatrix und zentrale App-Begriffe (DE/EN).",
            "mimeType": "application/json"
        }
    ])
}

pub fn read_resource(uri: &str) -> Result<(&'static str, &'static str), String> {
    match uri.trim() {
        RESOURCE_URI_GUIDE_DE => Ok(("text/markdown", USER_GUIDE_DE)),
        RESOURCE_URI_GUIDE_EN => Ok(("text/markdown", USER_GUIDE_EN)),
        RESOURCE_URI_USE_CASES => Ok(("application/json", USE_CASES_JSON)),
        RESOURCE_URI_TROUBLESHOOTING => Ok(("application/json", APP_TROUBLESHOOTING_JSON)),
        RESOURCE_URI_UI_GLOSSARY => Ok(("application/json", UI_GLOSSARY_JSON)),
        other => Err(format!("Unbekannte MCP-Resource-URI '{}'.", other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_github_slug_parity_and_duplicates() {
        let mut seen = HashMap::new();
        assert_eq!(
            github_slug("2.1 Personen- und Familiendaten verwalten", &mut seen),
            "21-personen--und-familiendaten-verwalten"
        );
        assert_eq!(
            github_slug("2.5 GEDCOM-Import & 3-Wege-Datenabgleich", &mut seen),
            "25-gedcom-import--3-wege-datenabgleich"
        );
        assert_eq!(
            github_slug("Was macht die Funktion?", &mut seen),
            "was-macht-die-funktion"
        );
        assert_eq!(
            github_slug("Was macht die Funktion?", &mut seen),
            "was-macht-die-funktion-1"
        );
        assert_eq!(
            github_slug("Größe & Prüfung", &mut seen),
            "größe--prüfung"
        );
    }

    #[test]
    fn test_all_ai_context_json_parse_and_guide_slugs_exist() {
        let uc: Value = serde_json::from_str(USE_CASES_JSON).expect("use_cases.json muss gültiges JSON sein");
        let tr: Value = serde_json::from_str(APP_TROUBLESHOOTING_JSON)
            .expect("app_troubleshooting.json muss gültiges JSON sein");
        let gl: Value = serde_json::from_str(UI_GLOSSARY_JSON)
            .expect("ui_glossary.json muss gültiges JSON sein");

        let de_idx = guide_index("de");
        let en_idx = guide_index("en");
        assert!(de_idx.sections.len() > 30);
        assert!(en_idx.sections.len() > 30);

        let check_slug = |lang: &str, slug: &str, ctx: &str| {
            let idx = if lang == "en" { en_idx } else { de_idx };
            assert!(
                idx.by_id.contains_key(slug) || idx.by_anchor.contains_key(slug),
                "Fehlender Slug '{}' ({}) in {}",
                slug,
                lang,
                ctx
            );
        };

        for item in uc["use_cases"].as_array().unwrap() {
            let id = item["id"].as_str().unwrap();
            for lang in ["de", "en"] {
                for s in item["user_guide_sections"][lang].as_array().unwrap() {
                    check_slug(lang, s.as_str().unwrap(), id);
                }
            }
        }
        for item in tr["clusters"].as_array().unwrap() {
            let id = item["id"].as_str().unwrap();
            for lang in ["de", "en"] {
                for s in item["related_guide_sections"][lang].as_array().unwrap() {
                    check_slug(lang, s.as_str().unwrap(), id);
                }
            }
        }
        for item in gl["ui_areas"].as_array().unwrap() {
            let id = item["id"].as_str().unwrap();
            for lang in ["de", "en"] {
                check_slug(lang, item["guide_section"][lang].as_str().unwrap(), id);
            }
        }
    }

    #[test]
    fn test_search_ranking_and_section_fetch() {
        for q in ["3-Wege-Merge", "Wandposter", "Netzlaufwerk", "RESN"] {
            let res = search_guide(q, Some("de"), 5, true).unwrap();
            assert!(
                res["count"].as_u64().unwrap() > 0,
                "Erwartete Suchtreffer für '{}'",
                q
            );
        }

        let sec = get_section("29-ki-anbindung-ki-layout-mcp-server-vorschlagskorb--lokale-ki", Some("de"), true).unwrap();
        assert!(!sec["content_markdown"].as_str().unwrap().is_empty());
        assert!(!sec["child_sections"].as_array().unwrap().is_empty());
        assert!(sec["content_markdown"].as_str().unwrap().len() <= MAX_SECTION_BYTES);
    }

    #[test]
    fn test_guidance_and_resources() {
        let uc = get_guidance("use_cases", Some("gedcom_3way_merge"), None, Some("de")).unwrap();
        assert_eq!(uc["count"], 1);

        let tr = get_guidance("troubleshooting", None, Some("403"), Some("de")).unwrap();
        assert!(tr["count"].as_u64().unwrap() >= 1);

        let gl = get_guidance("ui_glossary", None, None, Some("en")).unwrap();
        assert!(!gl["ui_vs_mcp_matrix"].as_array().unwrap().is_empty());

        for uri in [
            RESOURCE_URI_GUIDE_DE,
            RESOURCE_URI_GUIDE_EN,
            RESOURCE_URI_USE_CASES,
            RESOURCE_URI_TROUBLESHOOTING,
            RESOURCE_URI_UI_GLOSSARY,
        ] {
            let (mime, body) = read_resource(uri).unwrap();
            assert!(!mime.is_empty());
            assert!(!body.is_empty());
        }
        assert!(read_resource("lineagegraph://docs/does-not-exist").is_err());
    }
}
