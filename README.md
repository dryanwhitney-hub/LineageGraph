# LineageGraph (Froning Familienbuch)

Eine plattformübergreifende Desktop-Anwendung zur Erfassung, Verwaltung, computergestützten genealogischen Analyse, visuellen Aufbereitung und Veröffentlichung von Familiengeschichten.

- **Frontend:** Vue 3 + TypeScript + Vite + HTML5 Canvas & SVG
- **Backend:** Tauri v2 + Rust 2024 + Rusqlite (WAL-Modus)
- **Persistenz:** Lokale SQLite-Datenbanken im Anwendungsdatenverzeichnis

---

## Dokumentation & ALM-Spezifikationen

Die gesamte Dokumentation ist modular strukturiert und über den zentralen **[INDEX.md](file:///c:/dev/Froning/app/LineageGraph/INDEX.md)** zugänglich:

- **[INDEX.md](file:///c:/dev/Froning/app/LineageGraph/INDEX.md):** Zentraler Dokumentations- und Navigations-Hub
- **[USER_GUIDE.md](file:///c:/dev/Froning/app/LineageGraph/USER_GUIDE.md):** Mehrsprachiges Anwenderhandbuch ([Deutsch](file:///c:/dev/Froning/app/LineageGraph/docs/user-guide/USER_GUIDE.de.md) · [English](file:///c:/dev/Froning/app/LineageGraph/docs/user-guide/USER_GUIDE.en.md)) für Endnutzer & Genealogen
- **[REQ.md](file:///c:/dev/Froning/app/LineageGraph/docs/REQ.md):** Fachliches Anforderungsdokument (Requirements Specification)
- **[SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md):** Technische Spezifikation & Komponenten-Mapping
- **[Architecture.md](file:///c:/dev/Froning/app/LineageGraph/docs/Architecture.md):** C4/Komponenten-Architekturschaubild & Traceability-Matrix
- **[TEST_CASES.md](file:///c:/dev/Froning/app/LineageGraph/docs/TEST_CASES.md):** Test- und Qualitäts-Dokument (Unit-, Component- & Integrationstests)

---

## Entwicklung & Build

- `npm run dev` startet den Vite-Entwicklungsserver für das Frontend.
- `npm run check:locales` prüft die vollständige Schlüssel-Parität aller Sprachdateien (`de`, `en`, `fr`, `pt`).
- `npm run check:guide` prüft die Kapitel-, Glossar-Anker- und Link-Konsistenz aller Handbuch-Sprachen (`docs/user-guide/USER_GUIDE.<locale>.md`).
- `npm run licenses:generate` aktualisiert [THIRD_PARTY_LICENSES.txt](file:///c:/dev/Froning/app/LineageGraph/THIRD_PARTY_LICENSES.txt) aus den installierten Abhängigkeiten.
- `npm run build` führt `check:locales`, `check:guide`, die TypeScript-Typenprüfung (`vue-tsc`) und den Produktions-Build durch.
- `npm run tauri dev` startet die vollständige Desktop-Anwendung im Entwicklungsmodus.
- `cargo test --manifest-path src-tauri/Cargo.toml` führt alle Backend-Tests aus.

---

## Lizenz & Sicherheit

- **Lizenz:** Proprietär (Alle Rechte vorbehalten) – siehe [license.txt](file:///c:/dev/Froning/app/LineageGraph/license.txt). Hinweise zu verwendeten Open-Source-Komponenten finden sich in [THIRD_PARTY_LICENSES.txt](file:///c:/dev/Froning/app/LineageGraph/THIRD_PARTY_LICENSES.txt).
- **Sicherheitsanalyse:** Automatisierte CodeQL-Scans für JavaScript/TypeScript und Rust über [`.github/workflows/codeql.yml`](file:///c:/dev/Froning/app/LineageGraph/.github/workflows/codeql.yml).
