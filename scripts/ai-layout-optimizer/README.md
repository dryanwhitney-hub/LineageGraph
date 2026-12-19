# LineageGraph Zero-PII AI Layout Optimizer (Referenzskript)

Dieses eigenständige Python-Skript verarbeitet die aus LineageGraph exportierten, anonymisierten `.lgai.json`-Pakete (`lineagegraph-ai-layout-v1`) für große Stammbäume (300–1.000+ Personen).

## Voraussetzungen

- **Python 3.10+**
- Empfohlene Geometrie-Pakete:
  ```bash
  pip install shapely networkx numpy scipy
  ```
  *(Das Skript läuft auch ohne `shapely` im Standardbibliotheks-Fallback, für exakte komplexe SVG-Konturen wird `shapely` empfohlen.)*

## Verwendung

1. In LineageGraph im Design Studio → Tab **Zielzonen** → **KI-Layout-Austausch (Zero-PII)** → **Rohpaket exportieren…** wählen (`.lgai.json`, optional inkl. `.lgai.wireframe.svg` und `.lgai.prompt.md`).
2. Optimierer direkt ausführen (oder von einem Coding-Agenten wie Claude Code, Cursor, Antigravity oder einer lokalen Ollama-Engine auf Basis der `.lgai.prompt.md` gezielt anpassen lassen):
   ```bash
   python scripts/ai-layout-optimizer/optimize_lgai.py pfad/zu/lineagegraph_doc_xxxxxx.lgai.json --generate-trees
   ```
3. Kontroll-SVG (`*.preview.svg`) im Browser/Inkscape prüfen und bei Bedarf Parameter/Konturen iterativ verfeinern.
4. In LineageGraph über **KI-Layout importieren…** die bearbeitete `.lgai.json` laden, den Prüfbericht (0 Überlappungen, 0 Kontur-Überschreitungen, geschützte Pins) sichten und mit einem Klick übernehmen.
