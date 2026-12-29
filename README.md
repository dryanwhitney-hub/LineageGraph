# LineageGraph

A cross-platform desktop application for recording, managing, computationally analyzing, visually designing, and publishing family histories.

- **Frontend:** Vue 3 + TypeScript + Vite + HTML5 Canvas & SVG
- **Backend:** Tauri v2 + Rust 2024 + Rusqlite (WAL mode / Rollback Journal on network shares)
- **Persistence:** Local SQLite databases in the application data directory or user-configured local/network storage paths

---

## Documentation & ALM Specifications

The full documentation suite is modularly structured and accessible via the central **[INDEX.md](INDEX.md)**:

- **[INDEX.md](INDEX.md):** Central Documentation & Navigation Hub
- **[USER_GUIDE.md](USER_GUIDE.md):** Multilingual User Guide ([Deutsch](docs/user-guide/USER_GUIDE.de.md) · [English](docs/user-guide/USER_GUIDE.en.md)) for end users & genealogists
- **[REQ.md](docs/REQ.md):** Functional Requirements Specification
- **[SPEC.md](docs/SPEC.md):** Technical Specification & Component Mapping
- **[Architecture.md](docs/Architecture.md):** C4/Component Architecture Diagram, ERD & Traceability Matrix
- **[TEST_CASES.md](docs/TEST_CASES.md):** Test & Quality Assurance Specification (Unit, Component & Integration Tests)

---

## Development & Build

- `npm run dev` starts the Vite development server for the frontend.
- `npm run check:locales` verifies full key parity across all UI locale files (`de`, `en`, `fr`, `pt`).
- `npm run check:guide` verifies section parity, glossary anchors, and internal links across all user guide translations (`docs/user-guide/USER_GUIDE.<locale>.md`).
- `npm run licenses:generate` regenerates [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) from installed dependencies.
- `npm run build:viewer` builds the standalone Zero-Knowledge PWA Viewer (`dist-viewer/`) and syncs its bundle to `public/viewer-bundle/`.
- `npm run build` runs `check:locales`, `check:guide`, `build:viewer`, TypeScript verification (`vue-tsc`), and the frontend production build.
- `npm run tauri dev` launches the full desktop application in development mode.
- `cargo test --manifest-path src-tauri/Cargo.toml` executes all Rust backend tests.

---

## License & Security

- **License:** Proprietary (All rights reserved) — see [license.txt](license.txt). Notices for included open-source components are documented in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).
- **Security Analysis:** Automated CodeQL scans for JavaScript/TypeScript and Rust configured in [`.github/workflows/codeql.yml`](.github/workflows/codeql.yml).
