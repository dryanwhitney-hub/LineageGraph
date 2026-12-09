# LineageGraph (Froning Family Chronicle)

A cross-platform desktop application for recording, managing, computationally analyzing, visually designing, and publishing family histories.

- **Frontend:** Vue 3 + TypeScript + Vite + HTML5 Canvas & SVG
- **Backend:** Tauri v2 + Rust 2024 + Rusqlite (WAL mode / Rollback Journal on network shares)
- **Persistence:** Local SQLite databases in the application data directory or user-configured local/network storage paths

---

## Documentation & ALM Specifications

The full documentation suite is modularly structured and accessible via the central **[INDEX.md](file:///c:/dev/Froning/app/LineageGraph/INDEX.md)**:

- **[INDEX.md](file:///c:/dev/Froning/app/LineageGraph/INDEX.md):** Central Documentation & Navigation Hub
- **[USER_GUIDE.md](file:///c:/dev/Froning/app/LineageGraph/USER_GUIDE.md):** Multilingual User Guide ([Deutsch](file:///c:/dev/Froning/app/LineageGraph/docs/user-guide/USER_GUIDE.de.md) · [English](file:///c:/dev/Froning/app/LineageGraph/docs/user-guide/USER_GUIDE.en.md)) for end users & genealogists
- **[REQ.md](file:///c:/dev/Froning/app/LineageGraph/docs/REQ.md):** Functional Requirements Specification
- **[SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md):** Technical Specification & Component Mapping
- **[Architecture.md](file:///c:/dev/Froning/app/LineageGraph/docs/Architecture.md):** C4/Component Architecture Diagram, ERD & Traceability Matrix
- **[TEST_CASES.md](file:///c:/dev/Froning/app/LineageGraph/docs/TEST_CASES.md):** Test & Quality Assurance Specification (Unit, Component & Integration Tests)

---

## Development & Build

- `npm run dev` starts the Vite development server for the frontend.
- `npm run check:locales` verifies full key parity across all UI locale files (`de`, `en`, `fr`, `pt`).
- `npm run check:guide` verifies section parity, glossary anchors, and internal links across all user guide translations (`docs/user-guide/USER_GUIDE.<locale>.md`).
- `npm run licenses:generate` regenerates [THIRD_PARTY_LICENSES.txt](file:///c:/dev/Froning/app/LineageGraph/THIRD_PARTY_LICENSES.txt) from installed dependencies.
- `npm run build` runs `check:locales`, `check:guide`, TypeScript verification (`vue-tsc`), and the frontend production build.
- `npm run tauri dev` launches the full desktop application in development mode.
- `cargo test --manifest-path src-tauri/Cargo.toml` executes all Rust backend tests.

---

## License & Security

- **License:** Proprietary (All rights reserved) — see [license.txt](file:///c:/dev/Froning/app/LineageGraph/license.txt). Notices for included open-source components are documented in [THIRD_PARTY_LICENSES.txt](file:///c:/dev/Froning/app/LineageGraph/THIRD_PARTY_LICENSES.txt).
- **Security Analysis:** Automated CodeQL scans for JavaScript/TypeScript and Rust configured in [`.github/workflows/codeql.yml`](file:///c:/dev/Froning/app/LineageGraph/.github/workflows/codeql.yml).
