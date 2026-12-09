# Fachliches Anforderungsdokument (Requirements Specification - REQ)

**System:** LineageGraph (Froning Familienbuch)  
**Dokument-Version:** 3.2.0  
**Status:** Freigegebener Ist-Stand  
**Datum:** 17. November 2026  
**Referenzierte Dokumente:** [SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md), [Architecture.md](file:///c:/dev/Froning/app/LineageGraph/docs/Architecture.md)

---

## 1. Einleitung & Zielsetzung

Dieses Dokument definiert alle fachlichen Anforderungen an das System **LineageGraph** (*stammbaum*). Es beschreibt den Funktionsumfang, den geschäftlichen Nutzen (Business Value) sowie die verbindlichen Akzeptanzkriterien und Geschäftsregeln.

Jede Anforderung besitzt eine eindeutige Kennung (`REQ-<DOMÄNE>-<NR>`), die lückenlos in der technischen Spezifikation ([SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md)) und der Traceability-Matrix ([Architecture.md](file:///c:/dev/Froning/app/LineageGraph/docs/Architecture.md)) referenziert wird.

```mermaid
graph TD
    classDef req fill:#e1f5fe,stroke:#0288d1,stroke-width:1.5px,color:#01579b;
    classDef cat fill:#f3e5f5,stroke:#7b1fa2,stroke-width:2px,color:#4a148c;

    CAT_TRM["1. Stammbaum-Verwaltung (TRM)"]:::cat
    CAT_DAT["2. Personen- & Beziehungsdaten (DAT)"]:::cat
    CAT_ALG["3. Genealogische Algorithmen (ALG)"]:::cat
    CAT_UI["4. Benutzeroberfläche & Views (UI)"]:::cat
    CAT_DSG["5. Design-Studio & Layout (DSG)"]:::cat
    CAT_IMP["6. Import & Merge-System (IMP)"]:::cat
    CAT_EXP["7. Export & Publikation (EXP)"]:::cat

    CAT_TRM --> REQ_TRM_001["REQ-TRM-001: Multi-Stammbaum-Verwaltung"]:::req
    CAT_TRM --> REQ_TRM_002["REQ-TRM-002: 2-Stufen-Sicherheitslöschung"]:::req
    CAT_TRM --> REQ_TRM_003["REQ-TRM-003: Leerzustand & Fallback"]:::req
    CAT_TRM --> REQ_TRM_004["REQ-TRM-004: App-Aktualisierung & Versionsprüfung"]:::req
    CAT_TRM --> REQ_TRM_005["REQ-TRM-005: Speicherort & Peer-Sync"]:::req
    CAT_TRM --> REQ_TRM_006["REQ-TRM-006: Baum-Backups & Wiederherstellung"]:::req

    CAT_DAT --> REQ_DAT_001["REQ-DAT-001: Personen-Erfassung & XREF-Gen"]:::req
    CAT_DAT --> REQ_DAT_002["REQ-DAT-002: Batch-Editierung & Validierung"]:::req
    CAT_DAT --> REQ_DAT_003["REQ-DAT-003: Eltern-Kind & Rekursionsprüfung"]:::req
    CAT_DAT --> REQ_DAT_004["REQ-DAT-004: Ehe- & Partnerschafts-Lifecycle"]:::req
    CAT_DAT --> REQ_DAT_005["REQ-DAT-005: Audit-Felder (CHAN / UID)"]:::req
    CAT_DAT --> REQ_DAT_006["REQ-DAT-006: Einzel- & Zweig-Löschung mit Backup"]:::req
    CAT_DAT --> REQ_DAT_007["REQ-DAT-007: Selektiver Personen-Merge"]:::req
    CAT_DAT --> REQ_DAT_008["REQ-DAT-008: Datums-Normalisierung & Formatierung"]:::req

    CAT_ALG --> REQ_ALG_001["REQ-ALG-001: Multi-Probanden-Verwaltung"]:::req
    CAT_ALG --> REQ_ALG_002["REQ-ALG-002: Henry-Code-Berechnung"]:::req
    CAT_ALG --> REQ_ALG_003["REQ-ALG-003: Kürzester Beziehungspfad (A*)"]:::req

    CAT_UI --> REQ_UI_001["REQ-UI-001: Interaktive Daten-Tabelle"]:::req
    CAT_UI --> REQ_UI_002["REQ-UI-002: Infinite-Canvas-Stammbaum"]:::req
    CAT_UI --> REQ_UI_003["REQ-UI-003: Detail-Drawer & Verwandtschafts-Inspector"]:::req
    CAT_UI --> REQ_UI_004["REQ-UI-004: Freie Schnellabfrage (Free Query)"]:::req
    CAT_UI --> REQ_UI_005["REQ-UI-005: Mehrsprachigkeit (DE/EN/FR/PT)"]:::req
    CAT_UI --> REQ_UI_006["REQ-UI-006: Statistik- & Analyse-Ansicht"]:::req

    CAT_DSG --> REQ_DSG_001["REQ-DSG-001: Automatisches Pedigree-Layout"]:::req
    CAT_DSG --> REQ_DSG_002["REQ-DSG-002: Orthogonale Linienbrücken"]:::req
    CAT_DSG --> REQ_DSG_003["REQ-DSG-003: Customizing von Personenkarten"]:::req
    CAT_DSG --> REQ_DSG_004["REQ-DSG-004: Hintergrundgestaltung & Bild-Persistenz"]:::req
    CAT_DSG --> REQ_DSG_005["REQ-DSG-005: Layout-Historie & Undo/Redo"]:::req
    CAT_DSG --> REQ_DSG_006["REQ-DSG-006: Hierarchische Stamm-/Zweig-Layouts"]:::req
    CAT_DSG --> REQ_DSG_007["REQ-DSG-007: Verschlüsselter Projekt-Export/-Import"]:::req

    CAT_IMP --> REQ_IMP_001["REQ-IMP-001: Atomarer GEDCOM-Vollimport"]:::req
    CAT_IMP --> REQ_IMP_002["REQ-IMP-002: GEDCOM-Staging & Matching"]:::req
    CAT_IMP --> REQ_IMP_003["REQ-IMP-003: Differentieller 3-Wege-Merge"]:::req

    CAT_EXP --> REQ_EXP_001["REQ-EXP-001: GEDCOM-Teilmengen-Export"]:::req
    CAT_EXP --> REQ_EXP_002["REQ-EXP-002: Strukturierter CSV-Export"]:::req
    CAT_EXP --> REQ_EXP_003["REQ-EXP-003: Autarke HTML-Chronik"]:::req
    CAT_EXP --> REQ_EXP_004["REQ-EXP-004: Hochauflösender Bild-/Vektorexport"]:::req
    CAT_EXP --> REQ_EXP_005["REQ-EXP-005: LaTeX/TikZ-Buchchronik"]:::req
```

---

## 2. Fachliche Anforderungen nach Domänen

### 2.1 Stammbaum- & Workspace-Verwaltung (TRM)

#### REQ-TRM-001: Multi-Stammbaum-Verwaltung & Umschaltung
- **Titel & Kurzbeschreibung:** Verwaltung voneinander vollständig isolierter Stammbäume mit nahtlosem Wechsel im laufenden Betrieb.
- **Fachlicher Zweck / Business Value:** Ermöglicht Genealogen die parallele Bearbeitung verschiedener Familienlinien oder Forschungsstände ohne Vermischung von Datensätzen.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Alle Stammbäume müssen als eigenständige `.db`-Dateien im anwendungseigenen Verzeichnis abgelegt werden.
  2. Die Benutzeroberfläche muss eine Auswahlliste aller verfügbaren Stammbäume anbieten.
  3. Beim Wechsel des aktiven Stammbaums muss der SQLite-Verbindungspool im Backend transparent umgehängt werden, ohne dass die Desktop-Applikation neu gestartet werden muss.
  4. Nach dem Umschalten müssen alle Frontend-Zustände (Personenliste, Probanden, Filter, Historie) synchron aktualisiert werden.
- **Technische Spezifikation:** Siehe [SPEC-TRM-001 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-trm-001---req-trm-001)

#### REQ-TRM-002: Zweistufige Sicherheitslöschung mit Prozess-Schutz
- **Titel & Kurzbeschreibung:** Physisches, rückstandsfreies Löschen eines Stammbaums mit zweistufiger Sicherheitsabfrage und Betriebssystem-Sperrschutz.
- **Fachlicher Zweck / Business Value:** Verhindert katastrophalen Datenverlust durch versehentliche Klicks und garantiert die saubere Dateifreigabe unter Windows.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Das Löschen erfordert zwei aufeinanderfolgende modale Bestätigungsschritte.
  2. Im Dialog muss der "Abbrechen"-Button optisch priorisiert gerendert werden und standardmäßig den Tastaturfokus besitzen (Autofokus).
  3. Vor dem Entfernen muss die aktive SQLite-Verbindung geflusht (WAL-Checkpoint), geschlossen und auf eine In-Memory-Instanz umgeleitet werden, um Windows-Filelocks (`ERROR_SHARING_VIOLATION`) aufzuheben.
  4. Alle zugehörigen Dateiartefakte (`.db`, `.db-wal`, `.db-shm`, `.db-journal`, `.sqlite*`) müssen physisch gelöscht werden; bei Sperrung greift eine Retry-Schleife mit exponentiellem Backoff.
  5. Andere Stammbäume dürfen unter keinen Umständen tangiert werden.
- **Technische Spezifikation:** Siehe [SPEC-TRM-002 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-trm-002---req-trm-002)

#### REQ-TRM-003: Automatischer Fallback & Leerzustands-Behandlung
- **Titel & Kurzbeschreibung:** Zustandshandling beim Löschen des letzten aktiven Stammbaums sowie Neuanlage beim GEDCOM-Import.
- **Fachlicher Zweck / Business Value:** Schützt die Anwendungsstabilität vor Null-Pointer-Zuständen und führt den Benutzer geführt durch die Neuerstellung.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Verbleiben nach einem Löschvorgang weitere Stammbäume, wird automatisch der lexikografisch nächste geöffnet.
  2. War der gelöschte Stammbaum der letzte, wechselt die Anwendung in einen konsistenten Leerzustand: `activeTree = ''`, Deaktivierung des Lösch-Buttons, Anzeige von Hinweisen.
  3. Erfolgt ein GEDCOM-Import im Leerzustand, muss automatisch ein neuer Stammbaum basierend auf dem Dateinamen erzeugt werden.
- **Technische Spezifikation:** Siehe [SPEC-TRM-003 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-trm-003---req-trm-003)

#### REQ-TRM-004: App-Aktualisierung & Versionsprüfung
- **Titel & Kurzbeschreibung:** Integrierte Prüfung auf neue Softwareversionen beim Anwendungsstart sowie manuelle Aktualisierungsabfrage in den Programmeinstellungen mit Bestätigungsdialog.
- **Fachlicher Zweck / Business Value:** Stellt sicher, dass Endanwender stets über Verbesserungen, Fehlerkorrekturen und neue genealogische Werkzeuge informiert werden und Updates transparent per Ein-Klick-Bestätigung installieren können.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Beim Start der Desktop-Applikation muss im Hintergrund über einen Low-Level-TCP-Ping geprüft werden, ob eine Internetverbindung aufgebaut werden kann.
  2. Nur bei aktiver Internetverbindung wird die Update-Schnittstelle (GitHub Releases / Tauri Updater) abgefragt. Ist keine Verbindung vorhanden, bleibt die App geräuschlos im regulären Betrieb, ohne blockierende Fehlermeldungen anzuzeigen.
  3. Im Einstellungsfenster (`⚙️ Einstellungen` -> dedizierter Bereich `ℹ️ Über LineageGraph`) sowie in der oberen Kopfleiste muss der Anwender jederzeit das mehrsprachige Anwenderhandbuch (`docs/user-guide/USER_GUIDE.<locale>.md`, mindestens `de` und `en`) im integrierten Handbuch-Fenster (`UserGuideWindow.vue`) aufrufen, manuell nach neuen Versionen suchen sowie App-Metadaten (Logo, Entwickler & Kontakt, Version, Technologie, proprietäre Lizenz gemäß `license.txt`, 100% lokale Datenspeicherung) und die Drittanbieter-Lizenzen (`THIRD_PARTY_LICENSES.txt`) einsehen können. Beim Öffnen startet das Handbuch automatisch in der eingestellten App-Sprache (`currentAppLocale`) mit Englisch (`en`) als Fallback; innerhalb des Handbuch-Fensters steht ein nicht-persistenter Sprachumschalter zur Verfügung.
  4. Liegt eine neuere Version vor (sowohl beim Start als auch bei manueller Suche), muss ein Bestätigungsdialog eingeblendet werden, der Versionsnummer, optionale Release Notes und Optionen zum sofortigen Installieren (`✨ Jetzt aktualisieren`) oder Verschieben (`Später erinnern`) anbietet.
  5. Erst nach expliziter Bestätigung durch den Anwender wird das Installationspaket heruntergeladen und die Installation eingeleitet. Nach erfolgreichem Versionswechsel kann ein „Was ist neu“-Dialog (`WhatsNewModal.vue`) die Versionshinweise (Markdown XSS-bereinigt via `releaseNotes.ts`) übersichtlich darstellen.
- **Technische Spezifikation:** Siehe [SPEC-TRM-004 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-trm-004---req-trm-004)

#### REQ-TRM-005: Konfigurierbarer Speicherort & Peer-Synchronisation
- **Titel & Kurzbeschreibung:** Verlagerung des Datenbank-Verzeichnisses (z. B. auf ein Netzlaufwerk oder Cloud-Sync-Ordner) inklusive Vorab-Inspektion, automatischer Netzwerk-Erkennung und Multi-User-Peer-Polling.
- **Fachlicher Zweck / Business Value:** Ermöglicht das gemeinsame Arbeiten an Familienstammbäumen über geteilte Verzeichnisse oder lokale Netzwerke mit transparenter Sichtbarkeit aktiver Sitzungen und automatischem Reload bei externen Änderungen.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Anwender können das Zielverzeichnis in den Einstellungen (`⚙️ Einstellungen` -> `Speicherort`) inspizieren (`inspect_storage_directory`), bevor sie den Speicherort wechseln (`change_storage_directory`).
  2. Ist der konfigurierte benutzerdefinierte Pfad nicht erreichbar, fällt die Anwendung sicher auf das lokale Standardverzeichnis zurück und signalisiert dies über `is_fallback_active` und `storage_warning`.
  3. Über `poll_storage_sync_state` werden Änderungen an Stammbäumen (`genealogy_fingerprint`), Design-Dokumenten (`design_doc_timestamps`) sowie aktive Peer-Sitzungen (mit konfigurierbarem Anzeigenamen) erkannt und beim Beenden über `close_peer_session` sauber abgemeldet.
- **Technische Spezifikation:** Siehe [SPEC-TRM-005 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-trm-005---req-trm-005)

#### REQ-TRM-006: Lokale Baum-Backups & Komplettsicherung
- **Titel & Kurzbeschreibung:** Erstellen, Auflisten, Wiederherstellen und Löschen von Sicherungskopien einzelner Stammbäume sowie Export einer Komplettsicherung aller Datenbanken.
- **Fachlicher Zweck / Business Value:** Bietet Endanwendern direkte, selbstständige Datensicherung und Punkt-Wiederherstellung ohne manuelles Hantieren mit SQLite-Dateien im Dateisystem.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Für den aktiven Stammbaum können jederzeit manuelle Backups angelegt (`create_tree_backup`), aufgelistet (`list_tree_backups`), wiederhergestellt (`restore_tree_backup`) und gelöscht (`delete_tree_backup`) werden.
  2. Beim Wiederherstellen eines Backups wird die aktive SQLite-Verbindung sicher geschlossen, die Datei zurückgespielt und der Zustand im Frontend neu geladen.
  3. Über `backup_all_databases` lassen sich sämtliche Stammbaum-Datenbanken des aktuellen Speicherorts gesammelt in ein gewähltes Zielverzeichnis sichern.
- **Technische Spezifikation:** Siehe [SPEC-TRM-006 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-trm-006---req-trm-006)

---

### 2.2 Personen- & Beziehungsstammdaten (DAT)

#### REQ-DAT-001: Personen-Erfassung & Inkrementelle XREF-Generierung
- **Titel & Kurzbeschreibung:** Neuanlage von Einzelpersonen (unabhängig oder verknüpft) mit automatischer Vergabe eindeutiger GEDCOM-konformer XREF-Bezeichner.
- **Fachlicher Zweck / Business Value:** Gewährleistet lückenlose Normierung und Kompatibilität mit dem GEDCOM-Standard ohne manuelle ID-Kollisionsprüfungen.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Unterstützt Anlage als Einzelperson, Kind eines Paares, Elternteil oder Partner einer Person.
  2. Die neue ID wird über das Backend als höchste existierende numerische Folge im Format `@I<Nr>@` (z. B. `I1`, `I245`) ermittelt.
  3. Erfassung von Vorname, Nachname, Geschlecht (`M`, `F`, `U`), Geburtsdatum, Geburtsort, Sterbedatum und Sterbeort.
- **Technische Spezifikation:** Siehe [SPEC-DAT-001 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dat-001---req-dat-001)

#### REQ-DAT-002: Tabellarische Batch-Editierung & Validierungs-Engine
- **Titel & Kurzbeschreibung:** Direkte Inline-Bearbeitung von Personendaten im Tabellenmodus mit Validierungsprüfung und atomarer Speicherung.
- **Fachlicher Zweck / Business Value:** Ermöglicht Massenkorrekturen und rasche Datenpflege bei großen Genealogie-Beständen mit sofortiger Fehleranzeige.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Modifizierte Zellen werden im Frontend als Arbeitsentwurf gepuffert.
  2. IDs müssen zwingend valide GEDCOM-XREFs sein (Regex: `^@?[A-Za-z0-9_:-]+@?$`).
  3. Bei ID-Änderung werden alle relationalen Fremdschlüssel (`families`, `parent_child`, `events`, `root_ancestors`, `proband_henry_codes`, `design_layouts`) konsistent kaskadierend umbenannt.
  4. Die Speicherung aller Änderungen erfolgt atomar in einer einzigen Datenbanktransaktion.
- **Technische Spezifikation:** Siehe [SPEC-DAT-002 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dat-002---req-dat-002)

#### REQ-DAT-003: Eltern-Kind-Verknüpfung mit Zyklus- & Rekursionserkennung
- **Titel & Kurzbeschreibung:** Zuweisung und Modifikation von Vater und Mutter mit Vorab-Prüfung gegen genealogische Schleifen.
- **Fachlicher Zweck / Business Value:** Schützt die Datenbankintegrität vor biologisch und logisch unmöglichen Zyklen (z. B. eine Person wird ihr eigener Großelternteil).
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Vor dem Speichern prüft eine Tiefen- oder Breitensuche, ob das Kind bereits in der Ahnenlinie des vorgeschlagenen Elternteils existiert.
  2. Selbstreferenzen (`Kind == Elternteil`) werden sofort abgewiesen.
  3. Bei Erkennung einer Rekursion wird die Operation mit einer Fehlermeldung abgebrochen und die Datenbank verbleibt unverändert.
  4. Nach erfolgreicher Modifikation werden die Henry-Codes aller aktiven Probanden automatisch neu berechnet.
- **Technische Spezifikation:** Siehe [SPEC-DAT-003 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dat-003---req-dat-003)

#### REQ-DAT-004: Partnerschafts- und Ehedaten-Management
- **Titel & Kurzbeschreibung:** Verknüpfung, Bearbeitung und Auflösung von Ehen und Lebenspartnerschaften inklusive Scheidungsstatus.
- **Fachlicher Zweck / Business Value:** Vollständige Abbildung komplexer Familienverhältnisse über mehrere Generationen und Zweige.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Zu jeder Partnerverbindung können Heiratsdatum, Scheidungsdatum und ein explizites Scheidungsflag hinterlegt werden.
  2. Partner können interaktiv neu miteinander verknüpft werden; dabei wird ein neuer Familiendatensatz angelegt.
  3. Eine Familie kann aufgelöst werden (`unlink_family`), wodurch die Partner-Verknüpfung gelöscht wird, während die Personen erhalten bleiben.
  4. Kinder können direkt zu einer Familie hinzugefügt oder entfernt werden.
- **Technische Spezifikation:** Siehe [SPEC-DAT-004 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dat-004---req-dat-004)

#### REQ-DAT-005: Audit- & Revisionsfelder (GEDCOM CHAN / UID)
- **Titel & Kurzbeschreibung:** Automatische Nachführung von Änderungszeitstempeln und eindeutigen Identifikatoren bei Modifikationen.
- **Fachlicher Zweck / Business Value:** Revisionssicherheit und Synchronisierbarkeit bei anschließendem GEDCOM-Export.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Bei Neuanlage einer Person ohne UID wird automatisch eine UUID v4 im Feld `_UID` persistiert.
  2. Jede Bearbeitung aktualisiert das Tag `CHAN` mit aktuellem Datum und Uhrzeit im Format `DD MMM YYYY / HH:MM:SS`.
- **Technische Spezifikation:** Siehe [SPEC-DAT-005 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dat-005---req-dat-005)

#### REQ-DAT-006: Einzel- & Zweig-Löschung mit Backup-Sicherung
- **Titel & Kurzbeschreibung:** Vollständiges Löschen einzelner Personen oder ganzer isolierter Familienzweige aus der Datenbank inklusive automatischer `.bak`-Snapshot-Erstellung und relationaler Kaskadenbereinigung.
- **Fachlicher Zweck / Business Value:** Sicheres Entfernen fehlerhafter oder irrelevanter Datenbestände ohne Risiko eines Datenverlusts und ohne Verbleib von verwaisten Familien- oder Beziehungsfragmenten.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Vor Ausführung jeder Löschung muss automatisch ein Backup-Snapshot der aktiven `.db`-Datei (`<treename>_<action>_<timestamp>.db.bak`) im Datenbankverzeichnis angelegt werden.
  2. Kaskadierende Bereinigung aller abhängigen Datensätze: `parent_child`, `families`, `events`, `research_tasks`, `root_ancestors` und `proband_henry_codes`.
  3. Familien, die nach dem Entfernen der Person(en) weder Partner noch Kinder besitzen, werden automatisch entfernt.
  4. Die Benutzeroberfläche erzwingt einen 2-stufigen Sicherheitsdialog mit Standardfokus auf der Abbrechen-Schaltfläche.
- **Technische Spezifikation:** Siehe [SPEC-DAT-006 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dat-006---req-dat-006)

#### REQ-DAT-007: Selektiver Personen-Merge mit Konfliktlösung
- **Titel & Kurzbeschreibung:** Interaktive Zusammenführung zweier Personendatensätze (Ziel- und Quell-Eintrag) über eine Vergleichsmaske mit feldweiser Attributübernahme, Eltern- und Partner-Auflösung sowie automatischer Revisionsnotiz.
- **Fachlicher Zweck / Business Value:** Bereinigung von Dubletten und Konsolidierung isolierter Fragmente mit dem Hauptstammbaum unter voller Kontrolle über divergierende Werte.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Die Benutzeroberfläche bietet eine zweispaltige Gegenüberstellung von Ziel (bleibt erhalten) und Quelle (wird aufgelöst) mit Rollentausch-Funktion (`⇄`).
  2. Selektive Übernahme via Radio-Pills für Vorname, Nachname, Geschlecht, Geburtsdatum/-ort, Sterbedatum/-ort.
  3. Konfigurierbare Eltern-Übernahme (`target`, `source`, `none`) und Auflösung doppelter Ehepartner (`merge` vs. `keep_separate`).
  4. Checklisten-Auswahl zu übernehmender Ereignisse (`events`) und automatische Generierung einer Revisionsnotiz zur Dokumentation der Quell-ID und verworfener Werte.
  5. Atomare Transaktion mit automatischer `.bak`-Datenbanksicherung und Neuberechnung der Henry-Codes.
- **Technische Spezifikation:** Siehe [SPEC-DAT-007 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dat-007---req-dat-007)

#### REQ-DAT-008: Mehrsprachige Datums-Normalisierung & Konfigurierbare Formatierung
- **Titel & Kurzbeschreibung:** Tolerante Erfassung und mehrsprachiges Parsing von Datumsangaben im Frontend und Backend, kanonische Speicherung im GEDCOM-5.5.1-Format sowie benutzerdefinierte Anzeigeformatierung.
- **Fachlicher Zweck / Business Value:** Verhindert inkonsistente Datumsstrings bei internationaler Nutzung, stellt volle GEDCOM-Konformität bei Import/Export sicher und erlaubt jedem Anwender sein bevorzugtes Datumsformat.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Eingaben in Datumsfeldern (`DateInput.vue`) akzeptieren lokalisierte Monatsnamen (DE, EN, FR, PT), numerische Formate (`DD.MM.YYYY`, `YYYY-MM-DD`, `DD/MM/YYYY`, `MM/DD/YYYY`) sowie GEDCOM-Qualifier (`ABT`, `CAL`, `EST`, `BEF`, `AFT`, `BET ... AND ...`, `FROM ... TO ...`, `INT`, Phrasen in Klammern).
  2. Beim Verlassen des Eingabefelds sowie bei GEDCOM-Import/-Export und Datenbank-Speicherung werden gültige Datumsausdrücke in das kanonische GEDCOM-Format (englische 3-Buchstaben-Monate in Großbuchstaben, z. B. `14 NOV 2026`) normalisiert (`gedcom_date.rs`, `useDateFormat.ts`).
  3. In den Einstellungen kann der Anwender zwischen automatischer Sprachanpassung (`locale`) und expliziten Formaten (`dd.mm.yyyy`, `yyyy-mm-dd`, `dd/mm/yyyy`, `mm/dd/yyyy`, `dd_mmm_yyyy`, `gedcom`) wählen.
- **Technische Spezifikation:** Siehe [SPEC-DAT-008 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dat-008---req-dat-008)

---

### 2.3 Genealogische Berechnungen & Algorithmen (ALG)

#### REQ-ALG-001: Multi-Probanden-Verwaltung (Multi-Root) & Zentrale Stämme
- **Titel & Kurzbeschreibung:** Parallele Definition mehrerer Stammahnen (Probanden) mit individuellen Start-Codes und Metadaten sowie zentrale Verwaltung benannter, hierarchischer **Stämme & Substämme** (`lineage_branches`).
- **Fachlicher Zweck / Business Value:** Ermöglicht die zeitgleiche Auswertung verschiedener Familienzweige innerhalb eines Stammbaums sowie eine einheitliche fachliche Benennung, Farbkodierung und Kürzelvergabe von Stämmen quer durch alle Ansichten und Exporte.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Beliebig viele Personen können als Stammahn in `root_ancestors` deklariert werden; jeder Stammahn besitzt Startkürzel (`starting_code`) sowie optionale Hauptstamm-Metadaten (`name`, `short_code`, `color`, `notes`).
  2. Pro Stammahn können beliebig viele benannte Stämme/Substämme in `lineage_branches` (`root_person_id`, `anchor_person_id`, `name`, `short_code`, `color`, `notes`) gepflegt werden; eindeutiger Schlüssel pro Stammahn und Ankerperson (`UNIQUE(root_person_id, anchor_person_id)`).
  3. Hierarchie- und Abstammungsauflösung erfolgen zentral über `resolveLineageBranchIndex` (`src/domain/lineage/branchHierarchy.ts`) gemäß aktiver Linienführung (`patrilinear` / `matrilinear` / `oldest_branch`), inklusive Vererbung der Stammzugehörigkeit auf direkte Nachkommen bis zu einem tieferen Substamm.
  4. Die Benutzeroberfläche stellt Probanden als Umschalt-Tabs in der oberen Navigationsleiste dar und kaskadiert Personen-Umbenennungen, -Merges und -Löschungen konsistent auf `root_ancestors` und `lineage_branches`.
- **Technische Spezifikation:** Siehe [SPEC-ALG-001 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-alg-001---req-alg-001)

#### REQ-ALG-002: Chronologische & Patrilineare/Matrilineare Henry-Code-Berechnung
- **Titel & Kurzbeschreibung:** Automatische Vergabe von Henry-Codes entlang der Abstammungslinie mit Zyklenvermeidung und chronologischer Geschwistersortierung.
- **Fachlicher Zweck / Business Value:** Standardisierte genealogische Ordnung zur eindeutigen hierarchischen Kennzeichnung jeder Person im Verhältnis zum Stammahn.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Standardmäßig patrilineare Vererbung über den Vater (`husband_id`).
  2. Befindet sich der Vater nicht im Stammbaum oder ist der Proband weiblich, erfolgt matrilinearer Fallback über die Mutter (`wife_id`).
  3. Geschwister innerhalb einer Familie werden chronologisch nach ihrem Geburtsdatum (Jahr, Monat, Tag) sortiert, bevor der Code-Suffix vergeben wird.
  4. Code-Suffixe: Kinder 1–9 erhalten `1`–`9`, Kind 10 erhält `A`, Kind 11 `B` bis Kind 20 `K`; ab 21 `X<Nr>`.
  5. Bereits besuchte Personen werden nicht erneut traversiert (strikter Zyklenschutz).
- **Technische Spezifikation:** Siehe [SPEC-ALG-002 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-alg-002---req-alg-002)

#### REQ-ALG-003: Kürzester Verwandtschaftspfad (A*- & BFS-Graphsuche)
- **Titel & Kurzbeschreibung:** Berechnung und Visualisierung des kürzesten Verwandtschaftspfades zwischen zwei beliebigen Personen im Stammbaum.
- **Fachlicher Zweck / Business Value:** Liefert Anwendern den direkten Nachweis, wie zwei Personen miteinander verwandt oder verschwägert sind.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Graph-Traversierung über Eltern-, Kind- und optional Partnerbeziehungen.
  2. Backend: A*-Algorithmus über `petgraph` zur deterministischen Pfadberechnung.
  3. Frontend: Breitensuche mit interaktiver Klick-Navigation und farblicher Hervorhebung im Canvas-Stammbaum.
- **Technische Spezifikation:** Siehe [SPEC-ALG-003 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-alg-003---req-alg-003)

---

### 2.4 Benutzeroberfläche & Views (UI)

#### REQ-UI-001: Interaktive Datentabelle mit Sortierung & Multi-Filtern
- **Titel & Kurzbeschreibung:** Leistungsfähige Vollbild-Tabellenansicht mit globaler Schnellsuche, spaltenweiser Text- und Popover-Datumsfilterung, zentralem Stamm-Filter/-Spalte, Spaltensortierung und direkter 2-Spalten-Attributmatrix in den Einstellungen.
- **Fachlicher Zweck / Business Value:** Schnelles Auffinden, Vergleichen und Selektieren von Personen aus großen Datenbeständen (> 10.000 Einträge) bei maximaler horizontaler und vertikaler Platzersparnis.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Spalten für ID, Nachname, Vorname, Geschlecht, Geburtsdatum/-ort, Sterbedatum/-ort, Stamm (`branch`), Henry-Code und Generation in einer `100vh`-Desktop-Shell mit Sticky-Header und angepinnter Paginierungsleiste.
  2. Globale Schnellsuche (`tableQuickSearch`), optionaler Stamm-Filter (inkl. Toggle *„inkl. Unterstämme“* und Option *„Nur Vorlauf (ohne Stamm)“*) bei aktivem Stammahn sowie Sammel-Schaltfläche zum Zurücksetzen aller aktiven Filter; Datumsfilter (exakt, vor, nach) sind in kompakten Popovern im Spaltenkopf gekapselt.
  3. In den Einstellungen werden Sichtbarkeit und Reihenfolge über eine direkt sichtbare 2-Spalten-Matrix (`In Tabelle` | `In Details` | `Reihenfolge`) gesteuert.
  4. Klick auf Spaltenkopf schaltet zwischen aufsteigender, absteigender und Standard-Sortierung um (inkl. Stamm-Spalte mit Farbpunkt und Kurzcode).
- **Technische Spezifikation:** Siehe [SPEC-UI-001 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-ui-001---req-ui-001)

#### REQ-UI-002: Infinite Canvas Stammbaum-Visualisierung
- **Titel & Kurzbeschreibung:** Interaktiver grafischer Stammbaum mit stufenlosem Zoom, Panning, Stamm-Schnellsprung und Clusterung von Seitenästen.
- **Fachlicher Zweck / Business Value:** Intuitive visuelle Exploration des Stammbaums von den Ahnen bis zu den Nachkommen inklusive sofortiger Orientierung nach definierten Familienzweigen.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Zoomfaktor von 20 % bis 250 % stufenlos steuerbar via Mausrad oder Kontrollleiste.
  2. Seitenäste (Ehepartner, Eltern) können ein- und ausgeklappt werden.
  3. Schaltfläche zum Nachladen von Eltern an der Baumwurzel, Schnell-Zentrierung auf den Stammahn sowie hierarchisches Schnell-Sprungmenü (`🌿 Zu Stamm springen…`) bei definierten Stämmen.
  4. Knoten von Stamm-Ankern zeigen ein farbiges Stamm-Badge (`short_code || name` inkl. Hierarchie-Tooltip); Nachkommen innerhalb eines Stamms erhalten einen dezenten farbigen linken Akzentstreifen (`branch.color`).
- **Technische Spezifikation:** Siehe [SPEC-UI-002 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-ui-002---req-ui-002)

#### REQ-UI-003: Slide-Over Detail-Drawer & Verwandtschafts-Inspector
- **Titel & Kurzbeschreibung:** Einklappbare rechte Inspector-Seitenleiste (exklusiv in Tabellen- und Stammbaum-Ansicht) mit vollständiger Übersicht aller Attribute, Eltern, Partner, Kinder, Stamm-Verwaltung, Notizen und GEDCOM-Rohdaten.
- **Fachlicher Zweck / Business Value:** Schneller Zugriff auf den genealogischen Kontext und die direkte Stamm-Zuordnung einer selektierten Person ohne Verlassen der aktuellen Hauptansicht und ohne Platzverlust im eingeklappten Zustand (`0px` Breite).
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Wird ausschließlich in der Tabellen- und Stammbaum-Ansicht eingeblendet (nicht im Design Studio oder Export) und beansprucht eingeklappt bzw. ohne Selektion `0px` Breite.
  2. Schnellsprung (`@jump-to`) durch Klick auf Verwandte (Eltern, Partner, Kinder) sowie auf geerbte bzw. definierte Stamm-Anker im Lesemodus.
  3. Direkte Verwaltung zentraler Stämme im Detail-Drawer: Für den aktiven Stammahn kann die selektierte Person direkt als neuer Stamm/Substamm angelegt, mit Eigenname/Kürzel/Farbe/Notizen bearbeitet oder als Stamm-Definition wieder aufgehoben werden.
  4. Im Editiermodus stehen durchsuchbare Schnellauswahl-Picker (`.searchable-picker`) für Vater, Mutter, Ehepartner und Kinder sowie **ein einziger zentraler Speichern-Button** (`Alle Änderungen speichern`) im angepinnten Drawer-Footer bereit, der Lebensdaten, Eltern und Ehen atomar speichert.
  5. Anzeige strukturierter GEDCOM-Tags und Freitextnotizen.
- **Technische Spezifikation:** Siehe [SPEC-UI-003 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-ui-003---req-ui-003)

#### REQ-UI-004: Freie Schnellabfrage (Free Query Modal)
- **Titel & Kurzbeschreibung:** Tastaturbedienbares Schnell-Suchfenster zur kombinierten Suche nach Name, Vorname, Geburtsdaten und ID.
- **Fachlicher Zweck / Business Value:** Blitzschnelles Navigieren zu einer gesuchten Person im Stammbaum.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Live-Filterung während der Eingabe.
  2. Klick auf ein Suchergebnis selektiert die Person und zentriert die Visualisierung.
- **Technische Spezifikation:** Siehe [SPEC-UI-004 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-ui-004---req-ui-004)

#### REQ-UI-005: Vollständige Internationalisierung (DE / EN / FR / PT)
- **Titel & Kurzbeschreibung:** Umschaltbare Mehrsprachigkeit für Deutsch, Englisch, Französisch und Portugiesisch über alle UI-Elemente, Datumsanzeigen, Exporte und Fehlermeldungen.
- **Fachlicher Zweck / Business Value:** Zugänglichkeit für internationale Forscher und Familienmitglieder im deutschen, englischen, französischen und portugiesischen Sprachraum.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Zentrale Sprach-Registry (`src/locales/registry.ts`) mit Unterstützung für `de`, `en`, `fr` und `pt` inklusive BCP-47-Tag und LaTeX-Babel-Mapping.
  2. Umschaltung in den Einstellungen oder über den `LanguageSelector` mit sofortiger Auswirkung ohne Neuladen und Persistierung in `localStorage`.
  3. Vollständige Übersetzung aller Tabellentexte, Dialoge, Badges und Tooltips sowie automatisierte Schlüssel-Konsistenzprüfung beim Build (`npm run check:locales`).
  4. Mehrsprachiges In-App-Anwenderhandbuch (`docs/user-guide/USER_GUIDE.de.md`, `USER_GUIDE.en.md`, optional weitere Locales) mit automatischer Übernahme der `currentAppLocale` beim Öffnen, Englisch-Fallback (`en`) für nicht übersetzte Sprachen, einem nicht-persistenten Sprachumschalter im Handbuch-Fenster sowie Konsistenzprüfung beim Build (`npm run check:guide`).
- **Technische Spezifikation:** Siehe [SPEC-UI-005 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-ui-005---req-ui-005)

#### REQ-UI-006: Genealogische Statistik- & Analyse-Ansicht
- **Titel & Kurzbeschreibung:** Interaktive Auswertungs-Ansicht mit D3.js-Visualisierungen zu Demografie, Familienstrukturen, Namen & Orten sowie Datenqualität & Implex-Analyse.
- **Fachlicher Zweck / Business Value:** Liefert Familienforschern quantitative Einblicke in Lebenserwartung, Kinderzahlen, Namens-/Ortsverteilung und Datenlücken mit direktem Rücksprung zu den betroffenen Personen.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Globale Filterleiste nach Proband (`probandId`), optionalem Stamm (`branchId` inkl. *„inkl. Unterstämme“* und *„Nur Vorlauf“* bei gewähltem Stammahn), Geschlecht (`all` / `M` / `F`), Zeitraum (`yearFrom` / `yearTo`), exakten Daten (`onlyExactDates`) und Familiengruppierung (`couple` / `person`).
  2. Vier strukturierte Analyse-Tabs: **Demografie** (`DemographicsTab.vue`), **Familien** (`FamiliesTab.vue`), **Namen & Orte** (`NamesPlacesTab.vue`) und **Qualität & Struktur** (`QualityStructureTab.vue`, inkl. Implex-/Ahnenschwund-Analyse sowie **Stamm-Vergleichstabelle** nach definierten Stämmen mit direkter/gesamter Personenzahl, Vollständigkeit und durchschnittlicher Lebensspanne).
  3. Interaktive D3-Diagramme (`D3BarChart`, `D3GroupedBarChart`, `D3LineChart`) und Stamm-Vergleichszeilen mit Klick-Drilldown in eine Personenliste, aus der direkt der Detail-Drawer oder die Datentabelle geöffnet werden kann.
- **Technische Spezifikation:** Siehe [SPEC-UI-006 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-ui-006---req-ui-006)

---

### 2.5 Stammbaum Design Studio (DSG)

#### REQ-DSG-001: Automatisches hierarchisches Pedigree-Layout & Wuchsrichtung
- **Titel & Kurzbeschreibung:** Berechnung ästhetischer, kollisionsfreier Kontur-Layouts mit konfigurierbarer Wuchsrichtung (`bottom_up` / `top_down`) und Abstammungspolicy (`patrilinear` / `matrilinear` / `oldest_branch`).
- **Fachlicher Zweck / Business Value:** Erstellung druckreifer Stammbaum-Diagramme ohne mühsames manuelles Anordnen einzelner Karten.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Gruppierung von Geschwistern und Partnern in gemeinsamen horizontalen Bändern.
  2. Automatische Kontur- und Sub-Lane-Berechnung (`contourLayoutEngine.ts`) zur Vermeidung von Überlappungen bei dichten Familienzweigen.
  3. Konfigurierbare Wuchsrichtung (`bottom_up` oder `top_down`), Abstammungspolicy (`patrilinear`, `matrilinear`, `oldest_branch`) sowie anpassbare Abstände.
- **Technische Spezifikation:** Siehe [SPEC-DSG-001 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dsg-001---req-dsg-001)

#### REQ-DSG-002: Orthogonale & organische Linienführung, Track Assignment & Linienbrücken
- **Titel & Kurzbeschreibung:** Rechtwinklige (`orthogonal_bus`) oder geschwungene (`organic_bezier`) SVG-Verbindungslinien mit Track Assignment, Implex-Auflösung, Wegpunkt-Korrekturen und optionalen Linienbrücken.
- **Fachlicher Zweck / Business Value:** Klare, kreuzungsminimierte Nachverfolgbarkeit von Abstammungslinien zwischen Elterneinträgen und Kindern bzw. Gruppierungen von Kindern im Design Mode sowie im Bild-/Vektorexport.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Verbunden werden Elterneinträge mit ihren Kindern bzw. zusammenhängenden Gruppierungen von Kindern wahlweise über orthogonale Bus-Segmente (`orthogonal_bus`) oder organische Bezier-Kurven (`organic_bezier`).
  2. Bei Implex-Fällen wird gemäß der gewählten `lineagePolicy` (Standard: `patrilinear`) bzw. der expliziten `implexActiveParentId`-Regel genau ein aktiver Elternstrang geroutet.
  3. **Track Assignment:**
     - Jede horizontale Verbindung `C` definiert das gepolsterte Intervall `[min(x_start, x_end) - PADDING, max(x_start, x_end) + PADDING]`.
     - Alle Verbindungen eines Korridors werden absteigend nach ihrer horizontalen Spannweite `abs(x_start - x_end)` sortiert.
     - Greedy Track-Zuweisung verhindert horizontale Intervall-Überlappungen (**Bedingung A**) und Kreuzungen vertikaler Kind-Zuleitungen (**Bedingung B**). Manuelle Feinjustierungen werden als `EdgeWaypointRule` persistiert.
  4. Unvermeidbare Schnittpunkte zwischen horizontalen und vertikalen Segmenten werden bei aktiviertem `enableLineBridges` als Halbkreis-Bogen (`bridgeRadius`) gerendert.
- **Technische Spezifikation:** Siehe [SPEC-DSG-002 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dsg-002---req-dsg-002)

#### REQ-DSG-003: Voll konfigurierbare Personenkarten & Dichteprofile
- **Titel & Kurzbeschreibung:** Detaillierte Gestaltung von Kartenbreite, Dichteprofilen (`detail`, `standard`, `compact_years`, `narrow`), Typografie, Rahmenfarben, Schatten und angezeigten Datenfeldern.
- **Fachlicher Zweck / Business Value:** Anpassung des visuellen Erscheinungsbildes mit sofortiger Live-Vorschau am echten Schaubild, ohne die Arbeitsfläche des Design Studios zu überfrachten.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Farben für männliche, weibliche und neutrale Personen getrennt konfigurierbar; Auswahl aus vier vorkonfigurierten Dichteprofilen (`detail`, `standard`, `compact_years`, `narrow`).
  2. Optionale Einblendung von Geburts-/Sterbedatum, Lebensspanne, Henry-Code und Generation direkt über das Studio-Panel mit unmittelbarer Live-Vorschau auf der Canvas.
  3. Alle kontextabhängigen Karten- und Gruppenaktionen sind an einem einzigen schwebenden HUD über der selektierten Karte/Gruppe gebündelt.
- **Technische Spezifikation:** Siehe [SPEC-DSG-003 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dsg-003---req-dsg-003)

#### REQ-DSG-004: Hintergrundgestaltung & Medien-Asset-Persistierung
- **Titel & Kurzbeschreibung:** Hinterlegen von Farben, Verläufen oder Wappen/Kartenbildern mit Deckkraft- und Skalierungsregelung sowie dedizierter Medien-Verwaltung.
- **Fachlicher Zweck / Business Value:** Hochwertige optische Untermalung für Familienfeste und Chroniken ohne Duplizierung großer Bilddateien.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Import lokaler Bilddateien (PNG, JPG, SVG).
  2. Dauerhafte, deduplizierte Speicherung der Bilddaten in der SQLite-Tabelle `media_assets` mit Referenzierung über `bg_asset_id` am Design-Dokument.
  3. Frei justierbare Deckkraft (Opacity), Skalierung und Positionierung.
- **Technische Spezifikation:** Siehe [SPEC-DSG-004 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dsg-004---req-dsg-004)

#### REQ-DSG-005: Dokumenten-Persistenz (v2), Dateiverwaltung & Undo/Redo-Verlauf
- **Titel & Kurzbeschreibung:** Speichern beliebig vieler strukturierter Design-Dokumente (`design_documents` mit Regel-Tabellen) pro Proband in SQLite, Anlegen neuer Designs, Öffnen/Exportieren externer JSON-Dateien sowie lückenlose Rückgängig-Funktion.
- **Fachlicher Zweck / Business Value:** Sicheres Experimentieren mit visuellen Anordnungen ohne Datenverlust, strukturierte Regelverwaltung und nahtloser Austausch.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Speichern und Laden strukturierter Design-Dokumente in `design_documents` inklusive `design_person_rules`, `design_group_rules`, `design_subtree_mounts` und `design_edge_waypoints` (mit Legacy-Kompatibilität zu `design_layouts`).
  2. Möglichkeit zum Anlegen eines neuen Entwurfs ("Neues Design") mit freier Stammahnen-Auswahl und Warnhinweis bei ungespeicherten Änderungen.
  3. Beim Umschalten auf einen anderen Stammahnen werden ausschließlich Dokumente dieses spezifischen Stammahnen geladen bzw. ein initialer Zustand erzeugt.
  4. Direktes Öffnen und Exportieren externer Design-Dateien (`.json`) über den nativen Dateidialog (`read_design_file`, `save_design_file`).
  5. Undo/Redo-Stack im `useDesignStudioStore` für Regel-, Verschiebungs- und Stilanpassungen.
- **Technische Spezifikation:** Siehe [SPEC-DSG-005 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dsg-005---req-dsg-005)

#### REQ-DSG-006: Hierarchische Stamm- und Zweig-Layouts (Subtree Composition)
- **Titel & Kurzbeschreibung:** Modulares, getrenntes Gestalten und Speichern von Nachkommenzweigen (`document_kind = 'subtree'`) sowie dynamische Einbettung im übergeordneten Master-Stammbaum als `inline`- oder `capsule`-Darstellung.
- **Fachlicher Zweck / Business Value:** Ermöglicht die dezentrale oder schrittweise Bearbeitung großer Stammbäume, indem komplexe Familienzweige isoliert entworfen und im Gesamtbaum konsistent wiederverwendet werden können.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. **Zweig-Layouts (Subtree):** Ein Teilstamm zu einem beliebigen Nachkommen kann als eigenständiges Subtree-Design (`document_kind = 'subtree'`) mit eigenem Wurzelanker (`anchor_person_id`), individuellem Layout und lokalem Hintergrundbild separat gespeichert und verwaltet werden.
  2. **Verknüpfung im Master-Layout:** Über `design_subtree_mounts` kann einer Person mit Nachkommen ein gespeichertes Zweig-Layout wahlweise im Modus `inline` (direkt eingebettet) oder `capsule` (kompakte Kapsel) zugeordnet werden.
  3. **Dynamische Einbettung & Outward Push:** Die Szene berechnet (`sceneGraphBuilder.ts`, `contourLayoutEngine.ts`) die Geometrie des eingebetteten Zweigs und verdrängt Nachbarzweige kollisionsfrei nach außen.
  4. **Lokale Wappen/Hintergründe:** Etwaige im Teilstamm hinterlegte Hintergrundbilder (`bg_asset_id`) werden am Zweiganker auf der Canvas gerendert.
  5. **Schreibschutz im Master (Isolation):** Eingebettete Zweig-Karten sind im Master-Layout schreibgeschützt; ein Klick auf „Zweig bearbeiten“ wechselt nahtlos in das Subtree-Dokument.
  6. **Bidirektionale Anbindung an zentrale Stämme (`lineage_branches`):** Definierte Stämme können im Bereich *„🌿 Stämme“* einzeln per 1-Klick oder gesammelt als Subtree-Dokument (unter Übernahme des Stammnamens) ausgelagert werden; umgekehrt lassen sich noch nicht registrierte Subtree-Anker als zentraler Stamm speichern. Das Lösen eines `subtreeMounts` entfernt nur die Layout-Verknüpfung, erhält aber die zentrale Stamm-Definition. Karten von Stamm-Ankern und Stamm-Nachkommen zeigen dezente Farbakzente.
- **Technische Spezifikation:** Siehe [SPEC-DSG-006 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dsg-006---req-dsg-006)

#### REQ-DSG-007: Verschlüsselter Projekt-Export & -Import (.lgproj)
- **Titel & Kurzbeschreibung:** Passwortgeschützter Export und Import vollständiger Design-Projektbündel (Master-Dokument, verknüpfte Subtree-Dokumente, eingebettete Medien-Assets und Personendaten-Referenzen) als verschlüsselte `.lgproj`-Datei.
- **Fachlicher Zweck / Business Value:** Ermöglicht den sicheren Austausch kompletter, gestalteter Stammbaum-Projekte inklusive Wappen/Bildern über unsichere Kanäle (E-Mail, Cloud).
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Der Anwender vergibt beim Export ein Passwort; die Nutzdaten werden mit **AES-256-GCM** verschlüsselt, wobei der Schlüssel per **PBKDF2-HMAC-SHA256** (100.000 Iterationen) und zufälligem Salt abgeleitet wird.
  2. Die Binärdatei beginnt mit dem Magic-Header `LGPROJ01` und enthält Salt, Nonce und Chiffretext.
  3. Beim Import (`import_encrypted_project`) wird das Passwort abgefragt, die Entschlüsselung verifiziert und das Design-Bundle (inklusive Medien-Assets) atomar in die Datenbank des aktiven Stammbaums übernommen.
- **Technische Spezifikation:** Siehe [SPEC-DSG-007 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-dsg-007---req-dsg-007)

---

### 2.6 Import & Differentieller Datenabgleich (IMP)

#### REQ-IMP-001: Atomarer GEDCOM-Vollimport (5.5 / 5.5.1)
- **Titel & Kurzbeschreibung:** Robuster Import ganzer GEDCOM-Dateien mit transaktionalem Ersetzen des Stammbaums.
- **Fachlicher Zweck / Business Value:** Schnelle Migration bestehender Stammbäume aus Drittsoftware (z. B. Ahnenblatt, Ancestry, FamilySearch).
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Unterstützung von GEDCOM 5.5 und 5.5.1 (Level-Tags `INDI`, `FAM`, `CHIL`, `FAMC`, `FAMS`, `MARR`, `DIV`).
  2. Vor dem Import werden Altdaten des aktiven Stammbaums atomar in einer Transaktion bereinigt.
  3. Vollständige Extraktion aller Ereignisse und Rohdaten in das `json_data`-Feld.
- **Technische Spezifikation:** Siehe [SPEC-IMP-001 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-imp-001---req-imp-001)

#### REQ-IMP-002: Intelligentes GEDCOM-Staging & Matching
- **Titel & Kurzbeschreibung:** Vorab-Analyse einer GEDCOM-Datei gegen den bestehenden Datenbestand ohne sofortiges Schreiben.
- **Fachlicher Zweck / Business Value:** Erkennung von Dubletten und Veränderungen vor dem finalen Zusammenführen.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Berechnung eines Konfidenz-Scores basierend auf XREF-Gleichheit, Namensähnlichkeit und Übereinstimmung von Geburts-/Sterbedaten.
  2. Klassifikation der Personen in "Zugeordnet" (Mapped) und "Neue Personen".
- **Technische Spezifikation:** Siehe [SPEC-IMP-002 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-imp-002---req-imp-002)

#### REQ-IMP-003: Differentieller 3-Wege-Merge mit Konfliktlösung
- **Titel & Kurzbeschreibung:** Feldweises Vergleichen und interaktives Auswählen von Übernahme-Werten (Datenbank vs. Importdatei).
- **Fachlicher Zweck / Business Value:** Gezielte Pflege und Ergänzung bestehender Datensätze ohne unbeabsichtigtes Überschreiben valider Forschungsergebnisse.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Visualisierung von Feldern als "Identisch", "Ergänzung" oder "Konflikt".
  2. Benutzer kann pro Feld entscheiden, ob der DB-Wert oder der Import-Wert übernommen wird.
  3. Kaskadierende Pflege von Familien- und Eltern-Kind-Verbindungen.
- **Technische Spezifikation:** Siehe [SPEC-IMP-003 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-imp-003---req-imp-003)

---

### 2.7 Multi-Format-Export & Chronik-Erstellung (EXP)

#### REQ-EXP-001: GEDCOM-Teilmengen-Export
- **Titel & Kurzbeschreibung:** Export standardkonformer GEDCOM-Dateien mit definierbarem Umfang (Gesamt, Nachkommen, Ahnen, Einzelliste).
- **Fachlicher Zweck / Business Value:** Reibungsloser Datenaustausch mit anderen Forschern unter Schutz nicht gewünschter Zweige.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Scopes: `All`, `Descendants`, `Ancestors`, `SpecificList`.
  2. Option zur Einbeziehung von Ehepartnern.
  3. Standardkonforme Kopfzeile (`HEAD`) mit aktuellem Datumsstempel und Kodierung.
- **Technische Spezifikation:** Siehe [SPEC-EXP-001 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-exp-001---req-exp-001)

#### REQ-EXP-002: Strukturierter CSV-Export
- **Titel & Kurzbeschreibung:** Tabellarischer Export mit anpassbaren Trennzeichen, optionalem UTF-8-BOM für Microsoft Excel und umschaltbarer Tabellen-/Rohtext-Vorschau.
- **Fachlicher Zweck / Business Value:** Weiterverarbeitung der Genealogiedaten in Tabellenkalkulationen und Statistikprogrammen mit direkter visueller Tabellenkontrolle vor dem Export.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Einstellbare Trennzeichen: Komma, Semikolon, Tabulator.
  2. Optionaler Byte-Order-Mark (`\u{FEFF}`) für native UTF-8-Erkennung in Excel.
  3. Vollständige Namensauflösung für Vater und Mutter statt bloßer IDs sowie Umschalter zwischen gerenderter Tabellen-Vorschau und `.csv`-Rohtext.
- **Technische Spezifikation:** Siehe [SPEC-EXP-002 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-exp-002---req-exp-002)

#### REQ-EXP-003: Autarke interaktive HTML-Chronik
- **Titel & Kurzbeschreibung:** Generierung einer eigenständigen, installationsfreien Single-File-HTML-Datei mit Suchfunktion, Stammbäumen und interaktivem Detail-Drawer.
- **Fachlicher Zweck / Business Value:** Einfaches Teilen der Forschungsergebnisse mit Verwandten ohne Software-Installation inklusive bidirektionaler Verwandtschaftsnavigation im Detail-Drawer.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Alle Stile (CSS), Skripte (JS inklusive D3-Engine) und Datenstrukturen werden in einer einzigen `.html`-Datei gebündelt. Keine externen CDN- oder Netzanfragen.
  2. Voll funktionsfähige clientseitige Volltextsuche und Stammbaum-Navigation im Browser.
  3. Der Detail-Drawer (`#sidebar`) ist sowohl mobil als auch auf dem Desktop ein- und ausklappbar und bietet klickbare Sprunglinks (`jumpToHenry`) für Eltern, Implex-Verweise und eine vollständige Kinder-Liste.
  4. Vollständige Plattformunabhängigkeit: Natives Öffnen und Ausführen ohne funktionale Einbußen lokal auf Desktop, Android- und iOS-Geräten (inklusive iOS Dateien-App/Quick Look, WhatsApp-Viewer, Offline-Dateien) sowie auf Webservern.
  5. Touch- & Viewport-Optimierung: Viewport mit `viewport-fit=cover`, Mindestgröße von 44x44px für Steuerelemente und transparente SVG-Knoten-Hitboxen (`r=22`), Dynamic Viewport Units (`100dvh`), Safe-Area-Insets (`env(safe-area-inset-*)`) und `touch-action: none` auf dem SVG-Container gegen Gestenkonflikte. Auf mobilen Bildschirmen bleibt das Suchfeld stets vollflächig sichtbar und Vorschlagslisten öffnen unbeschnitten über dem Canvas, während Werkzeug-Aktionen in einem Touch-Kontextmenü (`[☰ Menü]`) gebündelt werden.
  6. Resilientes State Management & Dateninjektion: Datenhaltung über isoliertes `<script type="application/json" id="tree-data-json">` und abgesicherter Speicher-Zugriff (`safeStorage` mit In-Memory-Fallback) zur Prävention von `SecurityError`-Abbrüchen in iOS-Sandboxes.
  7. Mehrsprachige Export-Generierung (`de`, `en`, `fr`, `pt`) über `ExportLanguageSelect.vue` und `tLocale`, inklusive umschaltbarer Desktop- und Mobile-Vorschau (Portrait/Landscape) direkt im Export-Panel (`HtmlExportPane.vue`).
  8. Optional hinterlegbare Ersteller-Informationen (Name, Kontakt/E-Mail), eingebettetes Favicon (`faviconIconLight.ts`) sowie ein optionales, direkt in die HTML-Chronik integriertes **Info- & Rückmeldeformular**, mit dem Leser Korrekturen oder Ergänzungen (Personendaten, Ehepartner, Kind oder allgemeine Hinweise) strukturiert erfassen und per E-Mail (`mailto:`) oder Zwischenablage übermitteln können.
  9. **Zentrale Stämme im HTML-Export:** Sind für den exportierten Stammahn zentrale Stämme definiert, blendet die HTML-Chronik ein interaktives **„🌿 Stämme“**-Menü (Direktsprung zum Stamm-Anker, temporärer Ast-Fokus auf einen Stamm inkl. *„Alle Stämme anzeigen“*), Farbstreifen bzw. Stamm-Badges an den SVG-Knoten (über CSS-validierte Hex-Farben) sowie die Stamm-Zuordnung im Detail-Drawer ein.
- **Technische Spezifikation:** Siehe [SPEC-EXP-003 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-exp-003---req-exp-003)

#### REQ-EXP-004: Hochauflösender Bild- & Vektorexport des Stammbaums
- **Titel & Kurzbeschreibung:** Export des visualisierten Design-Stammbaums als SVG, hochauflösendes PNG oder PDF.
- **Fachlicher Zweck / Business Value:** Erstellung von Druckvorlagen für Poster und Wandbilder.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Frei wählbarer Skalierungsfaktor (z. B. 2x, 3x) für gestochen scharfe Rastergrafiken.
  2. Vektorbasierter SVG-Export für verlustfreie Weiterverarbeitung in Vektorgrafikprogrammen.
- **Technische Spezifikation:** Siehe [SPEC-EXP-004 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-exp-004---req-exp-004)

#### REQ-EXP-005: 2+1-LaTeX-Familienbuch, AST-Masken & geschützter Buchverzeichnis-Sync
- **Titel & Kurzbeschreibung:** Modulares 2+1-LaTeX-Buchsystem (`export/lineagegraph-format.tex`, `export/stammfolge.tex`, `export/stammbaum/stamm_*.tex`), ergänzt um ein schreibgeschütztes Starter-Projekt (`main.tex`), wiedererkennbare Intro-Dateien (`texte/intros/intro_*.tex` mit `% lg-anchor:`), AST-Masken-Engine (Standard- & Expertenmodus) und persistierte Buchkonfigurationen (`latex_book_configs`).
- **Fachlicher Zweck / Business Value:** Ermöglicht fortlaufend aktualisierbare Familienbücher im professionellen Satz (`pdflatex` / `lualatex`): Generierter Code unter `export/` kann jederzeit risikofrei neu synchronisiert werden, während `main.tex` und manuell gepflegte Kapitel-Einleitungen unter `texte/intros/` dauerhaft Eigentum des Autors bleiben.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. **2+1-Buchstruktur (`export/`):**
     - `export/lineagegraph-format.tex`: Konfliktfreie `\providecommand`-Makros inklusive dokumentierter Zeilenabstands-Multiplikatoren (`\lgSepDeeperFactor`, `\lgSepSameFactor`, `\lgSepShallowerFactor`, `\lgSepMarriageFactor`), `stammEinleitung`, `\lgAfterIntroSep` und `\lgBranchHeading`.
     - `export/stammfolge.tex`: Gesamtreihenfolge der Kapitel (optionales Vorfahren-Kapitel, optionale Stamm-Übersichtstabelle, Einbinden vorhandener Intros via `\lgLoadIntroIfExists{texte/intros/...}` sowie flaches `\input{export/stammbaum/...}` ohne verschachtelte rekursive `\input`-Ketten).
     - `export/stammbaum/stamm_*.tex`: Modulare Stammdateien (`stamm_vorfahren.tex`, `stamm_hauptstamm.tex`, `stamm_<code_slug>.tex`) inklusive Generationeneinrückung, Genealogie-Symbolen und Personen-/Ortsregister (`\index` / `imakeidx`).
  2. **Intro-Dateien mit stabilem Personen-Anker (`% lg-anchor:`):** Intro-Dateien werden primär als `texte/intros/intro_<stamm-name>.tex` (Fallback: `intro_<henry>_<name>.tex`) angelegt und erhalten in der ersten Kommentarzeile `% lg-anchor: <person_id>`. Bei einer Stamm-Umbenennung findet `inspect_latex_book_directory` bestehende Intro-Dateien über diesen Anker weiter; der Umbruch nach einer Intro-Datei ist zwischen Seitenumbruch (`page_break`) und Fließübergang (`flow`) wählbar.
  3. **Datenquelle, Linienführung & Stämme-Zuschnitt:** Auswahl zwischen **Stammahn**, **Design Studio** (Übernahme von Subtree-Schnitten) oder **Andere Linie**, mit Linienführung (`patrilinear`, `matrilinear`, `oldest_branch`), definierbaren/ausschließbaren zentralen Stämmen (`lineage_branches` / `excludedBranchIds`), persistiert pro Stammahn in `latex_book_configs`.
  4. **AST-Masken-Engine (Standard- & Expertenmodus):** `latexAst.ts` unterstützt Variablen (`{stamm_kuerzel}`, `{stamm_name}`, `{eltern_hinweis}`, etc.) und `@if`-Bedingungen. Der **Standard-Modus** kompiliert typografische Schalter (u. a. `showParentHint`, `showBranchShortCode`, `introBreakStyle`) automatisch in geprüfte Masken; der **Experten-Modus** erlaubt direkte Template-Bearbeitung. Benutzervorlagen werden in `latex_export_templates` gespeichert.
  5. **Starter-Projekt & geschützter Sync:** `init_latex_starter_project` erzeugt auf Wunsch eine vollständige `main.tex` (wählbar für `pdfLaTeX` oder `LuaLaTeX`, `scrbook`/`scrartcl`/`article`, Ränder und `imakeidx`-Register), während `sync_latex_export_directory` ausschließlich unter `export/` schreibt und optional verwaiste `export/stammbaum/stamm_*.tex`-Dateien bereinigt (`pruneObsoleteFiles`). Alternativ steht der Einmal-Export (`export_latex_one_shot_bundle`) bereit.
- **Technische Spezifikation:** Siehe [SPEC-EXP-005 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-exp-005---req-exp-005)

### 2.8 Forschungsassistent & Genealogischer Lücken-Finder (RES)

#### REQ-RES-001: Regelbasierte Lückenerkennung & Heuristiken
- **Titel & Kurzbeschreibung:** Automatische Identifikation unvollständiger Ahnenlinien (fehlende Elternteile/Stammeltern), unvollständiger Lebensdaten (fehlender Sterbeeintrag bei Personen mit Geburtsjahr > 110 Jahre), fehlender Orte (Geburt/Tod) und auffälliger Geschwisterabstände (> 3,5 Jahre).
- **Fachlicher Zweck / Business Value:** Genealogen erhalten sofortigen Einblick in die dringendsten Forschungsdesiderate und Brüche ihrer Datenbank, ohne manuell Hunderte Personen durchforsten zu müssen.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Erkennung der Kategorien `MISSING_PARENTS` (beide Eltern oder Einzelelternteil fehlt), `MISSING_DEATH` (Geburtsjahr vorhanden, kein Tod, Alter > Schwellenwert), `MISSING_PLACE` (Datum vorhanden, aber Ort fehlt) und `CHILD_GAP` (Geburtsabstand zwischen zwei Kindern > Schwellenwert).
  2. Anpassbare Schwellenwerte für `max_age_years` (Standard 110) und `child_gap_years` (Standard 3,5) in den Programmeinstellungen.
  3. Flexibler Analyse-Scope: Vollständiger Stammbaum, Ahnenlinie des Probanden, Nachkommenlinie (optional gefiltert auf definierte zentrale Stämme inkl. Unterstämme oder Vorlauf) oder Einzelfigur, jeweils mit Anzeige der Stamm-Zuordnung am Personendossier.
- **Technische Spezifikation:** Siehe [SPEC-RES-001 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-res-001---req-res-001)

#### REQ-RES-002: Kontextuelle Recherche-Handlungsempfehlungen & Archiv-Links
- **Titel & Kurzbeschreibung:** Generierung methodischer Handlungsempfehlungen mit historisch-archivischem Kontext (z. B. Standesamtsgrenze ab 1874/1876 in Deutschland) und 1-Klick-Rechercheaufrufen in Online-Archiven (FamilySearch, Matricula Online, Archion, Meyers Gazetteer).
- **Fachlicher Zweck / Business Value:** Konkrete Handlungsanweisungen leiten Genealogen zielgerichtet in die richtigen Archive und sparen Zeit bei der Onlinesuche.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Jede Lücke enthält eine präzise formulierte Handlungsempfehlung (`advice`) und bei Datums-/Ortsbezug einen Archiv-Tipp (`archive_hint`).
  2. Direkte Generierung suchfertig parametrisierter Weblinks für FamilySearch, Matricula, Archion und Meyers Gazetteer.
  3. Öffnen externer Links über Tauri-Opener im Standard-Webbrowser des Benutzers.
- **Technische Spezifikation:** Siehe [SPEC-RES-002 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-res-002---req-res-002)

#### REQ-RES-003: Priorisierungs-Scoring & Persistente Aufgabenverwaltung
- **Titel & Kurzbeschreibung:** Relevanzgewichteter Prioritäts-Score (Dringend, Hoch, Mittel, Gering) mit persistentem Aufgaben-Tracking (`Offen`, `In Recherche`, `Erledigt`, `Ignoriert`) und Notizverwaltung in SQLite.
- **Fachlicher Zweck / Business Value:** Strukturierte Organisation des Forschungsfortschritts mit hybridem Erledigungsstatus (automatische Schließung bei Datenänderung und manuelle Pflege).
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Automatische Score-Ermittlung (direkte Ahnenlinie des Probanden wird höher gewichtet als Nebenlinien; vorhandene Kontextdaten erhöhen die Lösbarkeit).
  2. Status- und Notizenpersistenz in der projekteigenen SQLite-Tabelle `research_tasks` mit Kaskadierung bei Personenlöschung.
  3. Hybride Statuserkennung: Nachträglich im Stammbaum ergänzte Daten markieren die Lücke automatisch als erledigt.
  4. 1-Klick-Navigation zur Person in den Stammbaum, die Tabelle oder den Detail-Drawer.
- **Technische Spezifikation:** Siehe [SPEC-RES-003 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-res-003---req-res-003)

#### REQ-RES-004: Konfigurierbare Recherche-Portale & Personenzentriertes Forschungsdossier
- **Titel & Kurzbeschreibung:** Dynamisch konfigurierbare Liste genealogischer Medien und Portale mit Kennzeichnung von Spezialisierung und Kostenart sowie personenzentrierte Darstellung im Forschungsassistenten als kompaktes Dossier mit schlanker Lücken-Checkliste und zentraler Rechercheleiste.
- **Fachlicher Zweck / Business Value:** Reduktion kognitiver Überlastung und Redundanz bei mehreren Lücken einer Person; Vermeidung von Fehlaufrufen kostenpflichtiger Portale ohne aktives Abonnement; ganzheitliche Forschungsführung pro Person/Familienzweig.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. In den Einstellungen (`Recherche-Portale & Archive`) kann der Benutzer individuelle Portale (FamilySearch, Matricula Online, Archion, Ancestry, MyHeritage, CompGen GEDBAS, Meyers Gazetteer, Find a Grave, Geneanet) aktivieren/deaktivieren.
  2. Jedes Portal wird mit Name, Icon, Spezialisierungs-Kurzbeschreibung und Kostenart (Kostenlos, Kostenlos mit Registrierung, Kostenpflichtiges Abo, Freemium) transparent dargestellt.
  3. Im Forschungsassistenten werden Portale einmalig pro Person in einer prominenten Recherche-Leiste angezeigt, statt mehrfach redundant bei jeder Teillücke.
  4. Lücken einer Person werden als kompakte Checklistenzeilen mit 1-Klick-Statuswahl (`Offen`, `In Recherche`, `Erledigt`, `Ignoriert`), dezenten Archiv-Badges und aufklappbarem Empfehlungs-/Notiz-Akkordeon geführt.
  5. Bereitstellung eines Batch-Buttons („Alle als erledigt“) sowie eines Schnellfilters „Erledigte ausblenden“.
- **Technische Spezifikation:** Siehe [SPEC-RES-004 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-res-004---req-res-004)

#### REQ-RES-005: Erkennung und Analyse isolierter Zweige (Insel-Finder)
- **Titel & Kurzbeschreibung:** Automatische Diagnose von Zusammenhangskomponenten im Verwandtschaftsgraphen zur Identifikation isolierter Zweige, Familienfragmente und unverbundener Einzelpersonen über *n* Generationen, inklusive heuristischer Anknüpfungs-Hinweise an den Hauptstamm.
- **Fachlicher Zweck / Business Value:** In Datenbanken mit Teilimporten oder zufälligen Einzelfunden verlieren Genealogen leicht die Übersicht über unverknüpfte Personen. Das Werkzeug listet diese Inseln übersichtlich auf und schlägt konkrete Verbindungspersonen im Hauptstamm vor.
- **Akzeptanzkriterien & Geschäftsregeln:**
  1. Zwei Personen gelten als verbunden, wenn eine ungerichtete Kette aus Eltern-Kind-Beziehungen oder Ehen/Partnerschaften zwischen ihnen besteht.
  2. Die Komponente des aktiven Probanden (oder die personell größte Komponente bei fehlendem Probanden) wird automatisch als Hauptstamm klassifiziert; alle weiteren Komponenten gelten als isolierte Zweige oder Inseln.
  3. Berechnung von Metadaten pro Zweig: Personenanzahl, Generationentiefe (längster Abstammungspfad), Zeitspanne (frühestes bis spätestes Lebensjahr), Spitzenahnen (Personen ohne Eltern im Zweig), wichtigste Orte und Nachnamen.
  4. Flexibler Generationsfilter ("n Generationen") in der Benutzeroberfläche: Alle Generationen, Einzelpersonen (1 Gen.), bis zu *n* Generationen (≤ *n*), ab *n* Generationen (≥ *n*) und genau *n* Generationen (= *n*).
  5. Heuristische Anknüpfungs-Vorschläge: Automatischer Abgleich isolierter Personen mit dem Hauptstamm auf Basis von Nachnamensgleichheit, Ortsidentität und plausibler Zeitdifferenz mit Konfidenz-Scoring.
  6. 1-Klick-Aktionen zur Navigation in den Baum, die Tabelle und zur direkten Lückenanalyse des isolierten Zweiges.
- **Technische Spezifikation:** Siehe [SPEC-RES-005 in SPEC.md](file:///c:/dev/Froning/app/LineageGraph/docs/SPEC.md#spec-res-005---req-res-005)


