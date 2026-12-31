# Anwenderhandbuch: LineageGraph

**Willkommen bei LineageGraph!**  
Dieses Handbuch führt Sie Schritt für Schritt durch alle Funktionen der Anwendung. LineageGraph ist ein modernes, benutzerfreundliches Programm zur Erfassung, Visualisierung, computergestützten Auswertung und ansprechenden Veröffentlichung Ihrer Familiengeschichte.

---

<!-- TOC:START -->
## Inhaltsverzeichnis

- [Kapitel 1: Einstieg & Workspace-Verwaltung](#kapitel-1-einstieg--workspace-verwaltung)
  - [1.1 Die Programmoberfläche im Überblick](#11-die-programmoberfläche-im-überblick)
  - [1.2 Stammbäume anlegen, auswählen und wechseln](#12-stammbäume-anlegen-auswählen-und-wechseln)
  - [1.3 Stammbäume sicher entfernen](#13-stammbäume-sicher-entfernen)
  - [1.4 Arbeiten im Leerzustand](#14-arbeiten-im-leerzustand)
  - [1.5 App-Aktualisierung & Versionsprüfung](#15-app-aktualisierung--versionsprüfung)
  - [1.6 Speicherort, Netzlaufwerke, Backups & Datumsformat](#16-speicherort-netzlaufwerke-backups--datumsformat)
    - [1.6.1 Netzlaufwerke & gemeinsames Arbeiten im Netzwerk](#161-netzlaufwerke--gemeinsames-arbeiten-im-netzwerk)
- [Kapitel 2: Fachliche Module & Workflows](#kapitel-2-fachliche-module--workflows)
  - [2.1 Personen- und Familiendaten verwalten](#21-personen--und-familiendaten-verwalten)
    - [2.1.1 Neue Personen erfassen mit automatischer ID-Vergabe](#211-neue-personen-erfassen-mit-automatischer-id-vergabe)
    - [2.1.2 Tabellarische Massenbearbeitung im Editier-Modus](#212-tabellarische-massenbearbeitung-im-editier-modus)
    - [2.1.3 Elternteile zuweisen & Schutz vor Zirkelbezügen](#213-elternteile-zuweisen--schutz-vor-zirkelbezügen)
    - [2.1.4 Ehen, Partnerschaften und Scheidungen pflegen](#214-ehen-partnerschaften-und-scheidungen-pflegen)
    - [2.1.5 Kinder zuweisen und Familienverbindungen lösen](#215-kinder-zuweisen-und-familienverbindungen-lösen)
    - [2.1.6 Revisionssichere Änderungsverfolgung](#216-revisionssichere-änderungsverfolgung)
  - [2.2 Genealogische Ordnungen & Verwandtschaftsanalyse](#22-genealogische-ordnungen--verwandtschaftsanalyse)
    - [2.2.1 Stammahnen (Probanden) & zentrale Stämme / Substämme verwalten](#221-stammahnen-probanden--zentrale-stämme--substämme-verwalten)
    - [2.2.2 Das Henry-Zählsystem verstehen & berechnen](#222-das-henry-zählsystem-verstehen--berechnen)
    - [2.2.3 Kürzesten Verwandtschaftspfad zwischen zwei Personen ermitteln](#223-kürzesten-verwandtschaftspfad-zwischen-zwei-personen-ermitteln)
  - [2.3 Benutzeroberfläche & interaktive Ansichten](#23-benutzeroberfläche--interaktive-ansichten)
    - [2.3.1 Die interaktive Datentabelle nutzen](#231-die-interaktive-datentabelle-nutzen)
    - [2.3.2 Der interaktive Stammbaum-Canvas](#232-der-interaktive-stammbaum-canvas)
    - [2.3.3 Das Eintragsdetail-Panel (Inspektor)](#233-das-eintragsdetail-panel-inspektor)
    - [2.3.4 Die freie Schnellabfrage (Free Query)](#234-die-freie-schnellabfrage-free-query)
    - [2.3.5 Sprache umschalten (Deutsch / Englisch / Französisch / Portugiesisch)](#235-sprache-umschalten-deutsch--englisch--französisch--portugiesisch)
  - [2.4 Stammbaum Design Studio](#24-stammbaum-design-studio)
    - [2.4.1 Der Design-Modus & das hierarchische Schaubild](#241-der-design-modus--das-hierarchische-schaubild)
    - [2.4.2 Geschwistergruppen, Track-Routing und Leitungsbrücken](#242-geschwistergruppen-track-routing-und-leitungsbrücken)
    - [2.4.3 Individuelle Kachel- und Zeilengestaltung](#243-individuelle-kachel--und-zeilengestaltung)
    - [2.4.4 Hintergrundbilder & Familienwappen einbinden](#244-hintergrundbilder--familienwappen-einbinden)
    - [2.4.5 Design-Zustände anlegen, öffnen, speichern und teilen](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)
    - [2.4.6 Hierarchische Stamm- und Zweig-Layouts (Zweig-Designs)](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs)
    - [2.4.7 Zielzonen, Auto-Placement & Prüfungen](#247-zielzonen-auto-placement--prüfungen)
    - [2.4.8 Feinsteuerung: Wegpunkte, Ebenen, Andocken & Harmonisierung](#248-feinsteuerung-wegpunkte-ebenen-andocken--harmonisierung)
    - [2.4.9 Tafel-Composer: Mehrstamm-Wandposter & Stamm-Tafeln](#249-tafel-composer-mehrstamm-wandposter--stamm-tafeln)
  - [2.5 GEDCOM-Import & 3-Wege-Datenabgleich](#25-gedcom-import--3-wege-datenabgleich)
    - [2.5.1 GEDCOM-Dateien importieren: Neues Projekt vs. Ersetzen](#251-gedcom-dateien-importieren-neues-projekt-vs-ersetzen)
    - [2.5.2 Der intelligente Abgleich-Assistent (Staging & Erkennung)](#252-der-intelligente-abgleich-assistent-staging--erkennung)
    - [2.5.3 Differentieller 3-Wege-Merge mit Konfliktlösung](#253-differentieller-3-wege-merge-mit-konfliktlösung)
  - [2.6 Export-Center & Chronik-Erstellung](#26-export-center--chronik-erstellung)
    - [2.6.1 GEDCOM-Teilmengen exportieren](#261-gedcom-teilmengen-exportieren)
    - [2.6.2 Tabellen-Export als CSV für Excel](#262-tabellen-export-als-csv-für-excel)
    - [2.6.3 Stammbaum-Bilder exportieren (PNG / JPG / SVG)](#263-stammbaum-bilder-exportieren-png--jpg--svg)
    - [2.6.4 Druckfertige Buchchroniken mit LaTeX erzeugen](#264-druckfertige-buchchroniken-mit-latex-erzeugen)
      - [2.6.4.1 Erscheinungsbild & Textmaske (LaTeX) im Detail](#2641-erscheinungsbild--textmaske-latex-im-detail)
      - [2.6.4.2 LaTeX-Dateien (.tex) öffnen und als PDF setzen (z. B. mit MiKTeX & TeXstudio)](#2642-latex-dateien-tex-öffnen-und-als-pdf-setzen-z-b-mit-miktex--texstudio)
    - [2.6.5 Plattformübergreifendes Teilen & Mobil (iOS / Android / PWA)](#265-plattformübergreifendes-teilen--mobil-ios--android--pwa)
      - [2.6.5.1 Der Export-Vorgang Schritt für Schritt (2-Stufen-Workflow)](#2651-der-export-vorgang-schritt-für-schritt-2-stufen-workflow)
      - [2.6.5.2 Umgang mit der .lgview-Datei (iOS, Android & Desktop)](#2652-umgang-mit-der-lgview-datei-ios-android--desktop)
      - [2.6.5.3 Umgang mit dem Statischen Web-Paket (.zip) für eigenes Hosting](#2653-umgang-mit-dem-statischen-web-paket-zip-für-eigenes-hosting)
      - [2.6.5.4 Alle Funktionen im PWA-Viewer (inkl. Mein Einstieg, Verwandtschaft & QR-Scanner)](#2654-alle-funktionen-im-pwa-viewer-inkl-mein-einstieg-verwandtschaft--qr-scanner)
      - [2.6.5.5 Browser-Kiosk, Update-Tickets (.lgpatch) & Sammel-Import in den Prüfkorb](#2655-browser-kiosk-update-tickets-lgpatch--sammel-import-in-den-prüfkorb)
    - [2.6.6 Event & Drucksachen (QR-Namensschilder, Tischaufsteller, Korrekturkarten & Forschungslücken-Plakat)](#266-event--drucksachen-qr-namensschilder-tischaufsteller-korrekturkarten--forschungslücken-plakat)
  - [2.7 Forschungsassistent & Lücken-Finder](#27-forschungsassistent--lücken-finder)
    - [2.7.1 Automatische Lückenerkennung & genealogische Heuristiken](#271-automatische-lückenerkennung--genealogische-heuristiken)
    - [2.7.2 Kontextuelle Recherche-Empfehlungen & konfigurierbare Online-Archiv-Suche](#272-kontextuelle-recherche-empfehlungen--konfigurierbare-online-archiv-suche)
    - [2.7.3 Personenzentriertes Forschungsdossier, Lücken-Matrix & Batch-Aktionen](#273-personenzentriertes-forschungsdossier-lücken-matrix--batch-aktionen)
    - [2.7.4 Schwellenwerte & Recherche-Portale konfigurieren (Einstellungen)](#274-schwellenwerte--recherche-portale-konfigurieren-einstellungen)
    - [2.7.5 Erkennung und Analyse isolierter Zweige (Insel-Finder)](#275-erkennung-und-analyse-isolierter-zweige-insel-finder)
    - [2.7.6 Datenbankbereinigung & Selektiver Personen-Merge](#276-datenbankbereinigung--selektiver-personen-merge)
      - [1. Personen und Zweige sicher löschen](#1-personen-und-zweige-sicher-löschen)
      - [2. Einträge selektiv zusammenführen (Merge-Maske)](#2-einträge-selektiv-zusammenführen-merge-maske)
  - [2.8 Statistik & Genealogische Auswertungen](#28-statistik--genealogische-auswertungen)
  - [2.9 KI-Anbindung: KI-Layout, MCP-Server, Vorschlagskorb & Lokale KI](#29-ki-anbindung-ki-layout-mcp-server-vorschlagskorb--lokale-ki)
    - [2.9.1 KI-Layout-Austausch (Zero-PII) für große Stammbäume & Außenformen](#291-ki-layout-austausch-zero-pii-für-große-stammbäume--außenformen)
    - [2.9.2 Lokale KI (Ollama) einrichten](#292-lokale-ki-ollama-einrichten)
    - [2.9.3 MCP-Server, Client-Profile & Werkzeuge](#293-mcp-server-client-profile--werkzeuge)
    - [2.9.4 Datenschutz-Stufen (Tier 0 bis Tier 3)](#294-datenschutz-stufen-tier-0-bis-tier-3)
    - [2.9.5 KI-Vorschlagskorb (Human-in-the-Loop)](#295-ki-vorschlagskorb-human-in-the-loop)
    - [2.9.6 Zugriffsprotokoll (Audit-Log) & Not-Aus](#296-zugriffsprotokoll-audit-log--not-aus)
- [Kapitel 3: Praktische Tipps, Fehlersicherheiten & Best Practices](#kapitel-3-praktische-tipps-fehlersicherheiten--best-practices)
  - [3.1 Das zweistufige Sicherheitskonzept gegen Datenverlust](#31-das-zweistufige-sicherheitskonzept-gegen-datenverlust)
  - [3.2 Warum der Schutz vor Verwandtschaftsschleifen unverzichtbar ist](#32-warum-der-schutz-vor-verwandtschaftsschleifen-unverzichtbar-ist)
  - [3.3 Der sichere Umgang mit Personenabgleichen beim Merge](#33-der-sichere-umgang-mit-personenabgleichen-beim-merge)
  - [3.4 Empfohlene Arbeitsabläufe für die Familienforschung](#34-empfohlene-arbeitsabläufe-für-die-familienforschung)
  - [3.5 Tastaturkürzel-Referenz](#35-tastaturkürzel-referenz)
- [Kapitel 4: Praxis-Workflows (End-to-End-Arbeitsabläufe)](#kapitel-4-praxis-workflows-end-to-end-arbeitsabläufe)
  - [4.1 Datenbereinigung nach einem GEDCOM-Import](#41-datenbereinigung-nach-einem-gedcom-import)
  - [4.2 Modularer Aufbau eines mehrbändigen Familienbuchs](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs)
  - [4.3 Gemeinsame Forschung im Netzwerk](#43-gemeinsame-forschung-im-netzwerk)
  - [4.4 Vom Datenbestand zum Wandposter](#44-vom-datenbestand-zum-wandposter)
  - [4.5 KI-gestütztes Layout großer Stammbäume (Zero-PII)](#45-ki-gestütztes-layout-großer-stammbäume-zero-pii)
  - [4.6 KI-Assistenz über den MCP-Server mit Vorschlagskorb](#46-ki-assistenz-über-den-mcp-server-mit-vorschlagskorb)
- [Anhang: Glossar genealogischer & technischer Fachbegriffe](#anhang-glossar-genealogischer--technischer-fachbegriffe)
  - [A.1 Genealogische Kernbegriffe](#a1-genealogische-kernbegriffe)
  - [A.2 Verwandtschaftsanalyse & Berechnungen](#a2-verwandtschaftsanalyse--berechnungen)
  - [A.3 Datenintegrität, Abgleich & Forschung](#a3-datenintegrität-abgleich--forschung)
  - [A.4 Darstellungs-, Export- & Archivformate](#a4-darstellungs--export---archivformate)

---
<!-- TOC:END -->

# Kapitel 1: Einstieg & Workspace-Verwaltung

## 1.1 Die Programmoberfläche im Überblick

Nach dem Start von LineageGraph öffnet sich das Hauptfenster. Die Benutzeroberfläche gliedert sich in folgende Hauptbereiche:

1. **Die Kopfzeile (Header):**
   * **Programm-Titel & Aktiver Stammbaum:** Zeigt an, welche Familiendatenbank aktuell geöffnet ist.
   * **Haupt-Modus-Schalter:** Wechselt zwischen den Hauptansichten:
     * 📋 **Tabelle:** Tabellarische Erfassung, Filterung und Sortierung aller Personen.
     * 🌳 **Stammbaum:** Interaktiver Canvas-Stammbaum mit stufenlosem Panning & Zoom.
     * 🎨 **Design Mode:** Visuelles Design-Studio zur Gestaltung druckreifer Stammbäume.
     * 📊 **Statistik:** Interaktive Diagramme zu Demografie, Familien, Namen/Orten und Datenqualität.
     * 🔍 **Forschung:** Genealogischer Lücken-Finder, Dossiers und Insel-Finder.
     * 📦 **Export:** Zentraler Hub zur Generierung von Büchern, Webseiten, Bildern und Tabellen.
   * **Probanden-Tabs:** Schnellauswahl der definierten Stammahnen zur sofortigen Neuberechnung und Anzeige der Henry-Nummerierung.
   * **Aktionsschaltflächen:** Schneller Zugriff auf *„+ Person anlegen“*, *„GEDCOM importieren“*, **„📖 Handbuch“** und die **„⚙️ Einstellungen“**.
   * **Status-Badges (bei Bedarf):** Läuft der lokale MCP-Server, erscheint die grüne Pille **„MCP aktiv (:Port)“** mit direktem **„Stopp“** ([Abschnitt 2.9.3](#293-mcp-server-client-profile--werkzeuge)). Liegen ungeprüfte KI-Entwürfe vor, zeigt das Badge **„KI-Vorschlagskorb (n)“** den direkten Einstieg ([Abschnitt 2.9.5](#295-ki-vorschlagskorb-human-in-the-loop)).
   * **Reiter der Einstellungen:** Die **„⚙️ Einstellungen“** gliedern sich in **Allgemein**, **Stammbäume** (inkl. *„Stammahnen & Stämme“*), **Speicherort & Daten**, **Tabellarische Ansicht**, **Stammbaum Ansicht**, **Forschungsassistent**, **Lokale KI**, **MCP-Server** und **Über LineageGraph**.

2. **Der zentrale Arbeitsbereich:**
   * Zeigt je nach gewähltem Modus die Tabelle, den interaktiven Canvas-Baum, das Design Studio oder das Export-Center.

3. **Das Detail-Panel (Slide-Over Drawer):**
   * Rechts einblendbare Leiste, die zu jeder selektierten Person alle Lebensdaten, Eltern, Geschwister, Partner, Kinder, Notizen und historischen GEDCOM-Rohdaten übersichtlich zusammenfasst.

---

## 1.2 Stammbäume anlegen, auswählen und wechseln

### Was macht die Funktion?
Sie können beliebig viele voneinander unabhängige Stammbäume (z. B. für verschiedene Familienzweige oder getrennte Forschungsprojekte) auf Ihrem Computer verwalten. Jeder Stammbaum wird isoliert gespeichert, sodass Sie ohne Vermischungsgefahr zwischen verschiedenen Beständen hin- und herwechseln können.

### Wie bediene ich sie?
1. Klicken Sie in der Kopfzeile rechts auf das Zahnrad-Symbol **„⚙️ Einstellungen“**.
2. Wählen Sie den Reiter **„Allgemein“** und blicken Sie auf den Bereich **„Stammbaum-Verwaltung“**.
3. **Stammbaum wechseln:** Klicken Sie im Dropdown-Menü *„Aktiver Stammbaum“* auf den gewünschten Namen. Die Anwendung lädt die Daten sofort ohne Programmneustart.
4. **Neuen Stammbaum erstellen:**
   * Geben Sie im Textfeld *„Neuer Stammbaum“* den gewünschten Namen ein (z. B. `Familie_Mueller`).
   * Klicken Sie auf **„Erstellen“**.
   * Der neue, leere Stammbaum wird angelegt und sofort als aktives Projekt ausgewählt.

### Was ist das Ergebnis?
Das Hauptfenster aktualisiert sich sofort. Alle Tabellen, Diagramme und Detailansichten zeigen ausschließlich die Personen des neu ausgewählten Stammbaums. Die Auswahl wird zudem automatisch gespeichert, sodass beim nächsten Programmstart direkt derselbe Stammbaum wieder geöffnet wird.

---

## 1.3 Stammbäume sicher entfernen

### Was macht die Funktion?
Entfernt einen nicht mehr benötigten Stammbaum restlos von Ihrer Festplatte. Um versehentliche Löschungen zuverlässig auszuschließen, ist der Vorgang durch eine strenge Sicherheitsprüfung geschützt.

### Wie bediene ich sie?
1. Öffnen Sie die **„⚙️ Einstellungen“** und wählen Sie im Bereich *„Stammbaum-Verwaltung“* den zu löschenden Stammbaum aus.
2. Klicken Sie auf die rote Schaltfläche **„Stammbaum entfernen“**.
3. **Sicherheitsstufe 1:** Es öffnet sich ein hervorgehobenes Dialogfenster mit der Frage:  
   *„Soll der ausgewählte Stammbaum «Name» entfernt werden?“*  
   *Hinweis:* Die Schaltfläche **„Abbrechen“** ist farblich hervorgehoben und automatisch vorselektiert.
4. Klicken Sie bewusst auf **„Bestätigen“**.
5. **Sicherheitsstufe 2:** Eine zweite Abfrage warnt:  
   *„Der ausgewählte Stammbaum «Name» wird endgültig entfernt.“*
6. Erst nach erneutem Klick auf **„Bestätigen“** wird der Baum endgültig gelöscht.

### Was ist das Ergebnis?
Alle zu diesem Stammbaum gehörenden Dateien werden rückstandsfrei gelöscht. Andere Stammbäume bleiben vollkommen unberührt. Die Anwendung wechselt automatisch zum nächsten verfügbaren Stammbaum.

---

## 1.4 Arbeiten im Leerzustand

### Was macht die Funktion?
Haben Sie alle Stammbäume gelöscht oder starten die Anwendung zum ersten Mal, führt Sie LineageGraph in einen sauberen Leerzustand. Dadurch werden Programmabstürze verhindert und Sie werden intuitiv zur Neuanlage geführt.

### Wie bediene ich sie?
* Im Leerzustand zeigt die Anwendung den Hinweis: *„Kein aktiver Stammbaum vorhanden. Bitte legen Sie einen neuen Stammbaum an oder importieren Sie eine GEDCOM-Datei.“*
* Die Schaltfläche *„Stammbaum entfernen“* wird automatisch ausgeblendet.
* Sobald Sie oben auf **„GEDCOM-Datei importieren“** klicken oder in den Einstellungen einen Namen eingeben, wird Ihr erstes Projekt erzeugt.

### Was ist das Ergebnis?
Sie erhalten ein sauberes, frisches Projekt ohne alte Restdaten.

---

## 1.5 App-Aktualisierung & Versionsprüfung

### Was macht die Funktion?
Hält LineageGraph stets auf dem neuesten Stand. Bei jedem Start prüft die Anwendung automatisch, ob eine Internetverbindung besteht und ob eine neuere Version verfügbar ist. Zusätzlich können Sie in den Einstellungen jederzeit manuell nach Updates suchen. Aktualisierungen werden niemals ungefragt installiert – Sie behalten jederzeit die volle Kontrolle.

### Wie bediene ich sie?
1. **Automatischer Check beim App-Start:**
   * Beim Start prüft die App im Hintergrund, ob das Internet erreichbar ist.
   * Ist keine Verbindung vorhanden, arbeitet die App ganz normal und ungestört weiter (keine störenden Fehlermeldungen).
   * Ist das Internet erreichbar und liegt eine neue Version vor, erscheint automatisch das Bestätigungsfenster **„Neue Version verfügbar“**.
2. **Manuelle Prüfung in den Einstellungen:**
   * Klicken Sie in der Kopfzeile auf **„⚙️ Einstellungen“**.
   * Ganz unten in der linken Navigationsleiste finden Sie den eigenen Bereich **„ℹ️ Über LineageGraph“**.
   * Dort werden Ihnen das offizielle App-Logo (mit markantem Anthrazit-Hintergrund, `icon_dark.png`), der Entwickler samt Kontaktadresse in einer zusammengeführten Kachel (David Whitney, `lineagegraph@gmail.com`), der Technologie-Stack, die proprietäre Lizenz (`license.txt`), die 100% lokale Speicherung sowie Ihre installierte Versionsnummer (z. B. `v0.3.0`) übersichtlich präsentiert. Über **„Drittanbieter-Lizenzen“** können Sie zudem alle Hinweise zu verwendeten Open-Source-Bibliotheken einsehen. Über Schnellzugriff-Schaltflächen rufen Sie direkt das Anwenderhandbuch (`📖 Anwenderhandbuch (USER_GUIDE.md)`), das GitHub-Repository oder den Issue-Tracker im Browser auf. Zudem befindet sich in der oberen Menüleiste neben den Einstellungen eine direkte Schaltfläche **„📖 Handbuch“**. Ein Klick auf die E-Mail-Adresse öffnet direkt Ihr Standard-Mailprogramm.
   * Klicken Sie auf die Schaltfläche **„🔍 Auf Updates prüfen“**.
3. **Bestätigungsdialog:**
   * Wenn eine Aktualisierung verfügbar ist, zeigt Ihnen der Dialog die neue Versionsnummer und die Versionshinweise (Changelog) an.
   * Klicken Sie auf **„Später erinnern“**, wenn Sie die Aktualisierung verschieben möchten.
   * Klicken Sie auf **„Jetzt aktualisieren“**, um den Download und die Installation zu starten.

### Was ist das Ergebnis?
Nach Bestätigung lädt LineageGraph das Update mit Fortschrittsbalken herunter. Der Windows-Installer übernimmt die Aktualisierung und startet die Anwendung anschließend auf Wunsch mit der neuen Version neu. Beim ersten Start nach einem Versionssprung informiert Sie ein **„Neu in v...“**-Dialog über die wichtigsten Neuerungen. Ihre Stammbäume und Einstellungen bleiben dabei vollständig erhalten.

---

## 1.6 Speicherort, Netzlaufwerke, Backups & Datumsformat

### Was macht die Funktion?
Ermöglicht es Ihnen, den Speicherordner Ihrer Stammbaum-Datenbanken (`.db`) frei zu wählen – lokal, auf einem verbundenen Netzlaufwerk oder direkt auf einem UNC-Netzwerkpfad –, gemeinsame Zugriffe mehrerer Personen im Netzwerk zu koordinieren, gezielte Sicherungskopien (Backups) anzulegen bzw. wiederherzustellen und das gewünschte Datumsformat festzulegen.

### Wie bediene ich sie?
1. **Speicherort wechseln:** Öffnen Sie **„⚙️ Einstellungen“** -> Reiter **„Speicherort & Daten“**. Geben Sie einen neuen Pfad ein oder wählen Sie über **„Durchsuchen...“** einen Ordner aus. LineageGraph prüft vorab automatisch Erreichbarkeit, Schreibrechte, bereits vorhandene Stammbäume sowie ob es sich um ein Netzlaufwerk handelt.
2. **Übertragungsmodus wählen:**
   * **Daten verschieben (Empfohlen):** Verschiebt alle Stammbäume vom bisherigen in das neue Verzeichnis (nur möglich, solange keine weiteren Instanzen im bisherigen Ordner aktiv sind).
   * **Daten kopieren:** Kopiert alle Stammbäume in das neue Verzeichnis; die Originale bleiben am bisherigen Ort erhalten.
   * **Nur Verzeichnis wechseln:** Verschiebt keine Dateien, sondern öffnet direkt die im Zielordner vorhandenen Stammbäume.
   * Optional können Sie *„Bestehende gleichnamige Stammbäume im Zielverzeichnis überschreiben“* aktivieren.
3. **Backups verwalten:** Im Reiter **„Stammbäume“** bzw. **„Speicherort & Daten“** können Sie jederzeit ein manuelles Backup des aktiven Stammbaums anlegen, frühere Sicherungen wiederherstellen, nicht mehr benötigte Snapshots löschen oder mit **„Alle Datenbanken sichern“** sämtliche Stammbäume gesammelt in einen Zielordner exportieren. Vor jeder Wiederherstellung legt LineageGraph zusätzlich automatisch eine Sicherheitskopie des aktuellen Stands an (Bezeichnung **„Vor Restore“**), sodass auch eine versehentliche Wiederherstellung rückgängig gemacht werden kann.
4. **Datumsformat einstellen:** Im Reiter **„Allgemein“** wählen Sie unter *„Datumsformat“* zwischen automatischer Anpassung an die Programmsprache oder festen Formaten (`TT.MM.JJJJ`, `JJJJ-MM-TT`, `TT/MM/JJJJ`, `MM/TT/JJJJ`, `TT MMM JJJJ`, `GEDCOM`).
5. **Standard-Startansicht festlegen:** Im Reiter **„Allgemein“** bestimmen Sie im Bereich **„Standard-Startansicht“** über das Auswahlfeld **„Ansicht beim Start“**, welche Hauptansicht (**Tabelle**, **Stammbaum**, **Design Mode** oder **Forschung**) LineageGraph nach dem Programmstart automatisch öffnet. Mit **„Zuletzt verwendete Ansicht“** startet die Anwendung dort, wo Sie zuletzt gearbeitet haben.

> [!WARNING] Wann legt LineageGraph automatisch eine Sicherung an – und wann nicht?
> Automatische Sicherheitskopien entstehen nur vor dem **Löschen von Personen oder Zweigen**, vor dem **Zusammenführen einzelner Personen** ([Abschnitt 2.7.6](#276-datenbankbereinigung--selektiver-personen-merge)) und vor dem **Wiederherstellen** einer Sicherung. In der Backup-Liste sind sie mit **„Vor Löschung“**, **„Vor Merge“** bzw. **„Vor Restore“** gekennzeichnet; selbst angelegte Sicherungen tragen die Bezeichnung **„Manuell“**.
> **Keine** automatische Sicherung erfolgt dagegen vor dem **GEDCOM-Import im Modus „Aktiven Stammbaum komplett ersetzen“** ([Abschnitt 2.5.1](#251-gedcom-dateien-importieren-neues-projekt-vs-ersetzen)) und vor dem **3-Wege-Merge** ([Abschnitt 2.5.3](#253-differentieller-3-wege-merge-mit-konfliktlösung)). Legen Sie vor beiden Vorgängen zuerst mit **„Backup jetzt erstellen“** eine manuelle Sicherung an.

### Was ist das Ergebnis?
Ihre Familiendaten liegen sicher am gewünschten Speicherort. Über **„Ordner öffnen“** gelangen Sie jederzeit direkt in das aktive Verzeichnis, und über **„Auf Standard (LocalAppData) zurücksetzen“** kehren Sie bei Bedarf wieder zur lokalen Standardspeicherung zurück.

### 1.6.1 Netzlaufwerke & gemeinsames Arbeiten im Netzwerk

#### Was macht die Funktion?
Ermöglicht das Ablegen und gemeinsame Pflegen Ihrer Stammbäume auf einem NAS, Dateiserver oder einem verbundenen Windows-Netzlaufwerk, sodass mehrere Familienmitglieder von verschiedenen PCs auf denselben Datenbestand zugreifen können.

#### Wie bediene ich sie?
1. **Netzlaufwerk oder UNC-Pfad einbinden:**
   * Öffnen Sie **„⚙️ Einstellungen“** -> **„Speicherort & Daten“** und geben Sie entweder ein verbundenes Netzlaufwerk (z. B. `Z:\Ahnenforschung`) oder direkt einen UNC-Pfad (z. B. `\\Server\Freigabe\LineageGraph`) an.
   * **Erster Rechner (Daten bereitstellen):** Wählen Sie *„Daten verschieben“* oder *„Daten kopieren“*, um Ihre bestehenden Stammbäume auf die Netzwerkfreigabe zu übertragen.
   * **Jeder weitere Rechner (anbinden):** Wählen Sie denselben Netzwerkpfad und nutzen Sie den Modus **„Nur Verzeichnis wechseln“**, damit die dort liegenden Stammbäume direkt geladen werden, ohne etwas zu überschreiben.
2. **Anzeigenamen für Mehrbenutzer-Sync festlegen:**
   * Hinterlegen Sie im selben Einstellungsbereich unter *„Anzeigename für Mehrbenutzer-Sync“* einen aussagekräftigen Namen (z. B. `David (Laptop)`). Bleibt das Feld leer, verwendet LineageGraph automatisch den Gerätenamen (Hostname) Ihres Rechners.
3. **Parallele Aktivitäten & Konflikte im Blick behalten:**
   * Sobald weitere Nutzer auf denselben Speicherort zugreifen, erscheint das Hinweis-Badge **„Parallel aktiv“** mit einer Übersicht der aktiven Instanzen und deren aktueller Tätigkeit (z. B. *„bearbeitet Personen“*, *„Design Studio: …”* oder *„Ansicht aktiv“*).
   * Änderungen anderer Nutzer werden automatisch erkannt und nachgeladen. Bearbeiten Sie zeitgleich dieselbe Person oder dasselbe Design-Dokument mit ungesicherten Änderungen, schützt Sie ein Konfliktbanner vor Datenverlust:
     * **Tabellen-Bearbeitung:** Wählen Sie *„Verwerfen & neu laden“*; nicht-konfliktierende Zeilen werden automatisch aktualisiert.
     * **Design Studio:** Entscheiden Sie flexibel zwischen *„Als Kopie speichern“*, *„Externe Version laden“* oder *„Trotzdem überschreiben“*.
4. **Verhalten bei getrenntem Netzlaufwerk (Offline-Fallback):**
   * Ist das Netzlaufwerk beim Programmstart vorübergehend nicht erreichbar (z. B. unterwegs ohne VPN/Heimnetz), startet LineageGraph mit einer Warnmeldung sicher im lokalen Standardverzeichnis (`LocalAppData`).
   * Sobald die Netzwerkverbindung wiedersteht, können Sie in den Einstellungen über **„Erneut verbinden“** direkt wieder auf das Netzlaufwerk umschalten.
5. **Schutzregeln bei gleichzeitigem Zugriff:**
   * **Kein Löschen geöffneter Stammbäume:** Ein Stammbaum, der aktuell auf einem anderen Rechner geöffnet ist, lässt sich nicht entfernen; die Meldung nennt den betreffenden Rechner.
   * **Kein Verschieben bei aktiven Fremdinstanzen:** Der Übertragungsmodus **„Daten verschieben“** wird abgelehnt, solange weitere Instanzen im bisherigen Ordner aktiv sind. Wählen Sie in diesem Fall **„Daten kopieren“** oder **„Nur Verzeichnis wechseln“**, oder schließen Sie die anderen Instanzen zuerst.
   * **Inaktivitäts-Timeout:** Jede Instanz meldet sich regelmäßig am gemeinsamen Speicherort. Meldet sich ein Rechner länger als etwa 25 Sekunden nicht mehr (z. B. nach Programmende oder Verbindungsabbruch), erscheint er nicht mehr unter **„Parallel aktiv“** und blockiert die oben genannten Aktionen nicht mehr. Veraltete Statusmeldungen werden nach etwa 60 Sekunden automatisch bereinigt.

#### Was ist das Ergebnis?
LineageGraph erkennt Netzlaufwerke und UNC-Pfade automatisch (sichtbar am Hinweis *„Netzlaufwerk / UNC-Pfad“*) und schaltet die SQLite-Datenbank für den Netzwerkbetrieb automatisch auf das sichere **Rollback-Journal** um, um Dateibeschädigungen über SMB-Freigaben zu verhindern. Mehrere Personen können so transparent und sicher am gemeinsamen Familienarchiv arbeiten.

---

# Kapitel 2: Fachliche Module & Workflows

## 2.1 Personen- und Familiendaten verwalten

### 2.1.1 Neue Personen erfassen mit automatischer ID-Vergabe

#### Was macht die Funktion?
Legt eine neue Person in Ihrer Familiendatenbank an – entweder als unabhängige Einzelperson oder direkt mit familiärem Bezug (als Kind, Elternteil oder Partner einer bestehenden Person). Das System vergibt automatisch eine eindeutige Kennnummer nach internationalem GEDCOM-Standard (z. B. `I1`, `I245`).

#### Wie bediene ich sie?
1. Klicken Sie in der Kopfzeile auf die grüne Schaltfläche **„+ Person anlegen“**.
2. Wählen Sie im Dialog die Bezugsart:
   * **Keine Bezugsperson / Unabhängige Person:** Die Person wird frei angelegt.
   * **Vater / Mutter von:** Verknüpft die neue Person als Elternteil einer bestehenden Person.
   * **Sohn / Tochter von:** Ordnet die neue Person als Kind ein.
   * **Ehepartner von:** Erstellt eine eheliche Verbindung (`⚭`).
   * **Nicht-ehelicher Partner von:** Erstellt eine nicht-eheliche Lebenspartnerschaft nach GEDCOM 7.0 (`1 NO MARR`, Symbol `⚯`).
3. Wählen Sie bei familiärem Bezug über das Suchfeld die gewünschte Bezugsperson aus.
4. Tragen Sie Vorname, Nachname, Geschlecht (`Männlich`, `Weiblich`, `X (Divers / Nicht-binär)`, `Unbekannt`) sowie Geburts- und Sterbedaten (Datum und Ort) ein.
5. Über *„Alle Tabellenfelder anzeigen“* können Sie zusätzliche Angaben (Taufdaten, Beruf, Religion, Wohnort, Notizen) direkt miterfassen.
6. Klicken Sie auf **„Hinzufügen“**.

#### Was ist das Ergebnis?
Die Person erscheint sofort in der Tabelle und im Stammbaum. Etwaige Familienbeziehungen werden im Hintergrund automatisch korrekt verknüpft.

---

### 2.1.2 Tabellarische Massenbearbeitung im Editier-Modus

#### Was macht die Funktion?
Ermöglicht das schnelle Ändern von Namen, Lebensdaten und Kennungen direkt in der Tabelle – ähnlich wie in einer Tabellenkalkulation. Änderungen werden zunächst farblich markiert und erst nach Ihrer Bestätigung in einem Rutsch gespeichert.

#### Wie bediene ich sie?
1. Klicken Sie oberhalb der Tabelle auf **„Tabelle editieren“**. Die Zellen werden zu beschreibbaren Textfeldern.
2. Klicken Sie in eine Zelle (z. B. Nachname oder Geburtsdatum) und tippen Sie den neuen Wert ein. Einträge mit aktivem **Schreibschutz (`RESN: LOCKED`)** sind gegen versehentliche Änderungen gesperrt und müssen bei Bedarf zuerst im Detail-Panel entsperrt werden.
3. **Weitere Namen / Rufnamen direkt pflegen:** Über die Spalte *„Alt. Namen / Rufname“* können Sie per Klick ein kompaktes Popover öffnen, um Geburts-, Ehe-, Hof- oder Rufnamen direkt in der Tabelle zu ergänzen oder zu bearbeiten.
4. **ID ändern:** Wenn Sie eine Kennung ändern, prüft das System in Echtzeit, ob das Format gültig ist und noch nicht anderweitig vergeben wurde. Bei Bestätigung werden alle Verknüpfungen der Person automatisch angepasst. Folgende Regeln gelten:
   * Das Feld **ID** ist ein Pflichtfeld und darf nicht leer sein.
   * Zulässig sind **1 bis 20 Zeichen** (Buchstaben, Ziffern, Unterstrich, Bindestrich, Punkt und Doppelpunkt), optional in `@…@` eingefasst. Eine Kennung darf nicht mit `#` beginnen. Ein Hinweis zeigt Ihnen live, ob das Format gültig ist.
   * Eine bereits an eine andere Person vergebene Kennung wird abgelehnt; die Meldung nennt die betroffene Person.
   * Vergeben Sie bei der Massenbearbeitung dieselbe Kennung mehrfach, weist Sie die Dublettenprüfung auf beide betroffenen Zeilen hin, und das Speichern ist erst nach der Korrektur möglich.
5. Klicken Sie auf die grüne Schaltfläche **„Änderungen speichern“** (oder auf *„Bearbeiten abbrechen“*, um alle Modifikationen zu verwerfen).

#### Was ist das Ergebnis?
Alle Änderungen werden dauerhaft gespeichert. Die Tabelle wechselt zurück in den Lese-Modus und eine Erfolgsmeldung bestätigt den Vorgang.

---

### 2.1.3 Elternteile zuweisen & Schutz vor Zirkelbezügen

#### Was macht die Funktion?
Weist einer Person interaktiv Vater und Mutter zu oder korrigiert bestehende Elternzuweisungen. Eine integrierte biologische Plausibilitätsprüfung verhindert unlösbare [Zirkelbezüge / Verwandtschaftsschleifen](#glossar-zirkelbezug) (z. B. dass ein Kind als Vorfahre seiner eigenen Eltern eingetragen wird).

#### Wie bediene ich sie?
1. Wählen Sie eine Person in der Tabelle oder im Stammbaum aus, sodass sich rechts das **Detail-Panel** öffnet.
2. Aktivieren Sie den Editier-Modus (**„Tabelle editieren“**).
3. Scrollen Sie im Detail-Panel zum Bereich **„Eltern bearbeiten“**.
4. Wählen Sie im Dropdown-Feld für **Vater** oder **Mutter** die passende Person aus (oder wählen Sie *„-- Keiner / Entfernen --“*).
5. Klicken Sie auf **„Eltern speichern“**.

#### Was ist das Ergebnis?
* **Regulärer Fall:** Die Eltern-Kind-Verknüpfung wird aktualisiert und alle Generations- und Henry-Codes im gesamten Stammbaum werden sofort neu berechnet.
* **Schutzfall (Zyklus erkannt):** Sollte die ausgewählte Person bereits ein Nachkomme sein, bricht das System ab und zeigt eine deutliche Warnung:  
  *„⚠️ Rekursion erkannt: Die Person ist bereits ein Vorfahre.“*  
  Ihre Datenbank bleibt vor logischen Widersprüchen geschützt.

---

### 2.1.4 Ehen, Partnerschaften und Scheidungen pflegen

#### Was macht die Funktion?
Erfasst sowohl klassische **Ehen** (Hochzeitsdatum, Heiratsort, Trauungsart, Scheidungsdatum und Scheidungsstatus) als auch **nicht-eheliche Lebenspartnerschaften** nach GEDCOM 7.0 (`1 NO MARR`, Symbol `⚯`) inklusive optionalem Trennungsstatus und Trennungsdatum.

#### Wie bediene ich sie?
1. Öffnen Sie das **Detail-Panel** der gewünschten Person im Editier-Modus.
2. Im Bereich **„Partner & Familien“** finden Sie alle Partnerverbindungen.
3. **Ehe vs. Nicht-eheliche Partnerschaft:** Setzen oder entfernen Sie bei Bedarf die Option **„Nicht-eheliche Partnerschaft (NO MARR)“**:
   * **Ehe:** Erfassen Sie **Hochzeitsdatum**, **Heiratsort**, **Trauungsart** (z. B. Standesamtlich, Kirchlich), **Scheidungsdatum** sowie das Kontrollkästchen **„Geschieden“**.
   * **Nicht-eheliche Partnerschaft:** Erfassen Sie bei Bedarf den Status **„Getrennt“** sowie das **Trennungsdatum** (`getr.`).
   * *Hinweis beim Wechsel:* Beim Umstellen zwischen Ehe und nicht-ehelicher Partnerschaft werden jeweils unpassende Felder beim Speichern automatisch bereinigt; gemeinsame Kinder bleiben vollständig erhalten.
4. **Neuen Partner verknüpfen:** Klicken Sie auf **„+ Partner verknüpfen“**, wählen Sie zwischen **Ehe** und **Nicht-ehelich**, suchen Sie die Person aus der Liste und bestätigen Sie. *(Hinweis: Eine Person kann nicht mit sich selbst verknüpft werden; eine bereits bestehende Partnerschaft zwischen denselben Personen wird abgelehnt.)*
5. Speichern Sie abschließend zentral über **„Alle Änderungen speichern“** im Fußbereich des Detail-Panels.

#### Was ist das Ergebnis?
Die Partnerschaftsdaten werden konsistent in allen Ansichten und Exporten aktualisiert. Ehen werden mit `⚭` (bei Scheidung `⚮`), nicht-eheliche Partnerschaften mit `⚯` (und im Canvas mit gestrichelter bzw. gepunkteter Verbindungslinie sowie optionalem Trennungshinweis `getr.`) dargestellt.

---

### 2.1.5 Kinder zuweisen und Familienverbindungen lösen

#### Was macht die Funktion?
Ermöglicht das direkte Hinzufügen weiterer Kinder zu einer bestehenden Ehe oder das vollständige Auflösen einer Partnerschaft, ohne die Personen selbst zu löschen.

#### Wie bediene ich sie?
1. **Kind zuordnen:** Klicken Sie im Detail-Panel der Familie auf **„+ Kind zuordnen“**, wählen Sie das Kind aus der Liste und bestätigen Sie. *(Hinweis: Eine Person kann nicht ihr eigenes Kind sein; eine bereits vorhandene Zuordnung zu demselben Elternteil wird abgelehnt.)*
2. **Kind-Zuordnung lösen:** Klicken Sie neben dem Kind auf **„Zuordnung aufheben“** und bestätigen Sie die Abfrage.
3. **Eheverbindung lösen:** Klicken Sie neben der Familie auf **„Verbindung lösen“**.

#### Was ist das Ergebnis?
Beim Lösen der Ehe wird ausschließlich die Verbindung zwischen den Partnern getrennt. Beide Personen und ihre Lebensdaten bleiben vollständig in der Datenbank erhalten.

---

### 2.1.6 Revisionssichere Änderungsverfolgung

#### Was macht die Funktion?
LineageGraph führt bei jeder Neuanlage oder Bearbeitung automatisch ein lückenloses Änderungsprotokoll nach internationalem GEDCOM-Standard und unterstützt zusätzlich **Datenschutz- & Schreibschutz-Markierungen (`RESN`)** nach GEDCOM 7.0.

#### Wie bediene ich sie?
* **Automatische Revision:** Bei Neuanlage erhält jede Person eine weltweit eindeutige Identifikationsnummer (UUID); bei jeder Speicherung wird der Zeitstempel der letzten Änderung (`CHAN`) sekundengenau aktualisiert.
* **Datenschutz & Schreibschutz (`RESN`):** Im Detail-Panel können Sie Einträge als **Gesperrt (`LOCKED`)**, **Vertraulich (`CONFIDENTIAL`)** oder **Privat (`PRIVACY`)** kennzeichnen:
  * **Gesperrt (`LOCKED`):** Schützt den Datensatz vor versehentlichen Änderungen in Tabelle, Detail-Panel und bei Sammel-Übernahmen im GEDCOM-Merge. Zum gezielten Bearbeiten steht im Detail-Panel die Schaltfläche **„Entsperren“** für die laufende Sitzung bereit, ohne die Markierung dauerhaft zu entfernen.
  * **Vertraulich / Privat (`CONFIDENTIAL` / `PRIVACY`):** Kennzeichnet schützenswerte Angaben (z. B. lebende Personen) und bleibt beim GEDCOM-7.0-Export erhalten.

#### Was ist das Ergebnis?
In der Tabelle und im Detail-Panel sehen Sie in den Spalten *„Letzte Änderung“* und *„Schutz (RESN)“* jederzeit, wann ein Eintrag zuletzt gepflegt wurde und welche Schutzstufen aktiv sind.

---

## 2.2 Genealogische Ordnungen & Verwandtschaftsanalyse

### 2.2.1 Stammahnen (Probanden) & zentrale Stämme / Substämme verwalten

#### Was macht die Funktion?
In großen Familienbüchern gibt es oft mehrere Stammväter oder -mütter sowie innerhalb einer großen Linie wieder klar benannte Familienzweige. Sie können beliebig viele Personen als **Stammahnen** ([Probanden](#glossar-proband)) definieren (inklusive Startkürzel wie `1`, `2`, `A`, Eigenname, Stamm-Kürzel und Akzentfarbe) und darunter beliebige Nachkommen als zentrale **Stämme & Substämme** anlegen.

Diese zentrale Stamm-Struktur steht anschließend automatisch und konsistent in der **Tabellenansicht**, im **Stammbaum-Canvas**, im **Design Studio**, in der **Statistik**, im **Forschungsassistenten** sowie im **HTML- und LaTeX-Export** bereit.

> [!NOTE] Begriffserklärung: Was ist ein Proband?
> In der traditionellen Genealogie bezeichnet ein **Proband** (von lat. *probandus* = „der zu Prüfende“) die primäre Ausgangsperson (*Kekule-Nummer 1*), von der aus eine Ahnentafel oder Nachkommenlinie erforscht wird.
>
> In **LineageGraph** wird dieser Begriff pragmatisch als **Stammahn bzw. Bezugsperson** verwendet: Ein Proband dient als Wurzel für die Berechnung von [Henry-Codes](#glossar-henry-system), für gefilterte Ansichten per Reiterklick und als Bezugspunkt für definierte Stämme & Substämme. Eine ausführliche Gegenüberstellung finden Sie im [Glossar: Proband](#glossar-proband).

#### Wie bediene ich sie?
1. **Stammahn festlegen:** Öffnen Sie **„⚙️ Einstellungen“** → Reiter **„Stammahnen & Stämme“**, wählen Sie eine Person, vergeben Sie ein Startkürzel (z. B. `1`) sowie optional Name, Kürzel (z. B. `HF`) und Farbe für den Hauptstamm und klicken Sie auf **„Festlegen & Berechnen“**.
2. **Stämme & Substämme definieren:** Legen Sie unterhalb eines gewählten Stammahns beliebig viele Nachkommen als eigene Stämme oder Substämme mit Name, Kürzel, Farbe und Notizen fest – entweder zentral in den **Einstellungen** (inkl. automatischer Erkennung von Hauptzweigen) oder direkt bei einer Person im rechten **Detail-Drawer**.
3. **Ansicht umschalten:** In der oberen Menüleiste erscheinen Reiter für jeden definierten Stammahn sowie *„Alle Sichten“*.
4. **Stammahn entfernen:** Entfernen Sie einen Stammahn in den **Einstellungen**, öffnet sich der Dialog **„Stammahn entfernen“**, sofern für ihn bereits Stämme definiert sind. Sie wählen zwischen:
   * **„Nur Stammahn entfernen — Stämme als verwaist aufbewahren (empfohlen)“:** Die Stämme bleiben inaktiv erhalten, sodass Namen, Kürzel und Notizen nicht verloren gehen, falls Sie den Stammahn später erneut festlegen.
   * **„Stammahn UND alle zugehörigen Stämme endgültig löschen“:** Entfernt die zentralen Stammdefinitionen sofort. Bereits von Hand geschriebene LaTeX-Einleitungen auf der Festplatte bleiben erhalten.
   * Bestätigen Sie die Auswahl mit **„Entfernen bestätigen“**.
5. **Verwaiste Stämme verwalten:** Aufbewahrte Stämme erscheinen in den **Einstellungen** im Bereich **„Inaktive / verwaiste Stämme“**. Über **„Reaktivieren“** nehmen Sie sie wieder in Betrieb, über **„Bereinigen“** entfernen Sie sie endgültig. Ein versehentlich entfernter Stamm lässt sich zunächst über **„Rückgängig“** wiederherstellen. Ist ein definierter Stamm-Anker unter seinem Stammahn nicht mehr als Nachkomme erreichbar (z. B. nach einer Korrektur der Eltern), weist ein Warnhinweis darauf hin.
6. **Schnellanlage nach Generation:** Wählen Sie unter **„Schnellanlage nach Generation“** eine Generation aus, und legen Sie mit der Schaltfläche **„… anlegen“** alle infrage kommenden Nachkommen dieser Generation in einem Schritt als Stämme an. Anschließend verfeinern Sie Namen, Kürzel und Farben einzeln.
7. **Regeln & Einschränkungen:**
   * Ein Stammahn kann nicht zugleich der Anker seines eigenen Stamms sein; der Versuch wird abgelehnt. Der Hauptstamm trägt stattdessen den Namen, das Kürzel und die Farbe des Stammahns selbst.
   * In der **Freien Ansicht** (ohne Stammahn) ist die Stammverwaltung **schreibgeschützt** und mit dem Hinweis *„Freie Ansicht (schreibgeschützt)“* gekennzeichnet. Wechseln Sie für Änderungen auf den Reiter des gewünschten Stammahns.

#### Was ist das Ergebnis?
Alle Nachkommen erhalten hierarchische Henry-Codes und erben automatisch die Zugehörigkeit zu ihrem jeweiligen Stamm (bzw. dem nächsttieferen Substamm). Änderungen an einem Stammnamen oder einer Farbe wirken sich sofort programmweit aus.

---

### 2.2.2 Das Henry-Zählsystem verstehen & berechnen

#### Was macht die Funktion?
Das [Henry-System](#glossar-henry-system) ist ein weltweit bewährtes Nummerierungssystem in der Genealogie. Es weist jedem Nachkommen eine Ziffernkette zu, aus der sich die genaue Generationsabfolge und Geschwisterposition ablesen lässt:
* Der Stammahn hat den Code `1`.
* Sein erstgeborenes Kind erhält den Code `11`, das zweitgeborene `12`, das drittgeborene `13`.
* Das erste Kind von Kind `12` erhält den Code `121`.
* Ab dem 10. Kind werden Buchstaben verwendet (`A` = 10. Kind, `B` = 11. Kind usw.).

#### Wie bediene ich sie?
1. Die Berechnung erfolgt automatisch, sobald Sie einen Stammahn festlegen.
2. Wenn Sie Geburtsdaten von Kindern nachträglich korrigieren, klicken Sie in den Einstellungen auf **„Henry-Codes neu berechnen“**.

#### Was ist das Ergebnis?
Das System sortiert alle Geschwister chronologisch nach ihrem tatsächlichen Geburtsdatum und vergibt lückenlose, wohlgeformte Henry-Codes ohne störende Sonderzeichen.

---

### 2.2.3 Kürzesten Verwandtschaftspfad zwischen zwei Personen ermitteln

#### Was macht die Funktion?
Findet blitzschnell heraus, wie zwei beliebige Personen im Stammbaum miteinander verwandt oder verschwägert sind ([kürzester Verwandtschaftspfad](#glossar-verwandtschaftspfad)). Das System berechnet die kürzeste Kette unter Berücksichtigung von [Blutsverwandtschaft (Konsanguinität)](#glossar-konsanguinitaet) und optional [Schwägerschaft (Affinität)](#glossar-affinitaet).

#### Wie bediene ich sie?
1. Wählen Sie im Stammbaum oder der Tabelle die erste Person aus.
2. Öffnen Sie im Detail-Panel den Bereich **„Kürzester Pfad zu Person“** (oder nutzen Sie die Verwandtschaftssuche).
3. Tippen Sie den Namen der Zielperson in das Suchfeld ein und wählen Sie sie aus.
4. **Schieberegler „Über Ehepartner“:**
   * *Aktiviert:* Bezieht Schwägerschaften (z. B. Schwiegereltern, angeheiratete Tanten) in die Pfadsuche ein.
   * *Deaktiviert:* Sucht ausschließlich nach direkter Blutsverwandtschaft.
5. Klicken Sie auf **„Pfad anzeigen“**.

#### Was ist das Ergebnis?
Im Stammbaum-Canvas wird der gesamte Verbindungspfad zwischen beiden Personen farblich leuchtend hervorgehoben. Ein Info-Kasten listet alle Zwischenstationen der Verwandtschaftskette lückenlos auf.

---

## 2.3 Benutzeroberfläche & interaktive Ansichten

### 2.3.1 Die interaktive Datentabelle nutzen

#### Was macht die Funktion?
Bietet eine tabellarische Gesamtsicht aller Personen mit Sofortsuche, Mehrfachfiltern und individueller Spaltenanordnung.

#### Wie bediene ich sie?
1. **Suchen, Schnellsuche & Spaltenfilter:** Nutzen Sie die globale Schnellsuche oder die Filterfelder in den Spaltenköpfen. Tippen Sie z. B. bei Nachname `"Schulte"` und bei Geburtsdatum `"18"` ein, um alle Schultes aus dem 19. Jahrhundert zu sehen. In der Spalte **„Generation“** steht ein **Multi-Select-Filter** zur Verfügung, über den Sie gezielt eine oder mehrere Generationen (inkl. Personenzahl je Generation) auswählen können.
2. **Nach Stamm filtern:** Wenn ein Stammahn-Reiter aktiv ist und Stämme definiert sind, erscheint ein **Stamm-Filter** (inkl. Option **„inkl. Unterstämme“** sowie **„Nur Vorlauf (ohne Stamm)“**). Die einblendbare Spalte **„Stamm“** zeigt die zugeordnete Linie samt Farbpunkt und ist ebenfalls sortierbar.
3. **Sortieren:** Klicken Sie auf einen Spaltenkopf, um die Liste aufsteigend oder absteigend zu sortieren.
4. **Spalten anpassen & sortieren:** Sie können Spalten direkt in der Tabelle neu anordnen, indem Sie den jeweiligen **Spaltenkopf gedrückt halten und per Drag & Drop** an die gewünschte Position ziehen (ein kurzer Klick sortiert weiterhin die Zeilen). Alternativ öffnen Sie **„⚙️ Einstellungen“ → „Tabellarische Ansicht“**, um Spalten (z. B. Stamm, Alt. Namen / Rufname, Schutz (`RESN`), Ereignisse, Beruf, Religion oder Taufdaten) für Tabelle und Detail-Seitenleiste ein-/auszublenden und die Reihenfolge per **Drag & Drop** (über das Griff-Symbol links an der Zeile) oder über **▲ / ▼** anzupassen. Beide Wege bleiben automatisch synchron. In den **Einstellungen** stehen in der Feld-Matrix außerdem **„Alle“** und **„Keine“** bereit, um die Sichtbarkeit für Tabelle oder Detail-Panel auf einen Klick umzuschalten. Alle Symbole und gekürzten Einträge zeigen beim Überfahren mit der Maus automatisch positionierte Tooltips an.
5. **Datumsfilter:** Über die Schaltfläche **„📅 Datumsfilter“** grenzen Sie die Liste zeitlich ein: **„Vor (Jahr/Datum)“**, **„Nach (Jahr/Datum)“** oder **„Zwischen: Von / Bis“**. Mit **„Filter löschen“** heben Sie den Datumsfilter wieder auf.
6. **Filter zurücksetzen:** Sind Filter aktiv, erscheint die Schaltfläche **„✕ Filter zurücksetzen (Anzahl)“**, die alle Spalten- und Schnellfilter mit einem Klick entfernt.
7. **Seitennavigation:** Bei großen Beständen blättern Sie mit den Schaltflächen **„Erste Seite“**, **„Vorherige Seite“**, **„Nächste Seite“** und **„Letzte Seite“** am unteren Tabellenrand durch die Trefferliste.

#### Was ist das Ergebnis?
Die Tabelle reagiert verzögerungsfrei auf Ihre Eingaben und filtert selbst Bestände mit zehntausenden Personen flüssig.

---

### 2.3.2 Der interaktive Stammbaum-Canvas

#### Was macht die Funktion?
Visualisiert den Stammbaum als frei bewegliche, unendliche grafische Leinwand (Infinite Canvas).

#### Wie bediene ich sie?
* **Verschieben (Pan):** Klicken Sie mit gedrückter linker Maustaste auf eine freie Fläche und ziehen Sie den Stammbaum in die gewünschte Richtung.
* **Zoomen:** Drehen Sie das Mausrad (oder nutzen Sie die schwebende Zoomleiste unten), um stufenlos zwischen 20 % und 250 % zu zoomen.
* **Äste auf- und zuklappen:** Klicken Sie auf das Ordner-Symbol an einem Personen-Knoten, um Nachkommen aus- oder einzublenden.
* **Partner- & Eltern-Cluster:** Klicken Sie auf die roten bzw. gestrichelten Badges, um Ehepartner (`⚭` / `⚮`), nicht-eheliche Partner (`⚯`, gestrichelte/gepunktete Linie bei Trennung) oder Elternzweige dynamisch einzublenden.
* **Navigation & Stamm-Schnellsprung:** Klicken Sie auf **„🏠 Zurück zum Stammahnen“**, um den Bildausschnitt sofort wieder auf den Ursprung zu zentrieren. Bei definierten Stämmen steht zusätzlich das Schnell-Sprungmenü **„🌿 Zu Stamm springen…“** bereit, um direkt zum jeweiligen Stamm-Anker zu springen und den Ast bei Bedarf aufzuklappen.
* **Farbliche Stamm-Orientierung & GEDCOM-7.0-Hinweise:** Stamm-Anker tragen ein farbiges Stamm-Badge (`Kürzel` / `Name`), während Nachkommen innerhalb eines Stamms einen dezenten farbigen linken Akzentstreifen an ihrer Karte erhalten. Karten zeigen zudem eindeutige Hinweise für Geschlecht `X`, nicht-leibliche Abstammung (z. B. Adoption / Pflege), aktive Schutz-Flags (`🔐`/`🔒`) sowie alternative Namen/Rufnamen.

#### Was ist das Ergebnis?
Sie navigieren mühelos durch vielverzweigte Generationen, ohne die Übersicht zu verlieren.

---

### 2.3.3 Das Eintragsdetail-Panel (Inspektor)

#### Was macht die Funktion?
Bietet eine vollständige, in drei übersichtliche Reiter gegliederte Zusammenfassung aller verfügbaren Informationen nach GEDCOM 7.0 (**Übersicht**, **Zeitstrahl**, **Bezüge & Notizen**) und erlaubt die direkte Navigation durch Anklicken von Verwandten oder verknüpften Bezugspersonen.

#### Wie bediene ich sie?
1. Klicken Sie auf eine beliebige Person in der Tabelle oder im Stammbaum; das Panel öffnet sich von rechts.
2. **Reiter „Übersicht“:**
   * Prüfen und bearbeiten Sie Stammdaten (inkl. Geschlecht `X`), **Weitere Namen** (Geburts-, Ehe-, Mädchen-, Hof-/Genannt-, Künstler- oder Rufnamen inkl. Namenspräfix), **Datenschutz & Schreibschutz (`RESN`)** samt temporärer **Entsperren**-Schaltfläche für gesperrte Einträge, **Eltern** (inkl. Abstammungsart wie Adoptiv-/Pflegekind), **Partner & Familien** (Ehen & nicht-eheliche Partnerschaften) sowie **Kinder**.
   * **Zentralen Stamm verwalten:** Bei aktivem Stammahn können Sie im Abschnitt **„Stamm-Zuordnung“** direkt ablesen, zu welchem Stamm die Person gehört, per Klick zum Stamm-Anker springen oder die Person selbst als neuen benannten Stamm bzw. Substamm festlegen, bearbeiten oder aufheben.
3. **Reiter „Zeitstrahl“:**
   * Zeigt alle strukturierten **Ereignisse & Fakten** (z. B. Taufe, Konfirmation, Auswanderung, Volkszählung, Beruf, Wohnort, Religion, Ursache) chronologisch an sowie **Negativaussagen (`NO`)** wie *„Nie verheiratet“* (`NO MARR`) oder *„Keine Kinder“* (`NO CHIL`). Im Editier-Modus lassen sich neue Einträge direkt hinzufügen oder löschen.
4. **Reiter „Bezüge & Notizen“:**
   * Verwaltet **Assoziationen (`ASSO`)** wie Taufpaten, Trauzeugen, Geistliche oder Nachbarn (verknüpft mit einer Person im Stammbaum oder als freier Text, optional bezogen auf ein Ereignis), **Externe IDs (`EXID` / `REFN`)** sowie formatierte GEDCOM-7.0-Notizen (sicher gefiltertes HTML ohne Skripte).
5. Klicken Sie im Lese-Modus auf einen beliebigen Namen unter *Eltern*, *Geschwister*, *Partner*, *Kinder* oder *Assoziationen*, um sofort zu dieser Person zu springen.

#### Was ist das Ergebnis?
Sie erhalten vollen Zugriff auf sämtliche biografischen und GEDCOM-7.0-Strukturen an einer zentralen Stelle; Klicks auf verknüpfte Personen zentrieren den ausgewählten Eintrag sofort in Tabelle und Stammbaum.

---

### 2.3.4 Die freie Schnellabfrage (Free Query)

#### Was macht die Funktion?
Ermöglicht das sekundenschnelle Auffinden einer Person über eine Tastatur-orientierte Universalsuche, ohne dass man durch den Stammbaum scrollen muss.

#### Wie bediene ich sie?
1. Klicken Sie auf die Schaltfläche **„🧭 Freie Ansicht“** bzw. **„🔍 Neue Personenabfrage“**.
2. Füllen Sie eines oder mehrere Felder aus: *Nachname*, *Vorname*, *Geburtsjahr/Geburtsort* oder *ID*.
3. Die Trefferliste aktualisiert sich bei jedem Tastendruck.
4. Klicken Sie beim gewünschten Treffer auf **„Auswählen“**.

#### Was ist das Ergebnis?
Das Suchfenster schließt sich und der Stammbaum öffnet sich exakt an der Position der gefundenen Person.

---

### 2.3.5 Sprache umschalten (Deutsch / Englisch / Französisch / Portugiesisch)

#### Was macht die Funktion?
Schaltet die gesamte Programmoberfläche inklusive aller Fachbegriffe, Tooltips, Datumsanzeigen und Meldungen zwischen **Deutsch**, **English**, **Français** und **Português** um.

#### Wie bediene ich sie?
1. Öffnen Sie die **„⚙️ Einstellungen“** (Reiter *„Allgemein“*) oder nutzen Sie die Sprachauswahl direkt in der Oberfläche.
2. Wählen Sie unter *„Sprache / Language“* zwischen **Deutsch**, **English**, **Français** oder **Português**.
3. Optional können Sie im selben Bereich das bevorzugte **Datumsformat** (z. B. automatisch nach Sprache, `TT.MM.JJJJ`, `JJJJ-MM-TT`, `MM/TT/JJJJ`, `TT MMM JJJJ` oder `GEDCOM`) festlegen.

#### Was ist das Ergebnis?
Alle Texte und Datumsdarstellungen passen sich sofort ohne Neustart der Anwendung an. Bei der Eingabe von Daten werden auch lokalisierte Monatsnamen (z. B. *„14. März 1890“* oder *„ca. 1850“*) automatisch erkannt und intern standardkonform im GEDCOM-Format gespeichert.

> [!NOTE] Mehrsprachiges Anwenderhandbuch
> Beim Öffnen aus LineageGraph startet das Anwenderhandbuch automatisch in der eingestellten Programmsprache (mit Englisch als Fallback für Sprachen ohne eigene Handbuch-Übersetzung). In der Werkzeugleiste des Handbuch-Fensters stehen ein nicht-persistenter Sprachumschalter für die laufende Sitzung, die Suche (`Strg + F`, nächste/vorherige Treffer mit `Enter` / `Umschalt + Enter`), das ein-/ausklappbare Inhaltsverzeichnis, Regler für die **Schriftgröße**, **„Nach oben“** sowie **„Drucken / PDF“** bereit.

---

## 2.4 Stammbaum Design Studio

### 2.4.1 Der Design-Modus & das hierarchische Schaubild

#### Was macht die Funktion?
Verwandelt Ihre Familiendaten in ein professionell gelayoutetes, druckreifes Stammbaum-Schaubild. Alle Personen werden in exakten Generationsebenen von unten nach oben angeordnet.

#### Wie bediene ich sie?
1. Klicken Sie in der Hauptnavigation auf **„🎨 Design Mode“**.
2. Wählen Sie den gewünschten Stammahn aus, der als Wurzel des Schaubilds dienen soll.
3. Das System berechnet automatisch ein harmonisches Layout, bei dem alle Zweige kollisionsfrei nebeneinander stehen.
4. Klicken Sie auf **„⛶ Ganzes Schaubild“**, um die gesamte Ahnentafel bildschirmfüllend einzupassen.

#### Was ist das Ergebnis?
Ein ästhetisches Diagramm mit sauber ausgerichteten Personenkarten und rechtwinkligen Verbindungslinien.

---

### 2.4.2 Geschwistergruppen, Track-Routing und Leitungsbrücken

#### Was macht die Funktion?
Verbindet im Bottom-Up-Stammbaum (Stammahn unten, Nachkommen fächern sich nach oben auf) Elterneinträge mit ihren Kindern bzw. zusammenhängenden Gruppierungen von Kindern über rechtwinklige Linien. Ein intelligenter **Track-Assignment-Algorithmus** ordnet horizontale Verbindungssegmente so in Spuren (*Tracks*) unterhalb der Kinder an, dass Höhen wiederverwendet und Linienkreuzungen minimiert werden: Weiter nach außen greifende Verbindungen liegen näher am Elternknoten, engere Verbindungen direkt unter den Kindern. Bei **Implex-Fällen** (Ahnenschwund, wenn beide Elternteile im Stammbaum vorkommen) wird automatisch eine **patrilineare Darstellung** (Verbindung über den Vater) verfolgt. Verbleibende Kreuzungen erhalten automatische **Leitungsbrücken** (Bögen), sowohl im interaktiven Design Mode als auch unter *„Export" > „Design Mode Bild"*.

#### Wie bediene ich sie?
* **Spurabstand & Linienbrücken einstellen:** Diese Optionen konfigurieren Sie nicht in den **Einstellungen**, sondern direkt im Design Studio: Öffnen Sie in der Werkzeugleiste den **Inspektor** (Schaltfläche **„🎯 Zonen“**), und passen Sie im Reiter **„Zonen“** den **„Abstand paralleler Linien“**, den **„Linien-Abstand zu Kacheln“** sowie den **„Brücken-Stil“** (**„Sprungbogen“** oder **„Unterbrechung (Gap)“**) an. Über die Schaltfläche **„⌒ Brücken“** in der Werkzeugleiste schalten Sie die Brücken insgesamt ein oder aus. Weitere Details finden Sie in [Abschnitt 2.4.8](#248-feinsteuerung-wegpunkte-ebenen-andocken--harmonisierung).
* **Gruppen anpassen:** Über Schaltflächen an den Karten und das Werkzeug **„✂️ Trennen“** in der Werkzeugleiste können Sie Geschwistergruppen bei Bedarf auftrennen, einzelne Kacheln herauslösen oder Gruppen als geschlossenen Block verschieben ([Abschnitt 2.4.8](#248-feinsteuerung-wegpunkte-ebenen-andocken--harmonisierung)).

#### Was ist das Ergebnis?
Ein übersichtliches, kreuzungsminimiertes Schaubild im Design Mode und beim Bild-/SVG-Export ohne optisch verschmelzende Linien.

---

### 2.4.3 Individuelle Kachel- und Zeilengestaltung

#### Was macht die Funktion?
Sie bestimmen bis ins Detail, wie die einzelnen Personenkarten im Stammbaum aussehen: Schriftgrößen, Rahmenfarben für Geschlechter, Schatteneffekte und welche Datenzeilen gedruckt werden.

#### Wie bediene ich sie?
1. Öffnen Sie im Design Studio den **Inspektor** am Rand der Arbeitsfläche im Reiter **„Kacheln“**. Es gibt dafür bewusst keinen eigenen Einstellungsreiter: Alle Kachel- und Layoutoptionen werden direkt im Design Studio konfiguriert.
2. **Inhalte wählen:** Bestimmen Sie für jede der 5 Datenzeilen die Anzeige (z. B. Henry-ID, Vorname, Geburts- und Sterbedaten, Heiratsdatum, Partnerangaben).
3. **Formatierung:** Stellen Sie Zeilen nach Wunsch auf **Fett** oder *Kursiv*.
4. **Jahreszahlen-Schalter:** Schalten Sie mit einem Klick zwischen vollen Datumsangaben (`* 12.05.1845`) und reinen Jahreszahlen (`* 1845`) um, um Platz zu sparen.
5. **Linien & Brücken:** Wechseln Sie im Inspektor auf den Reiter **„Zonen“**, um Linienabstände und den Brücken-Stil anzupassen ([Abschnitt 2.4.2](#242-geschwistergruppen-track-routing-und-leitungsbrücken), [Abschnitt 2.4.8](#248-feinsteuerung-wegpunkte-ebenen-andocken--harmonisierung)).
6. Alle Änderungen wirken sich als **Live-Vorschau** sofort auf Ihr echtes Schaubild im Hintergrund aus.

#### Was ist das Ergebnis?
Ein maßgeschneidertes Erscheinungsbild, das perfekt zu Ihrem Anlass (z. B. Familientreffen, Wandposter oder Jubiläumsbuch) passt.

---

### 2.4.4 Hintergrundbilder & Familienwappen einbinden

#### Was macht die Funktion?
Erlaubt das Hinterlegen hochauflösender Wappen, historischer Urkunden oder Schmuckgrafiken hinter dem Stammbaum.

#### Wie bediene ich sie?
1. Klicken Sie in der Werkzeugleiste des Design-Modus auf **„Hintergrundbild“**.
2. Klicken Sie auf **„Hintergrundbild hochladen...“** und wählen Sie Ihre Grafikdatei (PNG, JPG oder SVG) aus.
3. Passen Sie die **Deckkraft (Transparenz)** per Schieberegler an (empfohlen: 20 %–40 %, damit die Schrift perfekt lesbar bleibt).
4. Wählen Sie die Positionierung (z. B. *„Zentrieren“*, *„Unten mittig“* oder freies Verschieben mit der Maus).

#### Was ist das Ergebnis?
Das Wappen fügt sich harmonisch hinter den Personenkarten ein und wird dauerhaft in Ihrem Stammbaum-Projekt gespeichert.

---

### 2.4.5 Design-Zustände anlegen, öffnen, speichern und teilen

#### Was macht die Funktion?
Sie können neue Design-Entwürfe für jeden beliebigen Stammahnen anlegen, bestehende Layouts aus der Datenbank laden, externe Dateien öffnen und bearbeitete Stände als eigenständige `.json`-Dateien sichern oder mit anderen teilen.

#### Wie bediene ich sie?
* **Neues Design anlegen (mit Stammahn-Auswahl):** Klicken Sie in der oberen Werkzeugleiste des Design Studios auf **„📄 Neu“**. Im Dialog können Sie den gewünschten Stammahnen (Ausgangspunkt des Schaubilds) aus allen definierten Stammahnen auswählen und einen individuellen Entwurfsnamen vergeben. Liegen ungespeicherte Änderungen vor, warnt eine Hinweismeldung direkt im Dialog. Beim Klick auf *„Neues Design erstellen“* wird ein frischer, initialer Entwurf für diesen Stammahnen erzeugt, ohne alte Speicherdateien zu laden.
* **Stammahn im Dropdown wechseln:** Wenn Sie in der Werkzeugleiste über das kompakte Stammahnen-Dropdown zu einem anderen Stammahnen wechseln, lädt LineageGraph ausschließlich Speicherstände dieses spezifischen Stammahnen. Wurde für den gewählten Stammahnen noch kein Stand gesichert, wird automatisch das initiale Ausgangslayout berechnet.
* **Gespeicherte Stände laden & Datei öffnen:** Klicken Sie in der oberen Werkzeugleiste auf **„📂 Laden“**. Sie können direkt einen gespeicherten Entwurf aus der Liste des Stammahnen auswählen oder über die Schaltfläche *„📂 Datei auswählen & anwenden (.json)“* eine externe Datei von der Festplatte einlesen.
* **Rückgängig (Undo):** Drücken Sie `Strg + Z` (oder klicken Sie in der Werkzeugleiste auf **„↩️ Zurück“**), um eine versehentliche Verschiebung sofort rückgängig zu machen.
* **Stand speichern:** Klicken Sie in der Werkzeugleiste auf **„💾 Speichern“**, vergeben Sie einen Namen (z. B. `Hauptstamm_Poster_A0`) und wählen Sie *„In Stammbaum speichern“*.
* **Als Datei exportieren:** Über die Schaltfläche *„⬇️ Als Datei ablegen (.json)“* im Speichern-Dialog exportieren Sie das Layout als transportable JSON-Datei auf Ihre Festplatte.
* **Verschlüsseltes Projekt-Paket (.lgproj):** Über die Schaltfläche für das verschlüsselte Projekt in der Werkzeugleiste (Tooltip: *„Vollständiges Projekt verschlüsselt teilen oder importieren“*) exportieren Sie ein passwortgeschütztes Paket (AES-256-GCM-Verschlüsselung, Schlüsselableitung aus Ihrem Passwort).
  > [!WARNING] Datenschutzhinweis: Das Paket enthält den gesamten Stammbaum
  > Ein `.lgproj`-Paket enthält **nicht nur das aktuelle Design**, sondern die **vollständige Stammbaum-Datenbank** des aktiven Stammbaums: alle Personen, Familien, Ereignisse, Notizen und Schutz-Markierungen (`RESN`) sowie alle gespeicherten Designs, Zweig-Layouts, Hintergrundbilder und Wappen. **MCP-Zugangsdaten (Client-Profile und Tokens) sowie die lokale Pseudonym-Zuordnung sind bewusst nicht enthalten.** Behandeln Sie die Datei wie Ihren gesamten Datenbestand, geben Sie sie nur an vertrauenswürdige Personen weiter, und übermitteln Sie das Passwort stets getrennt vom Paket. Ohne das Passwort lässt sich das Paket nicht öffnen. Soll lediglich ein Layout geteilt werden, nutzen Sie stattdessen **„⬇️ Als Datei ablegen (.json)“**.
  > Beim **Import** wird das Paket nie in den aktiven Stammbaum eingemischt, sondern als **eigener, neuer Stammbaum** unter einem von Ihnen gewählten Namen angelegt. Ist der Name bereits vergeben, wird der Import abgelehnt; Ihre bestehenden Stammbäume bleiben unverändert. Die Zusammenführung mit vorhandenen Daten erfolgt anschließend über den Abgleich ([Abschnitt 2.5.2](#252-der-intelligente-abgleich-assistent-staging--erkennung)).
* **Layout- & Stil-Optionen:** Im Design Studio lassen sich zudem Wuchsrichtung (*von unten nach oben* oder *von oben nach unten*), Abstammungspolicy (*patrilinear*, *matrilinear*, *ältester Zweig*), Linienführung (*orthogonal* oder *organisch geschwungen*) sowie vier kompakte Karten-Dichteprofile (*Detail*, *Standard*, *Kompakt (Jahre)*, *Schmal*) flexibel einstellen.

#### Was ist das Ergebnis?
Ihre manuelle Layoutarbeit ist flexibel organisiert, Sie können jeden Stammahn unabhängig gestalten, sind vor versehentlichem Überschreiben geschützt und können Entwürfe jederzeit austauschen oder archivieren.

---

### 2.4.6 Hierarchische Stamm- und Zweig-Layouts (Zweig-Designs)

#### Was macht die Funktion?
Ermöglicht das modulare, getrennte Gestalten und Speichern von Nachkommenzweigen (Teilstämmen) eines Stammbaums. Der Zweig zu einem beliebigen Nachkommen kann unabhängig als eigenes Zweig-Design entworfen werden – inklusive eigenem Kartenlayout, individuellen Abständen und lokalem Wappen- oder Hintergrundbild. Im übergeordneten Master-Stammbaum kann dieser Zweig anschließend für den betreffenden Eintrag ausgewählt und dynamisch geladen werden.

Dabei sorgt das System für eine vollautomatische, kollisionsfreie Einbettung:
* **Automatische Isolierung des Stammeintrags:** Der Eintrag, zu dem ein Zweig definiert ist, wird automatisch aus einer gemeinsamen Geschwistergruppe herausgelöst und als eigenständige Gruppe platziert.
* **Verdrängung nach außen (Outward Push):** Das System ermittelt die Gesamtbreite des verknüpften Zweiges über alle Generationsebenen. Links und rechts benachbarte Einträge und Familienzweige im Master werden automatisch nach außen geschoben, sodass keinerlei Überlappungen mit Nachbarzweigen entstehen und die relative Ausrichtung der Nachbarfamilien erhalten bleibt.
* **Schreibschutz:** Der eingebettete Zweig ist im Master-Layout schreibgeschützt, um versehentliche Verschiebungen zu verhindern.

#### Wie bediene ich sie?
1. **Zweig verknüpfen:**
   - Wählen Sie im Master-Layout eine Person aus, die eigene Nachkommen besitzt.
   - In der linken Werkzeugleiste erscheint im Bereich *„🌿 Hierarchische Zweige“* die Schaltfläche **„🌿 Zweig verknüpfen...“**.
   - Im Dialogfenster können Sie entweder ein bereits für diese Person gestaltetes Zweig-Layout auswählen oder direkt über *„🌱 Neuen Zweig für diese Person erstellen“* einen neuen Entwurf anlegen.
   - Nach der Auswahl wird der Zweig sofort dynamisch geladen und an die Person angehängt.
2. **Neues Zweig-Design direkt anlegen:**
   - Alternativ klicken Sie unten rechts auf das runde Kreissymbol **📄** (*„Neues Design“*).
   - Wählen Sie im Dialog die Option **„Zweig-Design (Teilstamm)“** und bestimmen Sie die gewünschte Ausgangsperson (den Zweig-Anker).
3. **Zweig bearbeiten & zurückkehren:**
   - Möchten Sie einen verknüpften Zweig modifizieren, klicken Sie in der Werkzeugleiste oder direkt an der gesperrten Gruppe auf **„🌱 Zweig bearbeiten“**.
   - Die Ansicht wechselt isoliert in das Design des Teilstamms. Eine grüne Infoleiste am oberen Rand erinnert Sie daran, dass Sie sich im Zweig-Modus befinden.
   - Über die Schaltfläche **„⬅️ Zurück zum Master-Stammbaum“** kehren Sie jederzeit zurück – Ihr Master-Layout aktualisiert den Zweig automatisch.
4. **Verknüpfung lösen:**
   - Klicken Sie bei der Anker-Person auf **„🔓 Verknüpfung lösen“**. Die Nachkommen werden wieder im standardmäßigen Master-Layout dargestellt (zentral definierte Stämme bleiben dabei erhalten).
5. **Verbindung zu zentralen Stämmen (`🌿 Stämme`):**
   - Über den Bereich **„🌿 Definierte Stämme“** in der Seitenleiste lassen sich alle für den Stammahn definierten Stämme einzeln per 1-Klick oder gesammelt als Teilbäume auslagern; der definierte Stammname wird dabei automatisch für das Teilbaum-Dokument übernommen.
   - Umgekehrt können im Design Studio angelegte Teilbäume, deren Anker noch kein zentraler Stamm ist, mit einem Klick als zentraler Stamm gespeichert werden. Karten mit zentraler Stamm-Zuordnung können auf Wunsch einen farbigen Anker-Badge bzw. linken Akzentstreifen anzeigen.
6. **Eingebettete Subbaum-Container steuern:** Ein eingehängter Zweig wird im Master als zusammenhängender **Subbaum-Container** behandelt.
   - **Auswählen & Verschieben:** Ein Klick wählt den gesamten Container, Ziehen verschiebt ihn.
   - **Transformations-Gizmo:** Mit der Schaltfläche am Container aktivieren Sie das Gizmo zum **Verschieben, Drehen und Skalieren**. Der **Ankerpunkt** markiert das Dreh- und Skalierungszentrum; über den **Skalierungsgriff** vergrößern oder verkleinern Sie den Container proportional. **„Transform zurücksetzen“** stellt die ursprüngliche Lage wieder her.
   - **Fixieren:** Mit dem Pin-Symbol schützen Sie den Container vor automatischer Platzierung ([Abschnitt 2.4.7](#247-zielzonen-auto-placement--prüfungen)).
   - **Kapsel-Darstellung:** Platzsparend klappen Sie einen Inline-Zweig zu einer **Verweis-Kapsel** zusammen und wechseln jederzeit zwischen der eingebetteten Darstellung und der Kapsel. Die Kapsel öffnet per Doppelklick das separate Studio des Zweigs.
   - **Einzelkarten bearbeiten:** Mit `Alt` + Klick (oder Doppelklick) wählen Sie eine einzelne Karte innerhalb des Containers, mit `Alt` + Ziehen verschieben Sie sie einzeln. Über die Schaltfläche am Container kehren Sie zur Auswahl des gesamten Zweigs zurück.
   - **Isoliertes Studio:** Ein **Doppelklick** auf den Container (oder **„Öffnen“**) öffnet den Zweig im eigenen Studio, um innere Verbindungen und Karten im Detail zu bearbeiten.
   - **Aushängen:** Über die Funktion zum **Aushängen** am Anker lösen Sie den Zweig aus dem Master. Das Zweig-Dokument bleibt erhalten und kann jederzeit erneut eingehängt werden.

#### Was ist das Ergebnis?
Komplexe und weit verzweigte Stammbäume lassen sich übersichtlich in handhabbare Teilstämme zerlegen und unabhängig pflegen. Im Master-Stammbaum ist der Zweig optisch durch ein Zweig-Symbol (**🌿**) an der Personenkarte, ein Vorhängeschloss (**🔒**) an den Gruppen und eine dezente grüne Umrandung gekennzeichnet. Lokale Hintergrundbilder und Wappen des Teilstamms werden maßstabsgetreu und harmonisch an der Position des Zweigs eingeblendet.

---

### 2.4.7 Zielzonen, Auto-Placement & Prüfungen

#### Was macht die Funktion?
Mit **Zielzonen** legen Sie fest, in welchen Bereichen der Arbeitsfläche bestimmte Zweige erscheinen sollen, z. B. innerhalb eines Wappenumrisses, eines Kreises oder eines Fächers. Das **Auto-Placement** ordnet die Kacheln anschließend automatisch kollisionsfrei in diesen Zonen an. Personen, die später hinzukommen, werden automatisch nachplatziert und zur Kontrolle in der Liste **„Prüfungen“** gesammelt. **Pins** schützen Kacheln, die Sie von Hand positioniert haben.

#### Wie bediene ich sie?
1. **Zielzonen anzeigen:** Öffnen Sie den **Inspektor** über **„🎯 Zonen“** in der Werkzeugleiste. Über **„Zielzonen anzeigen“** bzw. **„Zielzonen ausblenden“** (oder den Schalter **„👁️ Zonen“**) blenden Sie die Zonen auf der Arbeitsfläche ein oder aus.
2. **Zone zeichnen:** Wählen Sie unter **„Zeichenwerkzeuge“** eine Form:
   * **Polygon:** Setzen Sie Eckpunkte per Klick. Ein Klick auf den Startpunkt, ein Doppelklick oder die `Enter`-Taste (ab drei Punkten) schließt die Form.
   * **Kreis:** Klicken Sie den Mittelpunkt an, und ziehen Sie den Radius auf.
   * **Fächer:** Klicken Sie den Mittelpunkt an, und ziehen Sie Richtung und Radius für ein 90°-Kreissegment auf.
   * Mit `Esc` oder **„Abbrechen“** verwerfen Sie die laufende Zeichnung, mit **„Fertigstellen“** schließen Sie sie ab.
3. **Zone bearbeiten:** Klicken Sie die Zone in der Liste **„Definierte Zielzonen“** an, um Griffe auf der Arbeitsfläche anzuzeigen: Ziehen Sie Eckpunkte, Kantenmitten (fügt einen neuen Eckpunkt ein), Mittelpunkt, Radien oder Winkel. Vergeben Sie einen Namen, und stellen Sie den **„Zielfüllgrad“** ein, den angestrebten Flächenanteil der Zone beim Einpassen der Kacheln.
4. **Priorität festlegen:** Mit **„Priorität erhöhen“** und **„Priorität senken“** ordnen Sie die Zonen; mit **„Zone löschen“** entfernen Sie eine Zone.
5. **Zweige zuweisen:** Im Bereich **„Subbaum-Zuordnung“** weisen Sie jeden eingehängten Zweig fest einer Zone zu oder belassen ihn auf **„— Automatisch —“**.
6. **Auto-Placement ausführen:** Im Bereich **„Constraint-Solver & Auto-Placement“** ordnet **„Auto-Placement in Zone lösen“** alle Kacheln aufrecht in verschachtelten Schalen innerhalb der Zielzonen an. **„Neu-Einträge nachplatzieren“** setzt nur neu hinzugekommene Personen kollisionsfrei in die Nähe ihrer Verwandten, ohne das übrige Layout zu verändern.
7. **SVG-Masken importieren und exportieren:** Öffnen Sie den Bereich **„Erweitert: ComfyUI / SVG-Maske importieren & exportieren“**. Fügen Sie ein SVG-Snippet oder einen Pfad ein, und legen Sie mit **„SVG importieren“** neue Polygon-Zonen an. Mit **„SVG kopieren“** bzw. **„SVG speichern“** geben Sie alle Zonen als SVG-Maske aus.
8. **Prüfungen abarbeiten:** Nachplatzierte Karten tragen ein Prüfsymbol. Im Reiter **„Prüfungen“** (Bereich **„Offene Prüfungen“**) zentrieren Sie jede Karte, bestätigen sie einzeln als geprüft (die Position bleibt erhalten) oder schließen alle Einträge mit **„Alle erledigt“** ab. In der Werkzeugleiste zeigt **„⚠️ … offen zur Prüfung“** die Anzahl; ein Klick darauf hebt nur diese Karten hervor und blendet die übrigen ab (**Filter**), die Schaltfläche daneben springt schrittweise zur nächsten ungeprüften Person. Über die Markierungsfunktion an einer Karte setzen Sie sie bewusst wieder auf offen.
9. **Pins verwalten:** Kacheln, Subbaum-Container und Verbindungslinien können Sie mit dem Pin-Symbol fixieren. Der Bereich **„Fixierte Elemente (Pins)“** im Reiter **„Prüfungen“** listet alle Fixierungen: **„Entpinnen“** hebt eine einzelne auf, **„Alle entpinnen“** alle gleichzeitig. Die aktuelle Lage bleibt dabei erhalten.

#### Was ist das Ergebnis?
Ihr Schaubild folgt den gewünschten Formen. Von Hand gesetzte (gepinnte) Elemente bleiben beim Auto-Placement unverändert, und neu ergänzte Personen werden nie unbemerkt platziert, sondern zur Kontrolle vorgemerkt.

---

### 2.4.8 Feinsteuerung: Wegpunkte, Ebenen, Andocken & Harmonisierung

#### Was macht die Funktion?
Für den letzten Schliff erlaubt das Design Studio Eingriffe in Verbindungslinien, Generationsebenen, Geschwistergruppen und die Kachelgröße. Alle Eingriffe lassen sich mit `Strg + Z` rückgängig machen und mit `Strg + Y` bzw. `Strg + Umschalt + Z` wiederholen ([Tastaturkürzel](#35-tastaturkürzel-referenz)).

#### Wie bediene ich sie?
1. **Verbindungslinien mit Wegpunkten formen:** Klicken Sie eine Verbindungslinie an; sie wird als **„Verbindungslinie“** mit dem Routing-Modus **„A*-Routing“** (global) oder **„Lokal“** angezeigt.
   * **Wegpunkt setzen:** Klicken und ziehen Sie auf der Linie, um einen Knickpunkt einzufügen; ziehen Sie ihn, um ihn zu verschieben.
   * **Wegpunkt entfernen:** Wählen Sie ihn per Klick aus, und drücken Sie `Entf` bzw. `Rücktaste`, oder nutzen Sie Doppelklick bzw. `Alt` + Klick.
   * **Zurücksetzen:** **„Wegpunkte zurücksetzen“** oder ein Doppelklick auf die Linie stellt den automatischen Verlauf wieder her.
   * **Fixieren:** Mit dem Pin-Symbol schützen Sie den Verlauf vor automatischem Umrouten.
2. **Trunk- und Bus-Griffe:** Waagerechte Stamm- und Sammellinien ziehen Sie nach oben oder unten, senkrechte Abschnitte nach links oder rechts. Sie rasten an Fluchtlinien ein; mit gedrückter `Alt`-Taste deaktivieren Sie das Einrasten. Ein Doppelklick setzt den Griff zurück.
3. **Globales Routing:** Das globale **A*-Routing** berechnet alle Linien gemeinsam und hält den eingestellten **„Linien-Abstand zu Kacheln“** sowie den **„Abstand paralleler Linien“** ein (Reiter **„Zonen“**, siehe [Abschnitt 2.4.2](#242-geschwistergruppen-track-routing-und-leitungsbrücken)). Die Anzeige unter der Linie nennt Routing-Modus, gesetzte Wegpunkte und erkannte Brücken.
4. **Ebenen-Abstände:** Blenden Sie mit **„▤ Ebenen“** das Generationen-Raster ein. Ziehen Sie eine Ebene vertikal, oder vergrößern bzw. verringern Sie den Abstand zur darüberliegenden Ebene schrittweise; über die Zurücksetzen-Schaltfläche (mit Angabe der Abweichung in Pixeln) kehren Sie zum Standard zurück. Sub-Ebenen dürfen übereinandergeschoben werden. Mit den Schaltflächen an einer Gruppe verschieben Sie sie samt angedocktem Verbund eine Ebene weiter oder zurück.
5. **Gruppen andocken und lösen:** Mit den Andock-Schaltflächen an der Gruppe verbinden Sie sie links oder rechts mit der Nachbargruppe oder -kachel; mit der Schaltfläche zum Lösen trennen Sie sie wieder aus dem angedockten Verband.
6. **Gruppen-Trennwerkzeug:** Aktivieren Sie **„✂️ Trennen“**, um Zielstellen zwischen den Kacheln einzublenden. Sie können eine Gruppe vor oder nach einer Kachel auftrennen, eine einzelne Kachel herauslösen, aufgetrennte Geschwister wieder zusammenführen oder die Kinder nach Ehepartnern (**[I]** / **[II]**) gruppieren. `Esc` beendet das Werkzeug.
7. **Kacheln ausblenden und einblenden:** Über die Schaltfläche an der Kachel blenden Sie eine Person im aktuellen Design aus. Die Schaltfläche **„👁️ … ausgeblendete Kachel(n) wiederherstellen“** blendet alle wieder ein. Die Person bleibt in der Datenbank unverändert.
8. **Kachel-Harmonisierung:** Im Inspektor-Reiter **„Kacheln“** (Bereich **„Maßstab & Kachel-Harmonisierung“**) hält **„Einheitliche Kachelgröße über Subbäume“** Größe und Profil zwischen Master und allen Zweigen einheitlich; ausgeschaltet passen Sie jeden Zweig frei an. **„Min. Namensgröße (px)“** garantiert eine lesbare Schriftgröße der Namen, auch bei dichter Packung.

#### Was ist das Ergebnis?
Sie erhalten ein sauber geführtes, individuell nachjustiertes Schaubild, dessen manuelle Eingriffe bei späteren automatischen Berechnungen erhalten bleiben (sofern fixiert).

### 2.4.9 Tafel-Composer: Mehrstamm-Wandposter & Stamm-Tafeln

#### Was macht die Funktion?
Mit dem **Tafel-Composer** setzen Sie große Stammbäume mit vielen Ästen auf einem einzigen Wandposter (z. B. DIN A0) zusammen. Jeder ausgelagerte Stamm lässt sich neben **Inline** und **Kapsel** auch als eigenständige **Stamm-Tafel (`detached_panel`)** ohne gekreuzte Verbindungslinien zwischen Übersicht und Tafel darstellen.

#### Wie bediene ich sie?
1. Lagern Sie die gewünschten Stämme über **`🌿 Stämme`** oder direkt an der Personenkachel als Sub-Baum aus.
2. Öffnen Sie in der Werkzeugleiste **`🧩 Tafel-Composer`**:
   * Klicken Sie auf **`🧩 Alle Stämme als Tafel`** (oder stellen Sie einzelne Zweige direkt über den Button **`🧩 Tafel`** um). Im Übersichts-Stammbaum erscheint jeweils eine blaue Verweis-Kapsel (**STAMM-TAFEL**), während der vollständige Zweig als eigenes gerahmtes Poster-Panel mit Zweigfarbe liegt.
   * Schalten Sie bei Bedarf **„Übersichts-Stammbaum (Master) anzeigen“** aus, um ausschließlich die Stamm-Tafeln nebeneinander zu drucken.
   * Aktivieren Sie **„QR-Anker auf Stamm-Tafeln drucken“**, um in jeder Tafel-Kopfzeile einen offline erzeugten Vektor-QR-Code (`#rel=<Henry-Code>`) einzubetten (URL synchron mit *Teilen & Mobil*).
   * Ordnen Sie alle nicht angepinnten Tafeln mit einem Klick über **`📐 Stämme auf Tafel anordnen (Auto-Grid)`** überlappungsfrei an.
3. Exportieren Sie das fertige Gesamtposter über **`🖨️ Grafik-Export`** als SVG, PDF, PNG oder JPG.

---

## 2.5 GEDCOM-Import & 3-Wege-Datenabgleich

### 2.5.1 GEDCOM-Dateien importieren: Neues Projekt vs. Ersetzen

#### Was macht die Funktion?
Importiert Familiendaten aus anderen Genealogie-Programmen (z. B. Ahnenblatt, Ancestry, MyHeritage, FamilySearch) über das universelle [GEDCOM-Format](#glossar-gedcom) – unterstützt werden **GEDCOM 5.5, 5.5.1, 5.5EL, 5.5.5 und 7.0.x** (`.ged` / `.gedcom`) sowie komprimierte **GEDZIP-Archive (`.gdz`)** mit automatischer Zeichensatz-Erkennung (UTF-8, UTF-16, Windows-1252, ANSEL).

#### Wie bediene ich sie?
1. Klicken Sie oben rechts auf **„GEDCOM-Datei importieren“**.
2. Wählen Sie Ihre `.ged`-, `.gedcom`- oder `.gdz`-Datei auf der Festplatte aus.
3. Der Import-Assistent fragt Sie nach dem gewünschten Modus:
   * **Neues Projekt anlegen (eigener Stammbaum):** Ihr aktueller Stammbaum bleibt unangetastet; es wird ein komplett neues Projekt mit dem Dateinamen erzeugt.
   * **Aktiven Stammbaum komplett ersetzen:** Löscht alle Einträge im aktuellen Baum und lädt die neue Datei ein (nur empfohlen bei vollständigen Neuübernahmen).
4. Bestätigen Sie die Auswahl.

> [!WARNING] Keine automatische Sicherung beim Ersetzen
> Vor dem Import im Modus **„Aktiven Stammbaum komplett ersetzen“** legt LineageGraph **keine** automatische Sicherung an; die bestehenden Daten gehen unwiderruflich verloren. Legen Sie vorher unter **„⚙️ Einstellungen“** mit **„Backup jetzt erstellen“** eine manuelle Sicherung an ([Abschnitt 1.6](#16-speicherort-netzlaufwerke-backups--datumsformat)). Im Modus **„Neues Projekt anlegen“** besteht dieses Risiko nicht.

#### Was ist das Ergebnis?
Alle Personen, Familien (inkl. nicht-ehelicher Partnerschaften), Eltern-Kind-Verknüpfungen (inkl. Abstammungsart), Mehrfachnamen, Ereignisse, Negativaussagen (`NO`), Assoziationen, externe IDs, Datenschutz-Flags (`RESN`) und Notizen werden vollständig eingelesen.

---

### 2.5.2 Der intelligente Abgleich-Assistent (Staging & Erkennung)

#### Was macht die Funktion?
Wenn Sie bereits Daten erfasst haben und eine aktualisierte Datei eines Verwandten erhalten, analysiert der Assistent vor dem Import alle Unterschiede, ohne Ihre Datenbank zu verändern.

#### Wie bediene ich sie?
1. Wählen Sie im Import-Assistenten den Modus **„In bestehenden Stammbaum einpflegen (Update / Merge)“**.
2. Klicken Sie auf **„Abgleich & Vorschau laden...“**.
3. Das System vergleicht Personen anhand von Kennungen, Namen und Lebensdaten und berechnet eine prozentuale Übereinstimmungsquote (Match-Confidence).

#### Was ist das Ergebnis?
Sie erhalten eine übersichtliche Statistik:
* Wie viele Personen wurden zweifelsfrei wiedererkannt (*Gemappt*).
* Wie viele Personen sind komplett neu (*Neu*).
* An wie vielen Stellen gibt es abweichende Angaben (*Konflikte*).

---

### 2.5.3 Differentieller 3-Wege-Merge mit Konfliktlösung

#### Was macht die Funktion?
Beim [3-Wege-Merge](#glossar-3-wege-merge) haben Sie die volle Kontrolle über jedes einzelne Datenfeld: Weicht ein Geburtsdatum oder Sterbeort ab, entscheiden Sie per Mausklick, ob Ihr bisheriger Datenbankwert oder die Angabe aus der Importdatei übernommen werden soll.

#### Wie bediene ich sie?
1. Nutzen Sie die Filter-Reiter: *„Nur mit Konflikten“* oder *„Neue Personen“*.
2. In der Vergleichstabelle sehen Sie links Ihren aktuellen Datenbankwert und rechts den Wert aus der Datei.
3. Schalten Sie den Auswahl-Schalter pro Feld einfach auf **„DB“** oder **„Import“**.
4. Nutzen Sie Sammelknöpfe wie *„Alle Importwerte übernehmen“*, um den Vorgang zu beschleunigen. *(Hinweis: In der Datenbank als **Gesperrt (`RESN: LOCKED`)** markierte Personen bleiben standardmäßig auf **DB** und werden von Sammel-Übernahmen automatisch geschützt.)*
5. **Zusatzattribute & Notizen:** Legen Sie fest, wie weitere Angaben (z. B. Beruf, Religion, Notizen) behandelt werden: **„DB beibehalten“** schützt Ihren Bestand, **„Überschreiben (Standard)“** ersetzt ihn durch die Importwerte, **„Anhängen (Append)“** ergänzt die Importwerte zu Ihren vorhandenen Angaben. Bei als **Gesperrt** markierten Personen steht die Auswahl standardmäßig auf **„DB beibehalten“**.
6. **Falsche Zuordnung korrigieren:** Hat der Assistent zwei Personen irrtümlich gleichgesetzt, lösen Sie die Verbindung über **„Zuordnung lösen (als neu anlegen)“**. Die Person aus der Datei wird dann als neue Person angelegt.
7. Bei neuen Personen können Sie einzelne Personen abwählen, falls diese nicht importiert werden sollen. **„Alle neuen Personen auswählen“** wählt alle wieder aus.
8. **Vorab sichern:** Der 3-Wege-Merge legt **keine** automatische Sicherung an. Erstellen Sie zuvor unter **„⚙️ Einstellungen“** mit **„Backup jetzt erstellen“** eine manuelle Sicherung ([Abschnitt 1.6](#16-speicherort-netzlaufwerke-backups--datumsformat)).
9. Klicken Sie auf **„Zusammenführung jetzt ausführen“**.

> [!WARNING] Keine automatische Sicherung beim 3-Wege-Merge
> Im Unterschied zum Zusammenführen einzelner Personen ([Abschnitt 2.7.6](#276-datenbankbereinigung--selektiver-personen-merge)) erstellt LineageGraph vor dem **3-Wege-Merge** **keine** automatische Sicherheitskopie. Sichern Sie Ihren Stammbaum daher vorab manuell mit **„Backup jetzt erstellen“**.

#### Was ist das Ergebnis?
Die Zusammenführung wird atomar ausgeführt. Eine Erfolgsübersicht zeigt Ihnen genau, wie viele Personen aktualisiert, neu angelegt und wie viele bestehende Elternverbindungen geschützt wurden.

---

## 2.6 Export-Center & Chronik-Erstellung

### 2.6.1 GEDCOM-Teilmengen exportieren

#### Was macht die Funktion?
Erzeugt standardkonforme **GEDCOM-7.0-Dateien** (`.ged` oder komprimiertes **GEDZIP-Archiv `.gdz`**) zur Weitergabe an andere Forscher – wahlweise als Gesamtexport oder als gezielter Teilausschnitt inklusive aller GEDCOM-7.0-Strukturen (Mehrfachnamen, Ereignisse, Assoziationen, externe IDs, `RESN`, Geschlecht `X` und nicht-eheliche Partnerschaften `1 NO MARR`).

#### Wie bediene ich sie?
1. Wechseln Sie in das Modul **„📦 Export“** und wählen Sie den Reiter **„GEDCOM 7.0 / GEDZIP“**.
2. Wählen Sie das gewünschte **Ausgabeformat**:
   * **GEDCOM 7.0 (`.ged`):** Standard-UTF-8-Textdatei nach aktueller GEDCOM-7.0-Spezifikation.
   * **GEDZIP 7.0 Archiv (`.gdz`):** Komprimiertes GEDZIP-Paket mit eingebetteter `gedcom.ged`.
3. Wählen Sie den gewünschten Umfang:
   * **Gesamter Stammbaum:** Exportiert alle Daten.
   * **Alle Nachkommen eines Eintrags:** Exportiert eine Person samt Nachkommenschaft (optional inklusive Partner).
   * **Alle Vorfahren eines Eintrags:** Exportiert die reine Ahnenlinie einer Person nach oben.
   * **Ausgewählte Personenliste:** Ermöglicht das Zusammenstellen einer individuellen Personenliste.
4. Prüfen Sie die Export-Statistik und klicken Sie auf **„GEDCOM-Datei exportieren...“**.

#### Was ist das Ergebnis?
Eine saubere, GEDCOM-7.0-konforme `.ged`- oder `.gdz`-Datei wird an Ihrem Wunschort abgespeichert.

---

### 2.6.2 Tabellen-Export als CSV für Excel

#### Was macht die Funktion?
Exportiert Ihre Personendaten in eine Tabellendatei, die sich direkt und ohne Zeichensatzfehler in Microsoft Excel, Apple Numbers oder LibreOffice öffnen lässt.

#### Wie bediene ich sie?
1. Wählen Sie im Export-Modul den Reiter **„Tabellen-Export (CSV)“**.
2. Wählen Sie das Trennzeichen: Für den deutschsprachigen Raum wird **Semikolon ( ; )** empfohlen.
3. Lassen Sie den Haken bei **„UTF-8 BOM einschließen“** aktiviert, damit Umlaute in Excel sofort fehlerfrei dargestellt werden.
4. Prüfen Sie die Vorschau und klicken Sie auf **„CSV-Datei exportieren...“**.

#### Was ist das Ergebnis?
Eine formatierte `.csv`-Datei mit aufgelösten Klarnamen für Eltern und Partner wird erzeugt.

---

### 2.6.3 Stammbaum-Bilder exportieren (PNG / JPG / SVG)

#### Was macht die Funktion?
Exportiert Ihren gestalteten Design-Stammbaum als gestochen scharfe Bilddatei für den Posterdruck oder als verlustfreie [Vektorgrafik (SVG)](#glossar-svg).

#### Wie bediene ich sie?
1. Wählen Sie den Reiter **„Design Mode Bild (PNG / JPG / SVG)“**.
2. Wählen Sie Ihren zuvor im Design-Modus gespeicherten Zustand aus.
3. Legen Sie fest, ob das **Hintergrundbild** und das **Ebenenraster** mitgedruckt werden sollen.
4. Wählen Sie das Format:
   * **PNG:** Mit transparentem Hintergrund (ideal für Collagen).
   * **JPG:** Mit klassisch weißem Hintergrund.
   * **SVG:** Reine Vektordatei (beliebig vergrößerbar ohne Qualitätsverlust).
5. Wählen Sie die Auflösung: **2x (Druckqualität / High-Res)** liefert gestochen scharfe Ausdrucke für große Wandplakate.
6. Klicken Sie auf **„Bilddatei exportieren“**.

#### Was ist das Ergebnis?
Eine druckreife Bilddatei in brillanter Auflösung.

---

### 2.6.4 Druckfertige Buchchroniken mit LaTeX erzeugen

#### Was macht die Funktion?
Für höchste buchbinderische Ansprüche: Generiert ein sauber gegliedertes, mehrseitiges Familienbuch im modernen **2+1-Dateimodell** für das Schriftsatz-System [LaTeX](#glossar-latex) (`pdfLaTeX` und `LuaLaTeX`) – inklusive optionalem Vorfahren-Kapitel, Stamm-Übersichtstabelle, Generationeneinrückung, Genealogie-Symbolen (`*`, `†`, `≈`, `⚭`, `⚮`, `⚯`), intelligenter Namensnormalisierung (Geburts-, Ehe-, Hof-/Genannt- und Rufnamen sowie Namenspräfixe `SPFX`), konfigurierbaren Eltern- und Stamm-Kürzel-Hinweisen sowie automatischem Personen- und Ortsregister (`\index` / `imakeidx`).

Das **2+1-Modell** trennt automatisch generierte Daten strikt von Ihren eigenen Texten:
* **Ihr Master-Dokument (Standard: `main.tex`, beliebiger Dateiname erkannt):** Enthält Seitenspiegel, Dokumentklasse (`scrbook`, `scrartcl`, `article`), Schriftwahl und Register-Setup. LineageGraph erkennt auch umbenannte Master-Dateien im Buchordner (z. B. `familienbuch.tex`) automatisch und schützt alle vorhandenen Master-Dokumente dauerhaft vor Überschreiben. Über den Dialog **„Starter-Projekt (Master .tex) anlegen…“** generiert LineageGraph auf Wunsch eine sofort kompilierbare Master-Datei unter frei wählbarem Dateinamen (für `pdfLaTeX` oder `LuaLaTeX`).
* **`texte/intros/intro_<stamm-name>.tex` (Ihre eigenen Kapitel-Einleitungen):** Optionale Vorworte zu beliebigen Stämmen. Beim ersten Anlegen über LineageGraph wird in der ersten Zeile ein unsichtbarer Kommentar-Anker (`% lg-anchor: <ID>`) geschrieben – benennen Sie einen Stamm später um, findet LineageGraph Ihre Intro-Datei automatisch weiter, ohne sie zu überschreiben.
* **`export/` (Automatisch synchronisierte Ausgabe):**
  * `export/lineagegraph-format.tex`: Konfliktfreie `\providecommand`-Makros inkl. ausführlich kommentierter Zeilenabstands-Multiplikatoren (`\lgSepDeeperFactor`, `\lgSepSameFactor`, `\lgSepShallowerFactor`, `\lgSepMarriageFactor`) zur optionalen Feinanpassung in Ihrem Buchprojekt.
  * `export/stammfolge.tex`: Die Buchgliederung mit optionaler Stamm-Übersicht, Einbindung vorhandener Intro-Dateien (wahlweise mit anschließendem Seitenumbruch oder Fließübergang) und allen ausgewählten Stamm-Kapiteln.
  * `export/stammbaum/stamm_*.tex`: Modulare Kapiteldateien (`stamm_vorfahren.tex`, `stamm_hauptstamm.tex`, `stamm_<code_slug>.tex`).

#### Wie bediene ich sie?
1. Wählen Sie den Reiter **„Druckformat (LaTeX)“**.
2. Wählen Sie unter **„Datenquelle & Linienführung“** Ihren Ausgangspunkt (**Stammahn**, gespeicherter Arbeitsstand aus dem **Design Studio** oder **Andere Linie**), die Linienführung (*Patrilinear*, *Matrilinear*, *Ältester Zweig*) und die gewünschte Generationstiefe. Alle Einstellungen werden automatisch pro Stammahn in Ihrem Projekt gespeichert.
3. Verwalten Sie im Bereich **„Stämme & Substämme“** optional die zu exportierenden Zweige, vergeben Sie Namen und Kürzel (`short_code`) oder legen Sie direkt per Klick eigene Intro-Dateien (`texte/intros/...`) an.
4. Öffnen Sie **„⚙️ Erscheinungsbild & Textmaske“**, um eine Vorlage zu wählen oder Darstellung, Namensregeln, Felder, Register und optional eigene AST-Masken einzurichten – alle Optionen dieses Dialogs sind detailliert in [Kapitel 2.6.4.1](#2641-erscheinungsbild--textmaske-latex-im-detail) beschrieben.
5. **Buchverzeichnis synchronisieren (empfohlen):** Wählen Sie Ihren Projektordner:
   * LineageGraph erkennt automatisch, ob bereits eine (auch umbenannte) Master-`.tex`-Datei vorhanden ist. Falls noch keine existiert, erstellen Sie sie bequem unter beliebigem Dateinamen über **„Starter-Projekt (Master .tex) anlegen…“**.
   * Starten Sie den **Sync nach `export/`**: Neue oder aktualisierte Dateien unter `export/` werden geschrieben; optional werden nicht mehr benötigte `stamm_*.tex`-Dateien bereinigt. Ihre Master-Datei und Ihre Dateien in `texte/intros/` bleiben unangetastet. Aus Sicherheitsgründen beschreibt LineageGraph dabei ausschließlich gültige `.tex`-Dateien innerhalb des gewählten Zielordners. Alternativ nutzen Sie den **Einmal-Export** für ein eigenständiges Gesamtpaket.

#### Was ist das Ergebnis?
Ein klar strukturiertes, beliebig oft aktualisierbares LaTeX-Buchprojekt, bei dem Sie nach Ergänzungen im Stammbaum lediglich `export/` neu synchronisieren und Ihr Buch erneut als PDF setzen.

---

#### 2.6.4.1 Erscheinungsbild & Textmaske (LaTeX) im Detail

Über die Schaltfläche **„⚙️ Erscheinungsbild & Textmaske“** öffnen Sie das Konfigurationsmodal für den Satz Ihres Familienbuchs. Es steuert sowohl das visuelle Erscheinungsbild als auch den genauen Inhalt jedes Personen- und Partnereintrags.

##### 1. Fensteraufbau & Live-Vorschau
* **Linke Spalte:** Enthält alle Einstellungen (Vorlagen, Satzmaße, Buch-Elemente sowie Standard- oder Experten-Modus).
* **Rechte Spalte (Live-Vorschau):** Zeigt jede Änderung sofort an einem realistischen Beispiel-Familienauszug (inkl. Rufname, Hofname, Doppelname, Mehrfachehe und nicht-ehelicher Verbindung) und übernimmt automatisch das in den App-Einstellungen gewählte **Datumsformat**. Über den Umschalter oben rechts wechseln Sie jederzeit zwischen **Visueller Vorschau** (gerendertes Buchblatt) und **LaTeX-Quelltext** (`\genealogieEintrag`, `\genealogieEhe`, `\lgIndexPerson`).

##### 2. Vorlagen-Management
* **Eingebaute Standard-Vorlagen:** Wählen Sie fertige Stilprofile, darunter das besonders umfangreiche Familienbuch-Preset **„Familienbuch (Alternativnamen & DIN-Register)“** (Kapitälchen-Nachnamen, genealogische Alternativnamen, Eltern-Hinweis für alle Einträge, führendes Scheidungssymbol mit Semikolon-Trenner und DIN-5007-Register).
* **Eigene Vorlagen:** Über den Namen, **Speichern**, **Neu anlegen (`➕`)** und **Löschen (`🗑️`)** sichern Sie eigene Stilprofile dauerhaft in Ihrem Projekt, ohne eingebaute Vorlagen zu überschreiben.

##### 3. Genealogie-Satzmaße & Buch-Elemente
* **Generationeneinrückung (`em`):** Steuert den horizontalen Einzug pro Generationsebene.
* **Eintragsabstand (`em`):** Definiert den Basis-Zeilenabstand zwischen Einträgen. Feinanpassungen für tiefere, gleiche, rückspringende Generationen sowie Ehezeilen lassen sich über die kommentierten Multiplikatoren (`\lgSepDeeperFactor`, `\lgSepSameFactor`, `\lgSepShallowerFactor`, `\lgSepMarriageFactor`) in `export/lineagegraph-format.tex` steuern.
* **Generations-Badge:** Blendet pro Eintrag eine dezente Markierung wie `[Gen. 2]` ein.
* **Personen- & Ortsregister:** Schreibt automatisch `\lgIndexPerson`- und `\lgIndexPlace`-Einträge für `imakeidx`/`makeindex`. Das Personenregister sortiert streng nach **DIN 5007 Variante 2** (`ä→ae`, `ö→oe`, `ü→ue`, `ß→ss`), stellt Namenspräfixe (`SPFX`) nach dem Vornamen ein (`Scharffenstein!Karl von`), führt unbekannte Personen gesammelt unter `Unbekannt` am Ende und indiziert Personen mit abweichendem Ehenamen **doppelt** (unter Geburts- und Ehename).
* **Stamm-Übersichtstabelle:** Erzeugt am Anfang von `export/stammfolge.tex` eine kompakte Übersicht aller exportierten Stämme mit Seitenverweisen.
* **Stil der Stamm-Überschriften:** Wählen Sie zwischen *Mit Code & Stammvater* (z. B. `Dülmener Linie [12] — Name`) oder *Nur Stammname* (mit automatischem Fallback, falls kein Eigenname vergeben ist).
* **Übergang nach Intro-Dateien:** Legt fest, ob die eigentlichen Stamm-Einträge nach einer vorhandenen Kapitel-Einleitung auf einer neuen Seite beginnen (*Seitenumbruch vor den Einträgen*) oder direkt darunter weiterlaufen (*Fließend*).

##### 4. Modus-Umschalter: Standard-Modus vs. Experten-Modus (AST-Maske)
* Im **Standard-Modus** steuern Sie alle Angaben bequem über Dropdowns und Checkboxen; die zugrunde liegenden LaTeX-Masken werden automatisch erzeugt.
* Im **Experten-Modus** bearbeiten Sie die AST-Formatierungsmasken direkt. Wenn Sie dort manuelle Änderungen vornehmen und anschließend zurück in den Standard-Modus wechseln, schützt eine **Warnmeldung** Ihre manuellen Masken vor versehentlichem Überschreiben.

##### 5. Standard-Modus (alle 3 Sektionen im Überblick)

* **Ordnungscode & Namensdarstellung:**
  * *Code-Stil:* Eckige Klammern (`[121]`), Punkt (`121.`) oder ohne Code.
  * *Namensdarstellung:* *Nachname, Vorname*, *Vorname Nachname* oder *Nachname in Kapitälchen* (`\textsc{...}`).
  * *Alternativnamen (Ruf-, Hof-, Ehenamen & SPFX):* 3-stufiges Dropdown mit kontextsensitiver Erklärung direkt im Dialog:

  | Stufe | Stammperson | Ehepartner / Partner |
  | :--- | :--- | :--- |
  | **Aus** *(nur Primärname)* | Nur Primärname ohne Zusätze | Nur Primärname ohne Zusätze |
  | **Kompakt (Genealogisch)** | Kursiver Rufname, Spitzname in Anführungszeichen, `SPFX` normal vor Kapitälchen, Hofname (`gen.`), abweichende/Doppel-Ehenamen (`Ehename:` bzw. `verh.`) | Geburtsname + Ruf-/Spitz-/Hofname/`SPFX`, Vor-Ehen (`verw.`/`gesch.`), Doppel- und abweichende Ehenamen (`Ehename:`); klassische Übernahme des Stammnamens wird nicht redundant wiederholt |
  | **Ausführlich (Explizit)** | Identisch zu *Kompakt* | Wie *Kompakt*, nennt zusätzlich explizit die Übernahme des Stammnamens (`verh. …`) sowie ab 1976 einen beibehaltenen Geburtsnamen (`behält Geburtsnamen`) |

* **Personendaten im Eintrag:**
  * *Eltern-Hinweis (`Sohn/Tochter von …`):* 3-stufig wählbar — **Aus**, **Bei Mehrfachehe / unverheiratet** (nur zur eindeutigen Zuordnung) oder **Bei allen Einträgen**. Elternverweise nutzen stets die Geburtsnamen und erzeugen keine doppelten Registereinträge.
  * *12 einblendbare Feld-Optionen:* Lebensdaten (`*`, `†`), Taufe (`≈`), Beerdigung (`▭`), Beruf, Wohnort, Religion/Konfession, Kinderanzahl, Notizen, GEDCOM-ID (`XREF`), Implex-Verweis (Ahnenschwund mit Seitenzahl), Stamm-Fortführungsverweis (Sprungziel auf ausgelagerte Stämme) und Stamm-Kürzel (`short_code`).

* **Partner- & Ehepartner-Zeile:**
  * *Automatisches Symbol-Mapping:* Ehen werden automatisch mit `⚭` (bzw. `⚮` bei Scheidung) und nicht-eheliche Verbindungen (`1 NO MARR`) mit `⚯` ausgegeben.
  * *7 Optionen:* Lebensdaten des Partners, Beruf des Partners, Heiratsdatum & -ort *(nur Ehe, `⚭`)*, Scheidung *(nur Ehe, `⚮`)*, Trennung *(nur nicht-ehelich, `getr. …`)*, Stamm-Querverweis (falls der Partner selbst im Baum steht) sowie **Scheidungssymbol (`⚮`) führend (nur Ehe) & Semikolon-Trenner** (setzt `⚮` direkt an den Zeilenanfang geschiedener Ehen und trennt Partner-Lebensdaten per `;` von den gemeinsamen Ehedaten).

##### 6. Experten-Modus (AST-Masken-Editor)
* **Personeneintrag-Maske (3 Slots):** Getrennte Felder für Ordnungscode (`#3`), Name (`#4`) und Details (`#5`).
* **Partner- & Ehepartner-Maske:** Definiert das Layout jeder Partnerzeile (`{ehepartner}`).
* **Formatierungs- & Symbolleiste:** Ein-Klick-Formatierungen (`\textbf`, `\textit`, `\textsc`, `\underline`, `\newline`, `\quad`) sowie direkte Einfüge-Buttons für die Genealogie-Symbole `*`, `≈`, `⚭`, `⚮`, `⚯` und `†`.
* **Variablen- & Bedingungs-Popovers (`➕` / `⚡`):** Bieten alle verfügbaren Platzhalter — darunter `{name_formatiert}`, `{rufname}`, `{genannt_name}`, `{adelszusatz}`, `{ehenamen_zusatz}`, `{stamm_kuerzel}`, `{partner_name_formatiert}`, `{partner_namenszusatz}`, `{verbindung_symbol}`, `{partner_nichtehelich}`, `{trennung}` und `{trennungsdatum}` — sowie fertige Bedingungsbausteine (`{if ...}`, `{elseif ...}`, `{else}`, `{endif}`) und Kurzschreibweisen wie `{, ?beruf}`, `{, ?scheidung}` oder `{, ?trennung}`, die Trennzeichen nur bei vorhandenem Wert ausgeben.

---

#### 2.6.4.2 LaTeX-Dateien (.tex) öffnen und als PDF setzen (z. B. mit MiKTeX & TeXstudio)

##### Was ist eine .tex-Datei?
Eine Datei mit der Endung `.tex` ist ein Quelltextdokument für das professionelle Schriftsatz-System **LaTeX**. Im Unterschied zu Textverarbeitungsprogrammen wie Microsoft Word trennt LaTeX Inhalt und Gestaltung strikt voneinander: Das System berechnet Absätze, Schrifthierarchien, Umbrüche und Registereinträge nach präzisen typografischen Regeln.

Um aus Ihrem Export-Ordner ein fertiges, druckbares **PDF-Buch** zu erzeugen, benötigen Sie zwei kostenlose Werkzeuge:
1. Eine **TeX-Distribution** (der Compiler, der das PDF berechnet, z. B. **MiKTeX** oder **TeX Live**).
2. Einen **TeX-Editor** (Arbeitsumgebung mit Quelltext-Editor und PDF-Vorschau, z. B. **TeXstudio**).

##### Empfohlene Werkzeuge (Kostenlos & Open Source)

* **TeX-Distribution: MiKTeX**  
  * **Was ist das?** MiKTeX stellt die Compiler (`pdflatex`, `lualatex`, `makeindex`) sowie alle benötigten Schriftsätze und Formatierungspakete bereit.
  * **Bezugsquelle:** Kostenlos unter [miktex.org/download](https://miktex.org/download) (Windows, macOS, Linux).
  * **Besonderer Vorteil:** Fehlende LaTeX-Pakete werden beim ersten Übersetzen auf Wunsch automatisch nachinstalliert (*„Install missing packages on-the-fly“*).
* **TeX-Editor: TeXstudio**  
  * **Was ist das?** Komfortabler Editor mit Syntaxhervorhebung, Strukturansicht und integriertem PDF-Betrachter (Zwei-Wege-Synchronisation per `Strg + Klick`).
  * **Bezugsquelle:** Kostenlos unter [texstudio.org](https://www.texstudio.org/).

##### Schritt-für-Schritt-Anleitung: Von `main.tex` zum fertigen PDF

1. **Software einrichten (einmalig):**
   * Installieren Sie **MiKTeX** (empfohlen mit *„Install missing packages on-the-fly: Yes“*) und anschließend **TeXstudio**.
   * Falls Sie im Starter-Projekt **LuaLaTeX** gewählt haben, stellen Sie in TeXstudio unter *Optionen → TeXstudio konfigurieren → Erzeugen → Standard-Compiler* bei Bedarf auf **LuaLaTeX** um (für **pdfLaTeX** ist der Standard sofort einsatzbereit).
2. **`main.tex` in TeXstudio öffnen:**
   * Öffnen Sie **stets die Hauptdatei `main.tex`** in Ihrem Projektordner (**Datei → Öffnen…** oder `Strg + O`), **nicht** die einzelnen Dateien im Unterordner `export/`.
   * `main.tex` bindet automatisch `export/lineagegraph-format.tex` und `export/stammfolge.tex` ein, die wiederum Ihre vorhandenen Intro-Dateien aus `texte/intros/` und die Stammdateien aus `export/stammbaum/` nachladen.
3. **PDF und Personen-/Ortsregister erzeugen:**
   * Drücken Sie **`F5`** (*Erstellen und Anzeigen*). Beim ersten Lauf lädt MiKTeX fehlende Pakete ggf. nach.
   * **Tipp für Inhaltsverzeichnis & Register:** Starten Sie **`F5` 2–3 Mal** (bei aktiviertem Register nutzt die `main.tex` das Paket `imakeidx`, das bei Bedarf auch einen Index-Lauf anstößt – alternativ einmalig über *Werkzeuge → Index* in TeXstudio auslösen).
4. **Eigene Anpassungen & späteres Aktualisieren:**
   * Vorworte, Widmungen, Schriftarten oder Papierformat passen Sie direkt in `main.tex` an; Einleitungen zu einzelnen Stämmen schreiben Sie in `texte/intros/intro_<stamm-name>.tex`.
   * Feinanpassungen an den Zeilenabständen zwischen Einträgen oder nach Intro-Texten können bei Bedarf in `export/lineagegraph-format.tex` eingesehen oder in eigenen `\renewcommand`-Überschreibungen in `main.tex` gesetzt werden (so bleiben sie auch nach einem erneuten Sync aus LineageGraph erhalten).

##### Was ist das Ergebnis?
Im Ordner Ihrer `main.tex` entsteht eine druckfertige **`main.pdf`** mit Buchsatz, Inhaltsverzeichnis, Querverweisen, Personen-/Ortsregister und sauber aufgelösten genealogischen Symbolen – jederzeit per Knopfdruck nach einem Datenbank-Update erneuerbar.

---

### 2.6.5 Plattformübergreifendes Teilen & Mobil (iOS / Android / PWA)

#### Was macht die Funktion?
Der Reiter **„📱 Teilen & Mobil (iOS / Android)“** ist der empfohlene Hauptweg, um Ihren Stammbaum **plattformübergreifend, datenschutzkonform und interaktiv** auf **iPhone/iPad (iOS Safari), Android (Chrome, Edge, Samsung Internet, Firefox) und Desktop** zu teilen. Im Gegensatz zu einzelnen `.html`-Dateien wird die **iOS-Quick-Look-Skriptblockade** vollständig umgangen.

LineageGraph verschlüsselt Ihren exportierten Stammbaum clientseitig mit **AES-256-GCM** (Schlüsselableitung über **PBKDF2-SHA256** mit 310.000 Iterationen + Gzip-Kompression) in das kompakte Containerformat [`.lgview`](#glossar-lgview) und bietet zwei Verteilungswege mit identischem Funktionsumfang:
1. **Verschlüsselte `.lgview`-Datei (Zero-Server / Messenger & E-Mail):** Sie verschicken die verschlüsselte Datei über einen beliebigen Kanal (z. B. WhatsApp, Signal, Threema, E-Mail, AirDrop oder Cloud) zusammen mit dem Link zur kostenlosen, **datenlosen Zero-Knowledge-Viewer-PWA** (`https://dryanwhitney-hub.github.io/LineageGraph/viewer/`). Familiendaten liegen zu keinem Zeitpunkt auf einem Server.
2. **Statisches Web-Paket (`.zip` für eigenes Hosting):** Sie exportieren die komplette Viewer-PWA zusammen mit Ihrer verschlüsselten `tree.lgview` als fertiges `.zip`-Archiv zum Hochladen auf eigenen Webspace, GitHub Pages oder Cloudflare Pages – für ein **1-Klick-Erlebnis** per Link.

---

#### 2.6.5.1 Der Export-Vorgang Schritt für Schritt (2-Stufen-Workflow)

Die Oberfläche trennt bewusst zwischen **Vorschau-Einstellungen** (links auf der Seite, sofort rechts sichtbar) und **Versand-/Sicherheitsparametern** (im kompakten Export-Modal erst beim Speichern):

##### Stufe 1: Inhalt & Vorschau in der Seitenleiste vorbereiten
1. Öffnen Sie im Export-Center den Reiter **„📱 Teilen & Mobil (iOS / Android)“**.
2. **Stammahn wählen:** Wählen Sie oben links einen definierten Stammahn (oder klappen Sie *„Andere Person aus Datenbank auswählen“* auf). Alle definierten **Stammfarben** werden automatisch übernommen.
3. **Datenschutz-Stufe für lebende Personen festlegen (DSGVO-Schutz im Familienkreis):**
   * Für **alle drei Auswahlmöglichkeiten** zeigt LineageGraph direkt im Auswahlfeld sowie im Statushinweis darunter die exakte Anzahl der **potenziell zu schützenden Personen** an; eine aufklappbare **📖 Legende** erläutert zudem die 100-Jahre-Regel und die Wirkung jeder Stufe:
   * **Lebende datensparsam *(Empfohlen)*:** Personen ohne Sterbedatum, die jünger als 100 Jahre sind (bzw. geschätzt noch leben), werden nur mit **Vor- und Nachname** angezeigt – exakte Geburts-/Taufdaten, Wohnorte, Berufe und Notizen werden entfernt.
   * **Lebende anonymisiert:** Lebende Personen erscheinen neutral als *„Lebende Person“* ohne personenbezogene Details.
   * **Vollständig:** Exportiert alle Daten unverändert (inkl. deutlichem Hinweis auf die Anzahl ungeschützter potenziell lebender Personen — nur für den engsten Familienkreis empfohlen).
4. **Event-Deployment & Ablaufzeit *(optional, z. B. für Familientreffen)*:**
   * **Standard (dauerhaft offline speicherbar):** Empfohlen für dauerhafte `datensparsam`- oder `anonymisiert`-Exporte.
   * **Event-Modus mit Ablaufdatum (`until_expiry`):** Ideal, wenn Sie während eines Familientreffens vorübergehend den vollen Datenbestand freigeben möchten. Schlüssel und Baum bleiben bis zum gewählten Datum auf den Gäste-Geräten zwischengespeichert (externe QR-Kamera-Scans funktionieren ohne erneute Passworteingabe) und werden danach automatisch aus `IndexedDB` und dem Service-Worker-Cache entfernt. Der persönliche *„Mein Einstieg“*-Anker bleibt erhalten.
   * **Strenger RAM-Only-Modus (`ram_only`):** Speichert weder Baum noch Schlüssel im Browser- oder Service-Worker-Cache. Beim Schließen des Tabs werden alle Daten sofort verworfen; externe QR-Kamera-Scans fragen das Passwort erneut ab.
   * *Manipulationsschutz:* Ablaufdatum und Speichermodus liegen sowohl im Header als auch **AES-256-verschlüsselt** in den Nutzdaten.
5. **Titel & optionales Hintergrundbild:** Passen Sie den deutschen/englischen Titel an und hinterlegen Sie bei Bedarf ein Hintergrundbild (z. B. Familienwappen) samt Deckkraft-Regler.
6. **Live-Vorschau prüfen:** Rechts sehen Sie den fertigen PWA-Viewer live im **Desktop-** oder **Mobile-Modus** (Hoch- und Querformat) – inklusive Stammfarben, Klick-Verhalten, Suche, *Mein Einstieg* und *Verwandtschafts-Finder*.

##### Stufe 2: Verschlüsseln & Speichern im Export-Modal
6. Klicken Sie links auf **„🔒 Verschlüsselte .lgview-Datei speichern“** oder **„🌐 Statisches Web-Paket (.zip) speichern“**. Es öffnet sich das **Export-Modal**:
   * **Familien-Passwort (AES-256-GCM):** Vergeben Sie ein gemeinsames Familien-Passwort oder erzeugen Sie über den Würfel-Button (**🎲**) eine gut tippbare, **internationale ASCII-Passphrase** ohne Umlaute (z. B. `Amber-River-482`), die auch von internationalen Familienzweigen auf jeder Smartphone-Tastatur problemlos eingegeben werden kann.
   * **Ersteller, Kontakt & Viewer-Basis-URL *(verschlüsselt im Export)*:** Pflegen Sie optional Ihren Namen, eine Mobil-/Messenger-Nummer, Ihre E-Mail-Adresse, die Viewer-Basis-URL (Standard: `https://dryanwhitney-hub.github.io/LineageGraph/viewer/`) sowie ob das **Rückmeldeformular** angeboten werden soll. Diese Angaben werden lokal in LineageGraph gemerkt und **AES-256-verschlüsselt** in der Datei abgelegt – sie erscheinen niemals als Klartext in URL-Parametern!
7. Klicken Sie auf **„🔒 Verschlüsseln & speichern“** und wählen Sie den Speicherort.
8. **Einladungstext (Link & Anleitung) kopieren *(optional)*:** Über **„📋 Einladungstext (Link & Anleitung) kopieren“** erhalten Sie eine neutrale, versandfertige Kurzanleitung mit Viewer-Link für Messenger oder E-Mail. Über das **👁️**-Symbol daneben lässt sich der exakte Text vorab einsehen und bei Bedarf individuell anpassen; nach dem Speichern einer `.lgview`-Datei erinnert zudem ein direkter Hinweis im Erfolgsbanner an diese Option.
   > **Sicherheitshinweis:** Senden Sie das Familien-Passwort aus Datenschutzgründen idealerweise getrennt (z. B. in einer zweiten Nachricht oder mündlich) – es wird **niemals** als URL-Parameter in den Link eingebettet.

---

#### 2.6.5.2 Umgang mit der `.lgview`-Datei (iOS, Android & Desktop)

Da die zentrale Viewer-PWA **keine Familiendaten speichert**, bringt jeder Empfänger die erhaltene `.lgview`-Datei lokal mit. Alle Daten werden ausschließlich im Arbeitsspeicher des Endgeräts entschlüsselt und auf Wunsch lokal im Browser (`IndexedDB`) zwischengespeichert:

* **Apple iPhone & iPad (iOS Safari):**
  1. Tippen Sie im Messenger (z. B. WhatsApp, Signal) oder in Ihrer E-Mail-App auf die empfangene **`.lgview`-Datei** und wählen Sie über das Teilen-Symbol **„In Dateien sichern“** (z. B. unter *Downloads*).
  2. Öffnen Sie den Link zum **LineageGraph Viewer** in **Safari**.
  3. Tippen Sie auf **„📂 Stammbaum-Datei (.lgview) öffnen“**, wählen Sie die gesicherte Datei aus und geben Sie das Familien-Passwort ein.
  4. **Komfort & Offline-Modus:** Lassen Sie **„Auf diesem Gerät merken“** aktiviert (speichert einen nicht-exportierbaren WebCrypto-Schlüssel lokal in `IndexedDB`) und fügen Sie die Seite über *Teilen → Zum Home-Bildschirm* hinzu. Ab dem zweiten Öffnen startet der Stammbaum per **1 Tipp** – und funktioniert dank Service Worker danach auch **komplett offline** (z. B. im Flugmodus oder bei Familientreffen ohne Empfang).
* **Android (Chrome, Edge, Samsung Internet, Firefox):**
  1. Speichern Sie die empfangene **`.lgview`-Datei** auf dem Gerät (bei Messengern landet sie meist automatisch unter *Downloads* / *Dokumente*).
  2. Öffnen Sie den Viewer-Link im Browser, tippen Sie auf **„📂 Stammbaum-Datei (.lgview) öffnen“** (der Dateiauswahl-Dialog akzeptiert `.lgview`-Dateien auf allen Android-Versionen ohne MIME-Sperre) und geben Sie das Passwort ein.
  3. **Android-Pluspunkt (`share_target`):** Tippen Sie im Browser-Menü auf **„App installieren“ / „Zum Startbildschirm hinzufügen“**. Danach können Sie künftige `.lgview`-Dateien direkt aus einem Messenger oder Dateimanager über **Teilen → LineageGraph Viewer** in einem Schritt öffnen!
* **Desktop (Windows, macOS, Linux):**
  1. Öffnen Sie den Viewer-Link in Edge, Chrome, Safari oder Firefox.
  2. Ziehen Sie die `.lgview`-Datei einfach per **Drag & Drop** ins Browserfenster (oder nutzen Sie den Öffnen-Button) und geben Sie das Passwort ein.
* **Mehrere getrennte Stammbäume gleichzeitig nutzen:**
  * Die zentrale Viewer-PWA speichert mehrere unterschiedliche `.lgview`-Stammbäume sauber getrennt (jeweils anhand einer eigenen `treeId`, mit eigenem Schlüssel und eigenem *Mein Einstieg*). Über **„Sperren“** bzw. die Liste *„Gespeicherte Stammbäume auf diesem Gerät“* können Empfänger jederzeit zwischen z. B. mütterlicher und väterlicher Linie wechseln oder einzelne Bäume wieder vom Gerät entfernen.

---

#### 2.6.5.3 Umgang mit dem Statischen Web-Paket (`.zip`) für eigenes Hosting

Wenn Sie eigenen Webspace, GitHub Pages, Cloudflare Pages oder Netlify nutzen und Ihrer Familie ein **1-Klick-Erlebnis ohne Dateiauswahl** bieten möchten:

1. **Entpacken:** Entpacken Sie die aus LineageGraph gespeicherte `.zip`-Datei. Sie enthält alle notwendigen statischen Dateien (`index.html`, `tree.lgview`, `manifest.webmanifest`, `sw.js`, `assets/`, `icons/`) – **kein PHP, keine Datenbank und kein Backend-Server erforderlich**.
2. **Hochladen (HTTPS erforderlich):** Laden Sie den entpackten Inhalt in ein HTTPS-Verzeichnis Ihres Webspaces hoch (z. B. per FTP/SFTP oder per Drag & Drop in Cloudflare Pages / Netlify).
   * *Hinweis zu HTTPS:* Für Offline-PWA (`Service Worker`), `WebCrypto` und den Kamera-QR-Scanner ist eine verschlüsselte **`https://`**-Adresse zwingend erforderlich.
   * *Getrennte Stammbäume hosten:* Da alle Pfade relativ sind (`./tree.lgview`), können Sie beliebig viele getrennte Stammbäume in eigenen Unterordnern bereitstellen (z. B. `https://ihre-domain.de/familie-a/` und `https://ihre-domain.de/familie-b/`).
3. **Teilen:** Schicken Sie Ihrer Familie einfach die HTTPS-URL und separat das Passwort. Beim Öffnen der URL lädt der Viewer automatisch `./tree.lgview` und zeigt direkt die Passwort-Eingabe an.
4. **Spätere Aktualisierungen:** Erzeugen Sie nach neuen Forschungsergebnissen einfach ein neues `.zip` und überschreiben Sie `tree.lgview` (bzw. das Verzeichnis) auf Ihrem Webspace. Der Link in der Familie bleibt unverändert; alle Empfänger erhalten beim nächsten Online-Öffnen automatisch den neuen Stand.

---

#### 2.6.5.4 Alle Funktionen im PWA-Viewer (inkl. Mein Einstieg, Verwandtschaft & QR-Scanner)

* **Übersichtliche Start-Ansicht & intuitive Navigation:**
  * Beim Öffnen sind zunächst nur der **Stammahn und die erste Nachkommengeneration** aufgeklappt, sodass auch sehr große Bäume sofort übersichtlich bleiben.
  * **Klick auf den Namen / Eintrag:** Markiert die Person **rot** als aktuellen Eintrag und klappt ihre nächste Generation **aus** (falls eingeklappt). Auf Mobilgeräten bleibt die Baumansicht frei – das Detail-Panel öffnet sich gezielt über den Button **„ℹ️ Personen-Details“**.
  * **Klick auf den linksstehenden Punkt:** Schaltet zwischen Aus- und Einklappen um (nur der Punkt klappt einen Ast wieder ein).
  * **Stammfarben & saubere Linienführung:** Verbindungslinien starten rechtsseitig hinter dem Namen und übernehmen ebenso wie Knotenringe und Stamm-Anker die in LineageGraph definierten Stammfarben.
  * Über die Zoom-Leiste (**`+`**, **`−`**, **`⌖` Zentrieren**) sowie die aufgeräumte Desktop-Werkzeugleiste (**`🌳 Ansicht ▾`** mit *Ehepartner Ein/Aus*, *Ast isolieren*, *+1 Gen.*, *Einklappen*; dazu **`🧭 Mein Einstieg`**, **`🔗 Verwandtschaft`** und **`💬 Info & Hilfe`**) lässt sich der Baum per Maus und Touch präzise steuern.
  * **Mobile-Ansicht & schneller QR-Zugriff:** Auf Smartphones (und in der mobilen Vorschau) sind die Steuerelemente standardmäßig über **☰ Menü** eingeklappt (kompakte 6-Button-Auswahl inkl. *Zentrieren* + *Info & Hilfe*, ohne redundante Zoom-Buttons wegen nativem Pinch-to-Zoom), damit maximal viel Fläche für den Stammbaum frei bleibt. Der Button **📷 QR** bleibt oben rechts jederzeit mit einem Tipp direkt erreichbar.
  * **💬 Info & Hilfe (inkl. 📖 Legende, Export-Infos, Feedback & Sperren):** In einem gemeinsamen Tab-Dialog finden Sie sowohl alle Knoten-Symbole (roter Ring = gewählte Person, gefüllter vs. weißer Punkt, grüner `★`-Punkt für *Mein Einstieg*, goldener Verwandtschaftspfad, Implex-Verweis), die konfigurierten **Stammfarben** sowie Bedienung und Kürzel (`*`, `†`, `⚭`, `⚯`, `[12]`), als auch Export-Datum, Ersteller, Feedback-Formular und (im Standalone-Modus) **🔒 Sperren / Stammbaum wechseln**.
* **Personen- & Ehepartner-Suche + Mehrsprachigkeit:**
  * Durchsucht Personen (Name, Henry-Code, Geburtsort) **und** Ehepartner/Partner (inkl. Rollen-Badge und automatischer Einblendung der Partnerschaften beim Klick).
  * Sprachumschalter (`DE`, `EN`, `FR`, `PT`) passt alle Beschriftungen sowie sämtliche genealogischen Datumsangaben automatisch an die gewählte Locale an.
* **🧭 „Mein Einstieg“-Modus:**
  * Jeder Empfänger kann sich einmalig über **„🧭 Mein Einstieg“** selbst im Stammbaum auswählen (lokal pro Stammbaum gespeichert).
  * Die eigene Person wird mit einem Stern (`★`) markiert. Beim Start der Ansicht wird der Stammbaum automatisch mit Fokus auf diesen Eintrag sowie – sofern vorhanden – **einer (1) Vorgängergeneration und einer (1) Nachfolgegeneration** geöffnet; zudem erscheint beim Auswählen beliebiger anderer Personen sofort ein **Verwandtschafts-Banner** in der Detail-Seitenleiste.
* **🔗 Verwandtschafts-Finder:**
  * Berechnet den kürzesten Verwandtschaftspfad zwischen zwei beliebigen Personen (Standard: *„Ich“* ↔ ausgewählte Person): Beide Personen werden komfortabel jeweils in **einem kombinierten Such- und Anzeigefeld** (mit Live-Vorschlagsliste, `✕`-Leeren und `⇅`-Tauschen) gewählt. Der Finder benennt den **gemeinsamen Vorfahren** sowie die genaue Beziehung in der aktiven Sprache (z. B. *„Cousin 2. Grades“*, *„Großtante“*) und kann den gesamten Pfad per Klick **im Stammbaum farblich hervorheben**.
* **📷 2D-QR-Code-Scanner & 2-Stufen-Workflow (Familientreffen):**
  * Über **„📷 QR scannen“** (oder direkt über die native iPhone-/Android-Kamera) können 2D-QR-Codes (z. B. auf Namensschildern) gescannt werden. Auf Android greift der hardwarebeschleunigte native `BarcodeDetector`, auf iOS Safari & Firefox der eingebaute `jsQR`-Scanner – beides auch **offline**.
  * **1. Scan (eigenes Schild, noch kein *„Mein Einstieg“*):** Öffnet direkt die gescannte Person und fragt per kompaktem Banner *„Sind Sie [Name]?“* → 1 Tipp auf **„Ja, als ‚Mein Einstieg‘ speichern“**.
  * **Jeder weitere Scan (Schild eines anderen Gastes):** Öffnet sofort die Karte **„Wie sind wir verwandt?“** inkl. Verwandtschaftsgrad, gemeinsamem Vorfahren sowie 1-Tipp-Buttons für **„Pfad im Baum hervorheben“**, **„Personen-Details“** und **„Nächsten QR scannen“** (funktioniert auch für angeheiratete Partner-Codes wie `11-1`). Beim erneuten Laden der Seite wird der verarbeitete URL-Hash automatisch entfernt, damit die alte Karte nicht unerwartet wieder erscheint.
  * **Offenes, deterministisches Format:** Jeder QR-Code setzt sich strikt aus der statischen Basis-URL und dem Henry-Code zusammen: **`<Basis-URL>#rel=<Henry-Code>`** (z. B. `https://dryanwhitney-hub.github.io/LineageGraph/viewer/#rel=123`). Damit können auch externe Programme (Serienbrief, Excel, LaTeX, Etikettendrucker) durch einfaches Verketten kompatible QR-Codes erzeugen.
  * *Ausblick:* Der direkte Export druckfertiger **Namensschilder & QR-Bögen** aus LineageGraph heraus ist für eine zukünftige Version geplant (entsprechender Hinweis im Export-Modul).
* **📊 Statistik & Fakten (Mobil & Großbild):**
  * Zeigt kompakte Kennzahlen (**Personen**, **Familien**, **Generationen**, **Höchststand**), ein interaktives D3-Flächendiagramm **„Lebende Verwandte im Zeitverlauf“**, einen **Zweig- & Stamm-Vergleich** in den definierten Stammfarben (per Klick direkt im Baum anspringbar), **Rekorde** (höchstes Alter & größte Familien) sowie Top-10-Listen für **Vornamen**, **Nachnamen** und **Orte**.
  * *Datenschutz-Garantie:* Alle Auswertungen werden strikt aus dem bereits datenschutzgefilterten Baum berechnet – unter `datensparsam` und `anonymisiert` fließen keinerlei geschützte Lebensdaten oder Orte lebender Personen ein.
* **💬 Serverloses Hybrid-Feedback (*„Korrektur / Ergänzung melden“*):**
  * Über das 5-Tab-Formular (*Personendaten* mit automatischem `Alt → Neu`-Diff, *Partner*, *Kind ergänzen*, *Eltern / Lücke*, *Allgemein*) können Verwandte Korrekturen oder Ergänzungen strukturiert übermitteln – wahlweise per **WhatsApp-Antwort (`wa.me`)**, **E-Mail (`mailto:`)**, **„Text kopieren“** (jeweils inklusive maschinenlesbarem `LGPATCH1`-Block) oder als direkte **`.lgpatch`-Datei**.

#### 2.6.5.5 Browser-Kiosk, Update-Tickets (`.lgpatch`) & Sammel-Import in den Prüfkorb
* **Offline Browser-Kiosk für Vor-Ort-Displays:** Aktivieren Sie im Tab **„Teilen & Mobil“** die Option **„Browser-Kiosk-Modus aktivieren“** samt **Admin-PIN** und **Inaktivitäts-Timeout**. Das exportierte Web-Paket (`.zip`) enthält automatisch lokale Starter (**`Start-Kiosk.bat`** für Windows & **`Start-Kiosk.command`** für macOS/Linux), die den Viewer ohne Zusatzsoftware lokal unter `http://127.0.0.1:8787/` im Browser starten (mit `F11` Vollbild).
* **Lokale Update-Tickets statt Live-Editing:** Gäste können an der Kiosk-Station über alle 5 Ticket-Typen (*Personendaten*, *Partner*, *Kind*, *Eltern / Lücke*, *Notiz*) Änderungsvorschläge lokal speichern. Der Button **„Nächster Gast“** sowie der automatische Inaktivitäts-Reset setzen Ansicht und Suche zurück.
* **Admin-PIN-Sammel-Export:** Über **`🎫 Tickets`** + Admin-PIN exportieren Sie am Ende des Treffens alle gesammelten Tickets mit einem Klick als **`kiosk-tickets-YYYY-MM-DD.lgpatch`**.
* **Sammel-Import in den Prüfkorb:** Über den immer verfügbaren Button **`📥 Prüfkorb`** in der oberen Werkzeugleiste importieren Sie sowohl `.lgpatch`-Dateien als auch kopierte WhatsApp-/E-Mail-Nachrichten mit `LGPATCH1`-Blöcken (automatische Deduplizierung). Alle Tickets erscheinen gefiltert unter **`Gäste-Tickets`** mit Side-by-Side-Diff gegen die Live-Datenbank und striktem **`RESN: LOCKED`**-Schutz.

### 2.6.6 Event & Drucksachen (QR-Namensschilder, Tischaufsteller, Korrekturkarten & Forschungslücken-Plakat)

#### Was macht die Funktion?
Der Reiter **„🎉 Event & Drucksachen“** im Export-Center erzeugt vollständig offline druckfertige **A4-/A3-Vorlagen** sowie eine **Excel-/Canva-CSV** mit gestochen scharfen Vektor-QR-Codes (ohne externe Web-Dienste):
1. **QR-Namensschilder:** Personalisierte Schilder in Zweigfarben mit individuellem `#rel=<Henry-Code>`-QR-Code (inkl. eingeheirateter Partner und automatischer Implex-Deduplizierung), optionalen Blanko-Gastschildern (mit allgemeinem Event-QR) und direktem Abgleich gegen eine Anmeldeliste (CSV).
2. **Tischaufsteller (A5 / A6 gefaltet):** Doppelseitige Faltaufsteller mit Event-Titel, großem PWA-QR-Code, 3-Schritte-Anleitung (*Eigenes Schild scannen → Andere Gäste scannen → Korrekturen melden*) und optional gedrucktem Event-Passwort (wird niemals dauerhaft gespeichert).
3. **Korrekturkarten (4 pro A4 quer):** A6-Einwurfkarten zum Ankreuzen mit genau denselben **5 Ticket-Typen** wie im mobilen Viewer (*Personendaten*, *Partner/in*, *Kind ergänzen*, *Eltern / Lücke*, *Hinweis*).
4. **Forschungslücken-Plakat (A3 / A4):** Fasst offene, priorisierte Aufgaben aus dem Forschungsassistenten nach Lückentyp gruppiert mit Zweigfarbe, Henry-Code, Frage und Schreibfeld für die gemeinsame Suche vor Ort zusammen.

#### Wie bediene ich sie?
1. Öffnen Sie **Export** → **`🎉 Event & Drucksachen`**.
2. Wählen Sie oben links den Dokumenttyp, prüfen Sie **Event-Titel**, **Stammahne** und **Viewer Basis-URL** (synchron mit *Teilen & Mobil*).
3. Bei **Namensschildern** können Sie nach **lebenden Personen**, **Zweig**, **Generation** und **eingeheirateten Partnern** filtern oder über **`📥 Anmeldeliste (CSV) abgleichen`** automatisch alle angemeldeten Gäste anhaken (inkl. Anzeige mehrdeutiger oder nicht gefundener Zeilen).
4. Prüfen Sie die Live-Vorschau rechts und klicken Sie auf **`🖨️ Drucken / Als PDF`**, **`💾 Druck-HTML speichern`** oder (bei Namensschildern) **`💾 CSV speichern (Excel / Canva)`**.

---

## 2.7 Forschungsassistent & Lücken-Finder

### 2.7.1 Automatische Lückenerkennung & genealogische Heuristiken
#### Was macht die Funktion?
Der **Forschungsassistent** durchleuchtet Ihren gesamten Stammbaum auf Lücken und Brüche in den Überlieferungslinien mittels automatisierter [Lücken-Heuristiken](#glossar-lueckenheuristik). Anstatt Tausende Datensätze manuell auf fehlende Vorfahren oder unvollständige Urkunden prüfen zu müssen, filtert der Assistent gezielt vier Kernkategorien heraus:
1. **Fehlende Elternlinie (`MISSING_PARENTS`):** Endpunkte von Ahnenlinien (Stammeltern, bei denen weder Vater noch Mutter bekannt sind) oder Personen mit nur einem bekannten Elternteil.
2. **Fehlender Sterbeeintrag (`MISSING_DEATH`):** Personen, deren Geburt länger als das konfigurierte Höchstalter (Standard: 110 Jahre) zurückliegt, bei denen jedoch noch kein Sterbedatum erfasst ist.
3. **Fehlende Lebensorte (`MISSING_PLACE`):** Personen mit bekanntem Geburts- oder Sterbedatum, bei denen der entsprechende Ort fehlt.
4. **Auffällige Kinderlücken (`CHILD_GAP`):** Zeitliche Spannen zwischen zwei aufeinanderfolgenden Geschwistern von mehr als 3,5 Jahren (oder zwischen Heirat und erstem Kind), was historisch oft auf unentdeckte, früh verstorbene Kleinkinder oder Totgeburten hindeutet.

#### Wie bediene ich sie?
1. Klicken Sie in der oberen Hauptnavigationsleiste auf den Reiter **`🔬 Forschung`**.
2. Das Dashboard zeigt Ihnen oben auf einen Blick die Gesamtzahl aller erkannten Lücken sowie eine Aufschlüsselung nach Status (`Offen`, `In Recherche`, `Erledigt`, `Ignoriert`).
3. Mit den oberen Schnellfiltern können Sie den **Bereich** flexibel einschränken:
   * **Gesamter Stammbaum:** Durchsucht die gesamte Datenbank.
   * **Vorfahren / Nachkommen des Probanden:** Es erscheint direkt daneben ein Auswahlfeld **`🌳 Proband:`**, mit dem Sie den aktiven Stammahn/Probanden mit einem Klick umschalten können. Sind für diesen Stammahn zentrale Stämme definiert, erscheint ein zusätzliches Auswahlfeld **„🌿 Alle Stämme“** (inkl. Toggle **„inkl. Unterstämme“** bzw. **„Nur Vorlauf“**). Die zugehörige Stamm-Markierung wird zudem als farbiges Badge direkt an jedem Personen-Forschungsdossier eingeblendet.
   * **Bezug zu einer gewählten Person:** Sie können jede beliebige Person im Stammbaum als Anker wählen:
     * *Nur gewählte Person:* Analysiert nur die Daten dieser Einzelfigur.
     * *Vorfahren der gewählten Person:* Durchleuchtet alle aufsteigenden Ahnenlinien ausgehend von dieser Person.
     * *Nachkommen der gewählten Person:* Durchleuchtet alle absteigenden Generationen dieser Person.
   * **Darstellungsmodus umschalten:** Über die Schalter **`👥 Nach Personen gruppiert`** und **`📑 Einzelliste`** entscheiden Sie, ob alle Lücken einer Person gebündelt in einer Übersichtskarte oder als fortlaufende Einzelaufgabenliste dargestellt werden.

#### Was ist das Ergebnis?
Sie erhalten eine übersichtliche, nach Relevanz geordnete Liste konkreter Forschungsaufgaben. Im gruppierten Modus sehen Sie alle Lücken zu einer Person auf einen Blick und können jedes Finding (Eltern, Tod, Orte, Kinder) völlig unabhängig voneinander steuern.

---

### 2.7.2 Kontextuelle Recherche-Empfehlungen & konfigurierbare Online-Archiv-Suche
#### Was macht die Funktion?
Jede identifizierte Lücke enthält maßgeschneiderte, fachlich fundierte Handlungsempfehlungen sowie historische Hinweise (z. B. ob nach Einführung der Standesämter 1874/1876 in Standesamtsregistern oder zuvor in kirchlichen Tauf-, Trau- und Sterbebüchern geforscht werden muss).

Um Redundanz und visuelle Überfrachtung zu vermeiden, werden Recherche-Buttons **einmalig pro Person** in einer zentralen Recherche-Leiste am Kopf des Personen-Forschungsdossiers zusammengefasst. LineageGraph generiert suchfertige Zielaufrufe für alle in den Einstellungen vom Benutzer aktivierten Portale:
* **FamilySearch:** Öffnet die weltweite Personensuche mit bereits vorausgefülltem Vor- und Nachnamen, Herkunftsort und passendem Zeitfenster (+/- 5 Jahre).
* **Matricula Online:** Durchsucht historische katholische Kirchenbücher nach dem Pfarr- bzw. Herkunftsort der Person.
* **Archion:** Durchsucht digitalisierte evangelische Kirchenbücher der deutschen Landeskirchen.
* **Ancestry:** Durchsucht Standesamtsurkunden, Passagierlisten und Personenarchive der weltgrößten Datenbank.
* **MyHeritage:** Durchsucht internationale historische Dokumente und Zeitungsarchive.
* **CompGen GEDBAS:** Durchsucht Forscherdatenbanken und Ortsfamilienbücher des Vereins für Computergenealogie e.V.
* **Meyers Gazetteer & GOV:** Öffnet das historische Orts- und Pfarreiverzeichnis des Deutschen Reichs (1871–1918) zur Bestimmung zuständiger Standesämter und Kirchspiele.
* **Find a Grave:** Durchsucht Grabstein- und Friedhofsfotografien weltweit.
* **Geneanet:** Durchsucht mitteleuropäische und französische genealogische Bestände.

#### Wie bediene ich sie?
* Klicken Sie in der Leiste **„🌐 Recherchieren in:“** auf das gewünschte Portal.
* Das Portal öffnet sich direkt in Ihrem Standard-Webbrowser mit den passenden Suchbegriffen der gewählten Person.
* Welche Portale in dieser Leiste erscheinen, bestimmen Sie ganz nach Ihren Abonnements in den Einstellungen.

---

### 2.7.3 Personenzentriertes Forschungsdossier, Lücken-Matrix & Batch-Aktionen
#### Was macht die Funktion?
Genealogen forschen meist ganzheitlich an einer Person oder Familie: Ein gefundener Kirchenbucheintrag (z. B. Taufeintrag) beantwortet oft gleichzeitig das genaue Geburtsdatum, den Geburtsort und die Namen beider Eltern.

LineageGraph fasst alle Lücken einer Person in einem **Personen-Forschungsdossier** zusammen:
* **Health / Completeness Meter:** Zeigt sofort, wie viele Lücken noch offen oder in Recherche sind (z. B. `⚠️ 2 offen / 3 Lücken` bzw. `✓ Alle Lücken geschlossen`).
* **Kompakte Lücken-Matrix / Checkliste:** Jede Lücke wird als schlanke, übersichtliche Zeile geführt:
  * Lückentyp-Badge (`Eltern`, `Tod`, `Orte`, `Kinderlücke`)
  * Prägnanter Kurztext (z. B. *„Beide Elternteile fehlen“*, *„Lücke von 4.1 Jahren zwischen Anna und Karl“*)
  * Diskreter Archivhinweis (z. B. *„🏛️ Standesamt ab 1874“*)
  * **Interaktiver 1-Klick-Statuswähler:** Wechseln Sie den Status direkt in der Zeile (`Offen`, `In Recherche`, `Erledigt`, `Ignoriert`). Erledigte Zeilen werden dezent durchgestrichen und abgeblendet.
  * **Akkordeon-Aufklappung:** Ein Klick auf die Zeile klappt die detaillierte Handlungsempfehlung und das persönliche Notizfeld auf.
* **Batch-Aktion „✓ Alle als erledigt“:** Mit einem einzigen Klick markieren Sie alle offenen Lücken dieser Person als erledigt, wenn Sie den entscheidenden Quelleneintrag gefunden haben.
* **Filter „Erledigte ausblenden“:** Blendet bereits gelöste oder ignorierte Lücken aus, damit Sie sich voll auf offene Forschungsbaustellen konzentrieren können.

#### Wie bediene ich sie?
1. **Status einzelner Lücken ändern:** Wählen Sie in der jeweiligen Zeile der Lücken-Matrix den neuen Status.
2. **Details einsehen & Notizen erfassen:** Klicken Sie auf die Zeile, um das Akkordeon aufzuklappen. Tragen Sie Ihre Forschungsnotiz ein und klicken Sie auf **`Speichern`**.
3. **Alle Lücken einer Person abhaken:** Klicken Sie im Header des Dossiers auf **`✓ Alle als erledigt`**.
4. **Fokusfilter aktivieren:** Setzen Sie das Häkchen bei **`Erledigte ausblenden`**, um nur unvollständige Dossiers zu sehen.
5. **Direkt zur Person springen:** Nutzen Sie die Aktions-Buttons:
   * **`🌳 Baum`:** Fokussiert die Person im Stammbaum-Canvas.
   * **`📋 Tabelle`:** Filtert die Person in der Datentabelle.
   * **`🔍 Details`:** Öffnet den rechten Detail-Inspektor.
   * **`🎯 Nur diese` / `🌿 Vorfahren` / `🌱 Nachkommen`:** Grenzen Sie den Analyse-Bereich blitzschnell ein.

---

### 2.7.4 Schwellenwerte & Recherche-Portale konfigurieren (Einstellungen)
#### Was macht die Funktion?
In den Programmeinstellungen können Sie sowohl die genealogischen Schwellenwerte als auch die Liste der aktiven Recherche-Portale anpassen.

#### Wie bediene ich sie?
1. Klicken Sie oben rechts auf **`⚙️ Einstellungen`**.
2. Wählen Sie im linken Menü den Reiter **`🔬 Forschungsassistent`**.
3. **Schwellenwerte anpassen:**
   * **Maximales Alter für vermuteten Tod:** Standard 110 Jahre.
   * **Mindestabstand für Kinderlücke:** Standard 3,5 Jahre.
4. **Recherche-Portale verwalten:**
   * Aktivieren oder deaktivieren Sie die Kontrollkästchen für die einzelnen Archive. Über **„Portale durchsuchen...“** und die Filter **„Alle“**, **„Kostenlos“**, **„Konto“**, **„Freemium“** und **„Abo“** finden Sie passende Archive schneller.
   * Transparente Badges informieren über das jeweilige Kostenmodell:
     * 🟢 **Kostenlos (Open Access):** Frei nutzbar ohne Anmeldung (z. B. Matricula Online, CompGen, Meyers Gazetteer).
     * 🟡 **Kostenlos (Konto erforderlich):** Kostenfreie Registrierung notwendig (z. B. FamilySearch).
     * 🔴 **Abo erforderlich:** Kostenpflichtiges Abonnement notwendig (z. B. Archion, Ancestry, MyHeritage).
     * 🔵 **Freemium:** Grundfunktionen kostenlos, Spezialbestände kostenpflichtig (z. B. Geneanet).
   * **Button `↺ Standard`:** Setzt die Portalauswahl auf die Werkseinstellungen zurück.

---

### 2.7.5 Erkennung und Analyse isolierter Zweige (Insel-Finder)
#### Was macht die Funktion?
In vielen genealogischen Sammlungen entstehen im Laufe der Zeit „Inseln“: Datensätze, die aus GEDCOM-Teilimporten, Kirchenbuchfunden auf Verdacht oder handschriftlichen Notizen stammen, aber bisher keine Verbindung zum eigentlichen Hauptstammbaum besitzen.
Ein **[isolierter Zweig (Insel)](#glossar-isolierter-zweig)** ist eine Einzelperson oder eine Gruppe miteinander verwandter Personen (durch Eltern-Kind-Verbindungen oder Ehen/Partnerschaften), die über eine Tiefe von *n* Generationen reicht, jedoch vollkommen abgeschnitten vom restlichen Stammbaum existiert.

Der **Insel-Finder** diagnostiziert und visualisiert solche Brüche vollautomatisch:
* **Automatische Erkennung des Hauptstamms & Schutz weiterer Stammbäume:** Die Verwandtschaftsgruppe des aktuell aktiven Probanden (oder die größte Komponente) wird als **Hauptstamm** eingestuft. Enthält eine abgetrennte Gruppe einen weiteren bewusst konfigurierten Stammahnen, wird sie als **„🌿 Weiterer Stammbaum“** geschützt (ohne direkten Lösch-Button und ohne das Warn-Badge zu erhöhen).
* **Präzise Generationen & Struktur:** Echte **Spitzenahnen** werden sauber von **angeheirateten Partnern** späterer Generationen getrennt; jede Mehrpersonen-Insel wird direkt als interaktiver **Mini-Stammbaum** dargestellt.
* **Kategorisierte Anknüpfungs-Vorschläge (Hauptstamm & Insel ↔ Insel):** Das System prüft sowohl gegen den Hauptstamm als auch zwischen Inseln untereinander (inkl. Umlaut-/Phonetik-Varianten wie *Meier/Meyer* und Alternativnamen) und trennt drei eindeutige Kategorien:
  * **🔗 Assoziation:** Direkte GEDCOM-Verknüpfung (z. B. Taufpate oder Trauzeuge).
  * **🔀 Duplikat:** Vermutlich dieselbe reale Person (passender Vorname, kompatibles Geschlecht, enges Geburtsjahr, Nachname/Ort) → *Zusammenführen*.
  * **🌿 Verwandtschaft:** Plausibler Generationsabstand (18–45 Jahre) oder gleiche Alterskohorte → *Direkt als Elternteil, Kind oder Partner verknüpfen*.

#### Wie bediene ich sie?
1. Klicken Sie in der Hauptnavigation auf **`🔬 Forschung`** und wechseln Sie auf den Sub-Tab **`🏝️ Isolierte Zweige & Inseln`**.
2. Das 5-spaltige Dashboard zeigt **Personen gesamt**, **Hauptstamm** (inkl. Prozentanteil), **Isolierte Zweige** (inkl. isolierter Gesamtpersonenzahl), **Einzelpersonen** sowie die klickbare Kachel **💡 Mit Vorschlägen**.
3. **Archipel-Übersichtskarte (`🗺️ Archipel-Karte`):** Zeigt den Hauptstamm im Zentrum, alle Inseln proportional darum herum sowie gestrichelte **Vorschlags-Brücken** (Blau = Duplikat, Grün = Verwandtschaft, Violett = Assoziation). Ein Klick auf eine Insel wählt sie sofort aus.
4. **Gezielt filtern, sortieren & Ansichtsmodus wählen:**
   * **Filter:** *Zweig-Typ* (inkl. *Weitere Stammbäume*), *Generationen* (*1 Generation ohne Kinder*, `≤ n`, `≥ n`, `= n`), *Status* (*Offen*, *Alle*, *Separat / Ignoriert*), Schnellfilter **💡 Nur mit Vorschlägen** sowie Volltextsuche.
   * **Sortierung:** Nach *Personenanzahl*, *Bester Vorschlag (%)*, *Generationentiefe*, *Ältestes Jahr* oder *Name*.
   * **Ansichten:** **🗂️ Insel-Inspektor** (Master-Detail mit Mini-Zeitstrahl je Insel) oder **👤 Einzelpersonen** (kompakte Tabelle mit Mehrfachauswahl für die Sammel-Löschung).
5. **Im Insel-Inspektor arbeiten:**
   * **Arbeitsstatus & Notizen:** Markieren Sie bewusst getrennt geführte Fragmente als **„Bewusst separat“** oder **„Ignoriert“** und hinterlegen Sie dauerhafte Forschungsnotizen.
   * **🌳 Struktur-Vorschau (Mini-Baum):** Sehen Sie Generationen, Ehepaare (`∞`), Spitzenahnen (`?`) und hervorgehobene Kandidaten auf einen Blick; ein Klick auf eine Person öffnet den Detail-Drawer.
   * **💡 Kandidat ansehen (Familienkontext-Inspektor):** Vergleicht beide Personen samt direktem Familienkontext (*Eltern, Partner, Kinder*) und bietet typgerechte Aktionen: **`🔗 ... als Elternteil` / `💍 Als Partner verknüpfen`** bei Verwandtschafts-Vorschlägen bzw. **`🔀 Zusammenführen...`** bei Duplikaten sowie **`🌳 Im Stammbaum öffnen`** (und **`🏝️ Ziel-Insel anzeigen`** bei Insel-zu-Insel-Treffern).
   * **Direkte Werkzeuge:** **`🌳 Im Baum zeigen`** (öffnet den Zweig im Stammbaum), **`📋 In Tabelle zeigen`** (filtert die Tabelle exakt auf alle Personen dieses Zweigs mit abwählbarem Filter-Chip), **`🔬 Lücken analysieren`** (analysiert alle Personen dieser gesamten Insel im Lücken-Reiter) und **`🗑️ Zweig löschen` / `🗑️ Person löschen`** (bei echten isolierten Inseln, mit automatischem `.bak`-Backup).

### 2.7.6 Datenbankbereinigung & Selektiver Personen-Merge

#### 1. Personen und Zweige sicher löschen
* Sowohl im Forschungsassistenten (`🗑️ Zweig löschen`) als auch im Detail-Drawer jeder Person (`🗑️ Löschen`) können Einträge dauerhaft entfernt werden.
* **Automatische Sicherheitskopie (.bak):** Vor dem Ausführen jeder Löschung erstellt LineageGraph vollautomatisch einen Zeitstempel-Snapshot der SQLite-Datenbank (`<tree>_delete_<timestamp>.db.bak`).
* **Zweistufiger Sicherheitsdialog:** Ein 2-Stufen-Modal verhindert versehentliches Löschen; der Standard-Fokus liegt sicherheitshalber auf *Abbrechen*.
* **Kaskadierende Bereinigung:** Alle Eltern-Kind-Relationen, Eheverbindungen, Ereignisse und Henry-Codes werden sauber mitbereinigt; verwaiste leere Familiendatensätze werden automatisch entfernt.

#### 2. Einträge selektiv zusammenführen (Merge-Maske)
Wenn zwei Einträge dieselbe reale Person repräsentieren, können Sie diese über die Merge-Maske konsolidieren:
* **Aufruf:** Entweder aus dem Forschungsassistenten über die Kandidaten-Vorschaukarte (`🔀 Zusammenführen...`) oder im Detail-Drawer einer Person (`🔀 Zusammenführen...` -> Partner suchen & wählen).
* **Rollen tauschen (`⇄ Rollen tauschen`):** Bestimmen Sie flexibel, welche Person als **Ziel** erhalten bleibt und welche als **Quelle** nach der Datenübernahme aufgelöst wird.
* **Feldweise Attributauswahl:** Wählen Sie per Radio-Pill für jedes Feld (Vorname, Nachname, Geschlecht, Geburtsdatum, Geburtsort, Sterbedatum, Sterbeort), ob der Wert aus dem Ziel- oder dem Quell-Eintrag übernommen werden soll.
* **Elternverhältnis:** Entscheiden Sie, ob die Eltern der Zielperson beibehalten, die Eltern der Quellperson übernommen oder die Elternverknüpfung gelöst werden soll.
* **Gemeinsame Ehepartner auflösen:** Sind beide Personen mit demselben Partner verheiratet, wählen Sie zwischen *Zusammenführen zu einer gemeinsamen Ehe* oder *Separate Ehen beibehalten*.
* **Ereignisse & Findings:** Wählen Sie per Checkliste gezielt aus, welche Ereignisse (z. B. Taufen, Berufe, Wohnorte) in den Ziel-Eintrag übernommen werden.
* **Revisionsprotokoll & Notiz:** LineageGraph generiert automatisch einen Revisionshinweis im Notizfeld des Ziel-Eintrags mit Dokumentation der aufgelösten Quell-ID und verworfener abweichender Werte. Dieser Text kann vor dem Speichern individuell ergänzt werden.
* **Sicherheit:** Auch vor jedem Merge wird automatisch eine `.bak`-Datenbanksicherung angelegt.

---

## 2.8 Statistik & Genealogische Auswertungen

### Was macht die Funktion?
Die Ansicht **„📊 Statistik“** wertet Ihren aktiven Stammbaum quantitativ aus und bereitet demografische Entwicklungen, Familienstrukturen, häufige Namen/Orte sowie Datenqualität und Ahnenschwund (Implex) in interaktiven Diagrammen auf.

### Wie bediene ich sie?
1. Wechseln Sie in der oberen Menüleiste auf **„📊 Statistik“**.
2. Nutzen Sie die **Filterleiste** am oberen Rand, um die Auswertung gezielt einzugrenzen:
   * **Proband & Stamm:** Gesamter Stammbaum oder nur Nachkommen eines bestimmten Stammahnen; bei gewähltem Stammahn erscheint bei definierten Stämmen zusätzlich ein hierarchischer **Stamm-Filter** (*„Alle Stämme“*, *„inkl. Unterstämme“*, *„Nur Vorlauf“*).
   * **Geschlecht:** Alle, Männlich, Weiblich oder Divers (`X`).
   * **Zeitraum (`Von` – `Bis`):** Eingrenzung auf bestimmte Geburtsjahre.
   * **Nur exakte Daten:** Schließt ungefähre Datumsangaben (`ABT`, `BEF`, `AFT` etc.) aus.
   * **Familiengruppierung:** Gruppierung nach Elternpaaren oder Einzelpersonen.
3. Wechseln Sie zwischen den fünf Analyse-Tabs:
   * **Demografie:** Lebenserwartung, Altersverteilung, Geburten/Sterbefälle nach Jahrhunderten, Sterbespitzen, Geschlechterverteilung (inkl. Querverweis zur Saisonalitäts-Windrose) sowie **Lebende Verwandtschaft im Zeitverlauf**:
     * **Stichtags-Verlauf & Schrittweite:** Zeigt den Bestand gleichzeitig lebender Verwandter je Stichtag (Schrittweite `1`, `5` oder `10` Jahre) mit KPI-Kacheln für *Gleichzeitiger Höchststand*, *Gesichert* (inkl. vermutet Lebender `< 100 Jahre`), *Geschätzt* und *Ausgeschlossen* (klickbar zur Prüfung fehlender Daten).
     * **Modus Strikt vs. Schätzwerte:** *Strikt* zählt nur Personen mit gesicherten Lebensdaten (bzw. Geburt innerhalb der letzten 100 Jahre); *Schätzwerte* ergänzt fehlende Daten transparent über jahrhundertspezifische Erwachsenen-Durchschnitte, Ereignisklammern und GEDCOM-Grenzen (`BEF`/`AFT`/`BET`).
     * **Stapelung & Fokusperson:** Stapelung nach *Gesamt* (Gesichert vs. Geschätzt), *Geschlecht*, *Altersgruppe* (Kinder `< 15`, Erwachsene `15–64`, Senioren `65+`) oder *Stamm*. Optional lässt sich eine **Fokusperson** auswählen, um ausschließlich deren Zeitgenossen bis zum wählbaren **Verwandtschaftsgrad 1–5** (optional inkl. Ehepartner) auszuwerten. Ein Klick auf ein Stichtagsjahr oder eine KPI-Kachel öffnet die Personenliste inklusive Alter und Schätzkontext.
   * **Familien:** Kinderzahl pro Familie, Heiratsalter, Altersunterschiede, Ehedauer und Generationenabstände (mit Querverweis zur Saisonalitäts-Windrose).
   * **Namen & Orte:** Häufigste Vor- und Nachnamen, Geburts-, Sterbe- und Heiratsorte, Berufe sowie Ortsmobilität (mit Direktlink zu Streamgraph und Migrations-Sankey).
   * **Qualität & Struktur:** Vollständigkeit von Lebensdaten und Orten, eine detaillierte **Implex-/Ahnenschwund-Analyse** nach Generationen sowie bei gewähltem Stammahn eine **Stamm-Vergleichstabelle** (Personenzahl direkt vs. gesamt, Daten-Vollständigkeit und Ø-Lebensspanne je definiertem Stamm).
   * **✨ Visuelle Analysen:** Acht interaktive D3-Visualisierungen mit einheitlichem Klick-Drilldown:
     * **Ahnen- & Nachfahren-Sunburst:** 360°-Kreis oder 180°-Fächer mit Farbmodi (*Implex*, *Vollständigkeit*, *Lebensalter*, *Stamm*, *Generation*), wählbarer Tiefe (4–8) und Teilbaum-Fokus per Doppelklick.
     * **Saisonalitäts-Windrose:** Kombinierte 12-Monats-Darstellung für Geburten, Heiraten und Sterbefälle (absolut oder relativ in %).
     * **Sterbealter-Heatmap:** 2D-Matrix *Geburtsjahrhundert × Lebensalter-Klasse*.
     * **Namens- & Orts-Streamgraph:** Zeitlicher Verlauf von Top-Nachnamen, Vornamen (inkl. Geschlechtsfilter) und Geburtsorten über Jahrhunderte.
     * **Migrations- & Berufsfluss (Sankey):** 3-Spalten-Ortsmigration (*Geburtsort → Heiratsort → Sterbeort*, optional ohne Gleichbleiber) sowie 2-Spalten-Berufsvererbung (*Elternberuf → Kindberuf*).
     * **Heirats-Allianzen (Chord-Diagramm):** Verflechtungen zwischen Nachnamen oder Orten (Top 6 / 10 / 14).
     * **Hierarchisches Circle Packing:** Zoombare Verschachtelung (*Ort → Nachname* oder *Nachname → Vorname*).
     * **Familien-Cluster-Netzwerk (Force-Graph):** Interaktives Kraft-Layout mit Pan/Zoom und Knoten-Drag für Nachnamen-Cluster oder Personennetze.
4. **Drilldown:** Klicken Sie auf einen beliebigen Balken, Kurvenpunkt oder eine Tabellenzeile (inkl. Stamm-Vergleich), um die dazugehörigen Personen in der Seitenleiste anzuzeigen und direkt in die Detailansicht oder Tabelle zu springen.

### Was ist das Ergebnis?
Sie erhalten auf einen Blick belastbare Kennzahlen und historische Muster zu Ihrer Familie und können datenarme Bereiche oder interessante Ausreißer direkt weiterbearbeiten.

---

## 2.9 KI-Anbindung: KI-Layout, MCP-Server, Vorschlagskorb & Lokale KI

LineageGraph lässt sich auf drei Wegen mit KI-Werkzeugen verbinden. Allen Wegen gemeinsam ist der Grundsatz: **Ihre personenbezogenen Daten verlassen Ihren Rechner nicht ungeschützt, und Ihre Kerndaten ändert niemals eine KI ohne Ihre ausdrückliche Freigabe.**

| Weg | Wofür? | Abschnitt |
| :--- | :--- | :--- |
| **KI-Layout-Austausch** | Große Stammbäume im Design Studio in vorgegebene Außenformen bringen | [2.9.1](#291-ki-layout-austausch-zero-pii-für-große-stammbäume--außenformen) |
| **Lokale KI (Ollama)** | KI-Modelle vollständig auf Ihrem Rechner ausführen | [2.9.2](#292-lokale-ki-ollama-einrichten) |
| **MCP-Server** | KI-Assistenten Auswertungen und Entwürfe ermöglichen | [2.9.3](#293-mcp-server-client-profile--werkzeuge) bis [2.9.6](#296-zugriffsprotokoll-audit-log--not-aus) |

### 2.9.1 KI-Layout-Austausch (Zero-PII) für große Stammbäume & Außenformen

#### Was macht die Funktion?
Ermöglicht das automatisierte Platzieren großer Stammbäume (300–1.000+ Personen über mehrere Stämme) in vorgegebene oder KI-erzeugte Außenformen (z. B. eine oder mehrere unterschiedlich große Baumkronen) mithilfe externer oder lokaler KI-Werkzeuge – **ohne dass personenbezogene Daten LineageGraph verlassen**. Im Standardmodus (*Strict Zero-PII*) exportiert LineageGraph ausschließlich lokal gemessene Kachelgrößen, die Verwandtschaftstopologie, Außenkonturen und anonyme Pseudonym-Tokens (`n1`, `g1`, `st1`, `z1`, `e1`) als `.lgai.json` (optional ergänzt um ein anonymes Wireframe-PNG für Vision-Modelle, ein Wireframe-SVG und eine KI-Arbeitsanweisung). Nach der Optimierung importieren Sie das Ergebnis wieder nach LineageGraph, wo es automatisch geprüft und lokal mit allen echten Personendaten gefüllt wird.

**Voraussetzungen je Einsatzart:**
* **Online-Coding-Agent (nur `Strict Zero-PII`):** Account bei einem Coding-fähigen KI-Dienst (z. B. Claude, ChatGPT/Codex, Gemini/Antigravity, Mistral oder Cursor); empfohlen wird zusätzlich **Python 3.10+** (`shapely`, `networkx`, `numpy`, `scipy`) für große Bäume.
* **100 % Lokale Offline-KI (direkt in LineageGraph):** Lokal installiertes **Ollama** (`http://127.0.0.1:11434`, Standardport frei lokal anpassbar) mit einem kuratierten europäischen/US-Modell (z. B. Mistral Small 3.1, Devstral, Gemma 4, Phi-4 oder Mistral 7B). Bei Vision-fähigen Modellen (z. B. Gemma 4, Mistral Small 3.1) überträgt LineageGraph optional ein strikt PII-freies Wireframe-PNG mit zur visuellen Beurteilung. Der entkoppelte `.lgai.json`-Datei-Workflow (Stufe 1) bleibt darüber hinaus unabhängig von Ollama mit jedem externen oder lokalen Tool nutzbar.
* **KI-Hintergrundbilder & Konturmasken (optional):** Lokales **ComfyUI**, Bild-KIs oder Grafikprogramme (z. B. Inkscape) zur Nutzung der exportierten `.lgai.wireframe.png` / `.lgai.wireframe.svg`.

#### Wie bediene ich sie?
1. Öffnen Sie im Design Studio im linken Inspektor den Reiter **✨ Layout & KI** und klicken Sie im Bereich **🤖 KI-Layout-Austausch (Zero-PII)** auf **📤 Rohpaket exportieren…**.
2. Belassen Sie für externe/Online-KIs den Modus auf **Strict Zero-PII (Standard)** und wählen Sie bei Bedarf die Kachelmaß-Rundung (4 px empfohlen) sowie die Begleitdateien (`.lgai.wireframe.png`, `.lgai.wireframe.svg` und `.lgai.prompt.md`).
3. Prüfen Sie den Export bei Bedarf direkt über **👁️ Live-Payload-Vorschau anzeigen** und das integrierte Selbstkontroll-Suchfeld (Suche nach einem echten Nachnamen liefert `0 Treffer`). Über **„Tokens neu würfeln“** löschen Sie die lokale Pseudonym-Zuordnung des Dokuments und vergeben beim nächsten Export neue Pseudonyme.
4. Speichern Sie das Paket, lassen Sie das Layout extern oder lokal (z. B. mit einem Coding-Agenten oder `optimize_lgai.py`) optimieren – dieser Schritt lässt sich beliebig oft iterativ wiederholen.
5. Klicken Sie anschließend auf **📥 KI-Layout importieren…**, wählen Sie die bearbeitete `.lgai.json` aus, prüfen Sie den angezeigten Prüfbericht (Überlappungen, Formtreue, Kreuzungen, geschützte Pins, optionales PNG-Hintergrundbild) und bestätigen Sie mit **✨ Layout übernehmen & mit Echtdaten füllen**.
6. **PNG-Konturmasken als Vektor-Zielzone importieren:** Im Bereich *Erweitert: SVG- & PNG-Konturmasken* im Tab **✨ Layout & KI** können Sie über **🖼️ PNG-Konturmaske importieren** jede PNG-Silhouette (mit Transparenz oder klarem Hell-/Dunkel-Kontrast) rein lokal in eine skalierbare Vektor-Zielzone (Polygon) umwandeln.

#### Was ist das Ergebnis?
Alle Kacheln, Außenformen, Verbindungslinien-Waypoints und ggf. eingebettete PNG-Hintergrundbilder erscheinen sofort mit den echten Personendaten im Design Studio. Zuvor manuell gepinnte Elemente (`📌`) bleiben unverändert geschützt, ein automatischer Undo-Snapshot ermöglicht die sofortige Rücknahme per `Strg+Z`, und später neu ergänzte Nachkommen werden automatisch mit dem Live-Kanten-Router nachgeführt. Beim Teilen des gesamten Projekts als `.lgproj` erhält der Empfänger das fertige Design vollständig (ohne KI-Setup und ohne die lokale Pseudonym-Tabelle).

* **Direkte lokale KI-Steuerung über Ollama (127.0.0.1):** Einrichtung, Hardware-Erkennung und Modellwahl sind detailliert in [Abschnitt 2.9.2](#292-lokale-ki-ollama-einrichten) beschrieben. Sobald Ollama lokal erreichbar ist, erscheint im Tab **✨ Layout & KI** zusätzlich die Box **🔒 Direkte lokale KI**, über die Sie Layout-Wünsche direkt als Textanweisung eingeben können – bei Vision-Modellen optional unterstützt durch das anonyme Wireframe-PNG (mit automatischem Text-Only-Fallback; ohne Python-Pflicht). Externe Cloud-Adressen werden dabei technisch strikt blockiert.
* **Modularer Baukasten-Workflow (Einzelstamm → Gesamtbaum):** Bei sehr großen Familien können Sie einzelne Stämme zuerst isoliert im Zweig-Modus per KI (Datei-Workflow oder lokale Direkt-KI) in ihre eigene Baum-Silhouette optimieren und anschließend im Master einbetten – gespeicherte Kanten-Waypoints werden im Master automatisch koordinatengenau mitgeführt. Aktivieren Sie beim anschließenden Master-Export bzw. in der lokalen Direkt-KI die Option **🧱 Eingebettete Teilbäume als feste Blöcke behandeln**, damit die KI Ihre einzeln optimierten Stämme innen unverändert lässt und im Gesamtstammbaum ausschließlich als ganze Blöcke anordnet und moderat skaliert.
* **Verlustfreier Vektor-Druckexport bleibt erhalten:** Das Raster-PNG dient ausschließlich dem KI-/Vision-Austausch sowie optionalen Hintergrundbildern. Für den finalen **Großformatdruck (z. B. A0 / Poster)** exportiert LineageGraph im Grafikexport weiterhin **verlustfreie Vektor-SVGs** für sämtliche Kacheln, Schriften, Verbindungslinien, Pfeile, Linienbrücken und Zielkonturen.

---

### 2.9.2 Lokale KI (Ollama) einrichten

#### Was macht die Funktion?
Mit der **Lokalen KI** führen Sie KI-Modelle vollständig auf Ihrem eigenen Rechner aus. LineageGraph arbeitet dazu mit dem kostenlosen Programm **Ollama** zusammen. Die Anbindung ist technisch auf Ihren eigenen Rechner beschränkt (`127.0.0.1`): Verbindungen ins Internet oder ins lokale Netzwerk werden von LineageGraph blockiert. Die lokale KI wird für die direkte Layout-Optimierung ([Abschnitt 2.9.1](#291-ki-layout-austausch-zero-pii-für-große-stammbäume--außenformen)) und für Client-Profile der Art **„Lokal (Ollama)“** ([Abschnitt 2.9.3](#293-mcp-server-client-profile--werkzeuge)) benötigt.

#### Wie bediene ich sie?
1. Öffnen Sie **„⚙️ Einstellungen“** → Reiter **„Lokale KI“**.
2. **Hardware prüfen:** Im Bereich **„Hardware-Erkennung & Empfehlung“** zeigt LineageGraph Grafikkarte (GPU), Arbeitsspeicher und freien Modellspeicher an. Über **„Neu prüfen“** aktualisieren Sie die Werte. Unter etwa 6 GB Grafikspeicher laufen Modelle langsamer auf dem Prozessor.
3. **Ollama bereitstellen:** Im Bereich **„Ollama (lokal auf 127.0.0.1)“** klicken Sie auf **„Verbindung prüfen“**. Ist Ollama nicht erreichbar, starten Sie es mit **„Ollama jetzt starten“**, installieren es mit **„Ollama via winget installieren“** (mit Rückfrage) oder öffnen die offizielle Download-Seite. Mit **„Standard (:11434)“** setzen Sie den Port zurück.
4. **Modell wählen und laden:** Der **„Kuratierte Modellkatalog (EU & USA)“** zeigt Modelle mit Herkunftsflagge, Variante, dem Hinweis **„Passt zur Hardware“** bzw. **„VRAM knapp“** und der Markierung **„Empfohlen“**. Mit **„Laden“** starten Sie den Download (abbrechbar über **„Download abbrechen“**); genügt der freie Speicherplatz nicht (Modellgröße plus 2 GB Puffer), erscheint ein Hinweis. Eigene Modelle laden Sie über **„Eigenes Ollama-Modell nachladen“**. Stammt ein Modell voraussichtlich nicht von einem europäischen oder US-amerikanischen Anbieter, weist LineageGraph darauf hin.
5. **Modell aktivieren:** Wählen Sie unter **„Aktives lokales Modell“** das gewünschte Modell, oder klicken Sie bei einem installierten Modell auf **„Verwenden“**. Nicht mehr benötigte Modelle entfernen Sie mit **„Ausgewähltes Modell lokal löschen“** nach Bestätigung.

#### Was ist das Ergebnis?
Das Modell steht anschließend in der Box **„🔒 Direkte lokale KI“** im Design Studio ([Abschnitt 2.9.1](#291-ki-layout-austausch-zero-pii-für-große-stammbäume--außenformen)) sowie für lokale MCP-Profile zur Verfügung. Ist Ollama nicht erreichbar, bleibt der Datei-Austausch mit externen Werkzeugen weiterhin nutzbar.

---

### 2.9.3 MCP-Server, Client-Profile & Werkzeuge

#### Was macht die Funktion?
Der **MCP-Server** ist eine optionale Schnittstelle, über die ein KI-Assistent (z. B. Claude Desktop oder Antigravity) Ihren Stammbaum auswerten kann: Lücken finden, Plausibilität prüfen, Dubletten aufspüren oder Chronik-Entwürfe vorbereiten. Er arbeitet nach einem strengen Sicherheitsmodell:
* **Standardmäßig ausgeschaltet.** Ohne Ihre Aktivierung ist kein Netzwerk-Port geöffnet.
* **Nur lokal.** Der Server lauscht ausschließlich auf Ihrem eigenen Rechner (`127.0.0.1`).
* **Zugang nur mit Profil und Token.** Jeder Client erhält ein eigenes Profil mit Zugangs-Token. Profile und Tokens liegen außerhalb Ihrer Stammbaum-Datenbank. Sie gelangen daher weder in Backups noch in `.lgproj`-Pakete oder geteilte Netzwerkordner.
* **Kerndaten bleiben unangetastet.** Eine KI kann Ihre Personen, Familien und Ereignisse nie direkt ändern. Änderungswünsche landen im **KI-Vorschlagskorb** ([Abschnitt 2.9.5](#295-ki-vorschlagskorb-human-in-the-loop)).

#### Wie bediene ich sie?
1. Öffnen Sie **„⚙️ Einstellungen“** → Reiter **„MCP-Server“**.
2. **Profil anlegen:** Geben Sie im Bereich **„Neues Client-Profil anlegen“** einen Namen ein (z. B. *„Claude Desktop / Antigravity“*), wählen Sie die Art **„Cloud-sicher“** (Online-Dienst) oder **„Lokal (Ollama)“**, und aktivieren Sie nur die benötigten Fähigkeiten:
   * **„Design-Layout schreiben“**
   * **„Recherche-Hinweise anhängen“**
   * **„Staging-Vorschläge (ai_draft)“**
   * **„Lokale Medien/Scans (nur Tier 3)“**
   Klicken Sie auf **„Profil anlegen“**. Welche Datenstufe ein Profil erhält, regeln die [Datenschutz-Stufen](#294-datenschutz-stufen-tier-0-bis-tier-3).
3. **Token sichern:** Das **Einmal-Token** wird nur ein einziges Mal angezeigt und nicht im Klartext gespeichert. Kopieren Sie es sofort mit **„Token kopieren“**, oder übernehmen Sie das fertige Konfigurations-Snippet über **„mcpServers-JSON kopieren“** in Ihren KI-Client. Bei Verlust vergeben Sie mit **„Token rotieren“** ein neues Token; das alte wird ungültig.
4. **Server starten:** Legen Sie unter **„Port (127.0.0.1)“** den gewünschten Port fest (ab 1024), und klicken Sie auf **„MCP-Server starten“**. Dafür ist mindestens ein aktives Profil nötig. Mit **„Beim App-Start automatisch starten“** startet der Server künftig mit dem Programm; der Standard ist *aus*.
5. **Betrieb erkennen:** Solange der Server läuft, zeigt die Kopfzeile die grüne Pille **„MCP aktiv (:Port)“**. Ein Klick darauf öffnet die MCP-Einstellungen, **„Stopp“** beendet den Server.
6. **Profile verwalten:** Profile lassen sich deaktivieren, bearbeiten und über **„Wirklich löschen“** (zweistufig) entfernen.

**Was kann ein KI-Assistent tun?** Die folgende Übersicht zeigt die Aufgaben nach Themen. Ob und in welchem Umfang ein Client sie nutzen darf, bestimmen Profil, Fähigkeiten und Datenschutz-Stufe.

| Thema | Aufgabe | Wirkung auf Ihre Daten |
| :--- | :--- | :--- |
| Hilfe & Kontext | Handbuch (DE/EN), Use-Case-Leitfäden, Fehlerdiagnose, UI-Glossar und aktive Profil-Fähigkeiten abrufen (inkl. MCP Resources); allgemeines Fach-/Rechtswissen verweist auf aktuelle Online-Quellen | nur lesend (Tier 0, Zero-PII) |
| Design Studio | Entwürfe auflisten, anonyme Layout-Rohdaten und ein anonymes Wireframe-Bild abrufen | nur lesend |
| Design Studio | Ein Layout-Ergebnis zunächst prüfen („Trockenlauf“) und anschließend anwenden | Anwenden nur mit Fähigkeit **„Design-Layout schreiben“** |
| Übersicht | Anonymisierte Kennzahlen zum Stammbaum | nur lesend |
| Forschung | Offene Lücken und isolierte Zweige ohne Klarnamen auflisten | nur lesend |
| Forschung | Recherche-Hinweis an eine bestehende Forschungsaufgabe anhängen (als KI-Entwurf gekennzeichnet, vorhandene Notizen bleiben unberührt) | nur mit Fähigkeit **„Recherche-Hinweise anhängen“** |
| Qualität | Plausibilitätsprüfung auf biologisch-zeitliche Widersprüche; wahrscheinliche Namensdubletten finden | nur lesend |
| Verwandtschaft | Kürzesten Verwandtschaftspfad zwischen zwei Personen ermitteln | nur lesend |
| Vorschläge | Extrahierte Datensätze (z. B. aus Kirchenbuch-Abschriften), Feldkorrekturen und Dubletten-Paare einreichen sowie eigene Vorschläge abrufen | landen im Vorschlagskorb; Fähigkeit **„Staging-Vorschläge“** nötig |
| Chronik | Stämme und Stamm-Dossiers für Biografien abrufen; Kapitel-Entwürfe einreichen | Entwurf nur im Vorschlagskorb, vorhandene `.tex`-Dateien werden nie überschrieben |
| Medien | Metadaten und Inhalte lokaler Scans abrufen | ausschließlich lokale Profile mit Stufe **Tier 3** und Fähigkeit **„Lokale Medien/Scans“** |

#### Was ist das Ergebnis?
Ihr KI-Client kann sich mit dem lokalen Server verbinden und erhält genau die Daten, die sein Profil erlaubt. Jede Anfrage wird im [Zugriffsprotokoll](#296-zugriffsprotokoll-audit-log--not-aus) vermerkt.

---

### 2.9.4 Datenschutz-Stufen (Tier 0 bis Tier 3)

#### Was macht die Funktion?
Jedes Client-Profil ist einer **Datenschutz-Stufe** zugeordnet. Die Stufe legt fest, wie viel von Ihren Daten ein KI-Assistent sehen darf. Statt Klarnamen erhält die KI **Pseudonym-Kennungen** (z. B. `p1`, `f1`, `b1`), die nur in Ihrer lokalen Datenbank einer echten Person zugeordnet werden können. Die Pseudonyme bleiben baumweit stabil.

| Stufe | Inhalt | Verfügbar für |
| :--- | :--- | :--- |
| **Tier 0 · Zero-PII** | Nur Layout-Struktur, Kachelgrößen und anonyme Kennungen (Design Studio) | Cloud-sichere und lokale Profile |
| **Tier 1 · Anonymisiert** | Zusammengefasste Kennzahlen ohne Namen, Orte, genaue Daten, Notizen oder Medien | Cloud-sichere und lokale Profile |
| **Tier 2 · Pseudonymisiert** | Personen und Familien mit Pseudonymen, ohne Klarnamen, ohne Tagesdaten, ohne Notizen; Orte nur grob (Region) | Cloud-sichere und lokale Profile |
| **Tier 2b · Historisch** | Klardaten ausschließlich für lange verstorbene bzw. sehr alte Personen; ohne Notizen und ohne Personen mit Schutzmarkierung | Cloud-sichere Profile **nur mit ausdrücklichem Opt-in**, sowie lokale Profile |
| **Tier 3 · Lokal voll** | Vollständiger lesender Zugriff auf Ihre lokalen Daten, optional inklusive Medien und Scans | **ausschließlich** lokale Profile (Ollama) |

#### Wie bediene ich sie?
1. Wählen Sie die Stufe beim Anlegen oder Bearbeiten eines Profils ([Abschnitt 2.9.3](#293-mcp-server-client-profile--werkzeuge)).
2. Für ein Cloud-Profil auf **Tier 2b** bestätigen Sie das **ausdrückliche Opt-in**. Es gibt historische Klardaten für dieses Profil frei (Geburt länger als 110 Jahre bzw. Tod länger als 30 Jahre zurück, ohne Notizen und ohne Schutzmarkierung `RESN`). Ohne Bestätigung lässt sich das Profil nicht speichern.

> [!IMPORTANT] Schutzmarkierungen gelten immer
> Als **Privat** oder **Vertraulich** gekennzeichnete Personen ([Abschnitt 2.1.6](#216-revisionssichere-änderungsverfolgung)) sowie Personen, bei denen die gesetzlichen Schutzfristen nicht sicher abgelaufen sind (lebende, jüngst verstorbene oder nur unscharf datierte Personen), bleiben in Cloud-Profilen verdeckt. Auch lokal bleiben privat oder vertraulich markierte Einträge standardmäßig geschützt. Die Einstufung erfolgt bewusst konservativ und ersetzt keine rechtliche Beratung.

#### Was ist das Ergebnis?
Eine KI sieht höchstens, was die gewählte Stufe erlaubt. Im Zugriffsprotokoll ist je Zugriff vermerkt, wie viele Datensätze geliefert und wie viele geschützt zurückgehalten wurden.

---

### 2.9.5 KI-Vorschlagskorb (Human-in-the-Loop)

#### Was macht die Funktion?
Alle Änderungswünsche einer KI werden zunächst nur als **ungeprüfte Entwürfe** im **KI-Vorschlagskorb** gesammelt. Ihre Kerndaten ändern sich erst, wenn Sie einen Vorschlag ausdrücklich freigeben. Jeder Eintrag trägt die Kennzeichnung **„KI-Entwurf (ungeprüft)“**.

Es gibt vier Arten von Vorschlägen:
* **Transkriptions-Extrakt:** aus Quellen (z. B. Kirchenbüchern) herausgelesene Personendaten.
* **Feldkorrektur:** Änderungsvorschlag für ein einzelnes Feld einer Person oder Familie.
* **Dubletten-Kandidat:** zwei Einträge, die vermutlich dieselbe Person sind.
* **Chronik-Entwurf:** Text-Entwurf für ein Kapitel Ihres Familienbuchs.

#### Wie bediene ich sie?
1. Offene Vorschläge zeigt in der Kopfzeile das Badge **„KI-Vorschlagskorb (n)“** an. Ein Klick öffnet den Dialog **„KI-Vorschlagskorb (Human-in-the-Loop)“**.
2. Prüfen Sie jeden Eintrag. Bei Korrekturen vergleicht die Tabelle **„Zielfeld“**, **„Aktuell“** und **„Vorschlag“**.
3. Entscheiden Sie:
   * **„Übernehmen“:** Die Änderung wird gespeichert, und der Zeitstempel der letzten Änderung der Person wird aktualisiert ([Abschnitt 2.1.6](#216-revisionssichere-änderungsverfolgung)).
   * **„Verwerfen“:** Der Vorschlag wird gelöscht, Ihre Daten bleiben unverändert.
   * **„Im Merge-Dialog öffnen“:** Bei Dubletten-Kandidaten öffnen Sie die Merge-Maske ([Abschnitt 2.7.6](#276-datenbankbereinigung--selektiver-personen-merge)) und führen die Einträge dort selektiv zusammen.

> [!NOTE] Gesperrte Einträge
> Ist der betroffene Datensatz mit dem Schreibschutz **Gesperrt** markiert, weist der Dialog darauf hin, und die Übernahme ist blockiert. Heben Sie die Sperre bei Bedarf zuvor bewusst auf ([Abschnitt 2.1.6](#216-revisionssichere-änderungsverfolgung)).

#### Was ist das Ergebnis?
Sie behalten die volle Kontrolle: Nichts, was eine KI vorschlägt, ändert Ihren Datenbestand ohne Ihre Freigabe. Geprüfte Chronik-Entwürfe können Sie als Textgrundlage in Ihre Kapitel-Einleitungen ([Abschnitt 2.6.4](#264-druckfertige-buchchroniken-mit-latex-erzeugen)) übernehmen.

---

### 2.9.6 Zugriffsprotokoll (Audit-Log) & Not-Aus

#### Was macht die Funktion?
LineageGraph protokolliert jeden Zugriff eines KI-Clients lokal. Zusätzlich beenden Sie den Server jederzeit mit einem Klick.

#### Wie bediene ich sie?
1. **Zugriffe einsehen:** Im Reiter **„MCP-Server“** zeigt das **„Lokale Zugriffsprotokoll (Audit-Log)“** je Zugriff **„Zeitpunkt“**, **„Client“**, **„Tool“**, **„Tier“**, **„Zurück / Geschützt“** (gelieferte bzw. zurückgehaltene Datensätze) und **„Status“**. **„Aktualisieren“** lädt die Liste neu.
2. **Exportieren:** Das Protokoll lässt sich als Datei ablegen (JSON oder CSV).
3. **Leeren:** **„Leeren“** und anschließend **„Wirklich leeren“** löschen alle Einträge.
4. **Beenden:** **„Stoppen“** schließt den Port. Mit **„MCP stoppen (Not-Aus)“** beenden Sie den Server sofort und deaktivieren zugleich den automatischen Start.

#### Was ist das Ergebnis?
Sie können jederzeit nachvollziehen, welcher Client wann welche Daten erhalten hat, und den Zugang sofort sperren. Für den vollständigen Praxisablauf siehe [Abschnitt 4.6](#46-ki-assistenz-über-den-mcp-server-mit-vorschlagskorb).

---

# Kapitel 3: Praktische Tipps, Fehlersicherheiten & Best Practices

## 3.1 Das zweistufige Sicherheitskonzept gegen Datenverlust
Das versehentliche Löschen eines Stammbaums kann die Forschungsarbeit vieler Jahre vernichten. LineageGraph schützt Sie daher dreifach:
1. **Zwei getrennte Hürden:** Ein Stammbaum wird niemals mit einem einzigen Klick entfernt. Sie müssen den Löschwunsch in zwei aufeinanderfolgenden Fenstern ausdrücklich bestätigen.
2. **Abbrechen hat Vorrang (Autofokus):** In beiden Fenstern ist der Button **„Abbrechen“** farblich hervorgehoben und besitzt den Tastaturfokus. Wenn Sie aus Schreck oder Versehen die `Enter`- oder `Leertaste` drücken, bricht der Vorgang sofort ab.
3. **Isolierte Speicherung:** Jeder Stammbaum liegt in einer separaten Datei. Selbst wenn Sie einen Stammbaum löschen, bleiben alle anderen Stammbäume absolut unberührt.

> [!WARNING] Grenzen der automatischen Sicherungen
> Automatische Sicherheitskopien entstehen nur vor dem Löschen von Personen oder Zweigen (**„Vor Löschung“**), vor dem Zusammenführen einzelner Personen (**„Vor Merge“**) und vor dem Wiederherstellen einer Sicherung (**„Vor Restore“**). **Keine** automatische Sicherung gibt es vor dem **GEDCOM-Import im Modus „Aktiven Stammbaum komplett ersetzen“** und vor dem **3-Wege-Merge**. Legen Sie vor beiden Vorgängen immer selbst ein **„Backup jetzt erstellen“** an ([Abschnitt 1.6](#16-speicherort-netzlaufwerke-backups--datumsformat)). Ein im Netzwerk auf einem anderen Rechner geöffneter Stammbaum lässt sich zudem nicht löschen ([Abschnitt 1.6.1](#161-netzlaufwerke--gemeinsames-arbeiten-im-netzwerk)).

---

## 3.2 Warum der Schutz vor Verwandtschaftsschleifen unverzichtbar ist
In der manuellen Genealogie passiert schnell ein Tippfehler: Aus Versehen wählt man beim Urgroßvater dessen eigenen Enkel als Vater aus.
* **Die Gefahr:** Ohne Schutz geraten Stammbaum-Programme bei solchen „Zeitschleifen“ in Endlosberechnungen und stürzen ab.
* **Die Lösung von LineageGraph:** Bevor eine Elternzuweisung gespeichert wird, prüft das Programm im Hintergrund blitzschnell den gesamten Vorfahrenbaum. Wird erkannt, dass die Zielperson bereits ein biologischer Nachkomme ist, wird das Speichern blockiert und eine verständliche Fehlermeldung ausgegeben.

---

## 3.3 Der sichere Umgang mit Personenabgleichen beim Merge
Wenn Sie neue Daten in einen bestehenden Stammbaum einpflegen, beachten Sie folgende Best Practices:
* **Vorab sichern:** Der 3-Wege-Merge legt keine automatische Sicherung an. Erstellen Sie vor einem großen Merge ein **„Backup jetzt erstellen“** und speichern Sie zusätzlich Ihren Stammbaum als GEDCOM-Datei ab.
* **Konfliktfilter nutzen:** Lassen Sie sich im Import-Assistenten zuerst die Zeilen mit dem Status *„Nur mit Konflikten“* anzeigen. Prüfen Sie bei abweichenden Geburts- oder Sterbedaten genau, welche Quelle glaubwürdiger ist.
* **Ergänzungen begrüßen:** Bei Datenfeldern, die in Ihrer Datenbank bisher leer waren, übernimmt das System automatisch die neuen Angaben aus der Importdatei – Sie gewinnen wertvolle Informationen hinzu, ohne Bestehendes zu gefährden.

---

## 3.4 Empfohlene Arbeitsabläufe für die Familienforschung

1. **Strukturierter Beginn:**
   * Legen Sie für jede Hauptlinie Ihrer Familie ein eigenes Projekt an.
   * Definieren Sie frühzeitig die ältesten bekannten Spitzenahnen als **Stammahnen**, um die Vorteile der automatischen Henry-Nummerierung voll auszuschöpfen.
2. **Effiziente Datenerfassung:**
   * Nutzen Sie für die rasche Erfassung von Urkunden die **Tabellenansicht** mit dem **Editier-Modus**.
   * Nutzen Sie für die visuelle Kontrolle und das Aufspüren von Forschungslücken den **interaktiven Stammbaum-Canvas**.
3. **Ergebnisse präsentieren:**
   * Für den schnellen Austausch in der Familie: Teilen Sie Ihren Stammbaum über **„Teilen & Mobil (iOS / Android)“** als verschlüsselte **`.lgview`-Datei** oder statisches **PWA-Web-Paket (`.zip`)** – Ihre Verwandten können direkt auf Smartphone, Tablet oder PC stöbern.
   * Für runde Geburtstage oder Familientreffen: Gestalten Sie im **Design Studio** ein Wappen-Poster und exportieren Sie es als hochauflösendes **PNG** oder **SVG** für den Copyshop.

---

## 3.5 Tastaturkürzel-Referenz

Alle Tastaturkürzel von LineageGraph auf einen Blick. Unter macOS ersetzt die Befehlstaste (`⌘`) die Taste `Strg`. In Eingabefeldern sind die Design-Studio-Kürzel zum Rückgängigmachen und Wiederholen bewusst inaktiv, damit normale Texteingaben nicht beeinträchtigt werden.

### Design Studio

| Kürzel | Wirkung | Siehe |
| :--- | :--- | :--- |
| `Strg + Z` | Letzte Änderung rückgängig machen | [2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen) |
| `Strg + Y` oder `Strg + Umschalt + Z` | Rückgängig gemachte Änderung wiederholen | [2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen) |
| `Esc` | Laufende Zonenzeichnung abbrechen bzw. Zeichenwerkzeug beenden; Wegpunkt-Auswahl aufheben; Gruppen-Trennwerkzeug beenden; andernfalls die aktuelle Auswahl aufheben | [2.4.7](#247-zielzonen-auto-placement--prüfungen), [2.4.8](#248-feinsteuerung-wegpunkte-ebenen-andocken--harmonisierung) |
| `Enter` | Polygon-Zielzone abschließen (ab drei Punkten) | [2.4.7](#247-zielzonen-auto-placement--prüfungen) |
| `Entf` oder `Rücktaste` | Ausgewählten Wegpunkt entfernen | [2.4.8](#248-feinsteuerung-wegpunkte-ebenen-andocken--harmonisierung) |
| `Alt` + Klick auf eine Karte im Subbaum-Container | Einzelkarte statt Container auswählen | [2.4.6](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs) |
| `Alt` + Ziehen | Einzelkarte im Subbaum-Container verschieben; beim Ziehen von Linien-Griffen das Einrasten deaktivieren | [2.4.6](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs), [2.4.8](#248-feinsteuerung-wegpunkte-ebenen-andocken--harmonisierung) |
| `Alt` + Klick auf einen Wegpunkt | Wegpunkt entfernen | [2.4.8](#248-feinsteuerung-wegpunkte-ebenen-andocken--harmonisierung) |
| Doppelklick | Polygon abschließen; Wegpunkte bzw. Griffe zurücksetzen; Subbaum im isolierten Studio öffnen | [2.4.6](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs), [2.4.8](#248-feinsteuerung-wegpunkte-ebenen-andocken--harmonisierung) |

### Dialoge (Modale)

| Kürzel | Wirkung |
| :--- | :--- |
| `Esc` | Schließt bzw. bricht den geöffneten Dialog ab (z. B. Stammbaum oder Person löschen, Zusammenführungspartner wählen, Personen zusammenführen, Einstellungen, **„Neu in v…“**). Beim Herunterladen eines Updates ist Abbrechen mit `Esc` gesperrt. |
| `Enter` / `Leertaste` | Lösen die vorselektierte Schaltfläche aus; in den Löschdialogen ist das stets **„Abbrechen“** ([Abschnitt 3.1](#31-das-zweistufige-sicherheitskonzept-gegen-datenverlust)). |
| `Pfeil auf` / `Pfeil ab`, `Pos1` / `Ende` | Navigation in der Sprachauswahl ([Abschnitt 2.3.5](#235-sprache-umschalten-deutsch--englisch--französisch--portugiesisch)); `Enter` wählt, `Esc` schließt. |
| `Esc` während des Ziehens einer Tabellenspalte | Bricht das Verschieben der Spalte ab ([Abschnitt 2.3.1](#231-die-interaktive-datentabelle-nutzen)). |

### Handbuch-Fenster

| Kürzel | Wirkung |
| :--- | :--- |
| `Strg + F` | Springt in das Suchfeld **„Handbuch durchsuchen“** und markiert den Inhalt |
| `Enter` | Nächster Treffer |
| `Umschalt + Enter` | Vorheriger Treffer |
| `Esc` im Suchfeld | Suche löschen |

> [!NOTE] Hinweis zu `F5`
> `F5` (*Erstellen und Anzeigen*) und `Strg + Klick` sind Tastaturkürzel Ihres TeX-Editors, nicht von LineageGraph ([Abschnitt 2.6.4.2](#2642-latex-dateien-tex-öffnen-und-als-pdf-setzen-z-b-mit-miktex--texstudio)). Im Handbuch-Fenster selbst steht `F5` nicht zur Verfügung. Dort stehen außerdem die Schaltflächen für Schriftgröße, Inhaltsverzeichnis, Handbuchsprache und **„Drucken / PDF“** bereit.

---

# Kapitel 4: Praxis-Workflows (End-to-End-Arbeitsabläufe)

Die Kapitel 1 bis 3 beschreiben jede Funktion für sich. Dieses Kapitel zeigt, wie Sie mehrere Funktionen zu vollständigen Arbeitsabläufen verbinden. Einzelne Schaltflächen werden hier nicht erneut erklärt; die Verweise führen Sie jeweils zum ausführlichen Abschnitt.

| Workflow | Typischer Anlass |
| :--- | :--- |
| [4.1 Datenbereinigung nach einem GEDCOM-Import](#41-datenbereinigung-nach-einem-gedcom-import) | Sie haben eine fremde oder alte GEDCOM-Datei übernommen und möchten den Bestand verlässlich machen. |
| [4.2 Modularer Aufbau eines mehrbändigen Familienbuchs](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs) | Sie planen ein gedrucktes Familienbuch mit mehreren Stammlinien oder Bänden. |
| [4.3 Gemeinsame Forschung im Netzwerk](#43-gemeinsame-forschung-im-netzwerk) | Mehrere Personen pflegen denselben Stammbaum auf einem NAS oder Dateiserver. |
| [4.4 Vom Datenbestand zum Wandposter](#44-vom-datenbestand-zum-wandposter) | Sie möchten für ein Familientreffen ein druckreifes Schaubild gestalten. |
| [4.5 KI-gestütztes Layout großer Stammbäume (Zero-PII)](#45-ki-gestütztes-layout-großer-stammbäume-zero-pii) | Ein sehr großer Bestand soll ohne Weitergabe personenbezogener Daten in eine vorgegebene Außenform gebracht werden. |
| [4.6 KI-Assistenz über den MCP-Server mit Vorschlagskorb](#46-ki-assistenz-über-den-mcp-server-mit-vorschlagskorb) | Ein KI-Assistent soll Lücken, Dubletten und Auffälligkeiten aufspüren, ohne Ihre Kerndaten zu verändern. |

---

## 4.1 Datenbereinigung nach einem GEDCOM-Import

### Ziel & Anwendungsfall
Nach der Übernahme einer GEDCOM-Datei aus einem anderen Programm oder von einem Verwandten enthält der Bestand häufig doppelte Personen, abgetrennte Teilbäume, abweichende Schreibweisen, unplausible Verwandtschaftsangaben und unvollständige Lebensdaten. Dieser Ablauf führt Sie von der sicheren Übernahme über die Bereinigung bis zu einem geprüften, geschützten und gesicherten Datenbestand.

### Beteiligte Module & Voraussetzungen
- **Import-Assistent** und **3-Wege-Abgleich** ([Abschnitt 2.5](#25-gedcom-import--3-wege-datenabgleich))
- **Forschung** mit Lücken-Finder und Insel-Finder ([Abschnitt 2.7](#27-forschungsassistent--lücken-finder))
- **Tabelle** im Editier-Modus sowie **Detail-Panel** ([Abschnitt 2.1.2](#212-tabellarische-massenbearbeitung-im-editier-modus), [Abschnitt 2.3.3](#233-das-eintragsdetail-panel-inspektor))
- **Statistik**, Reiter **„Qualität & Struktur“** ([Abschnitt 2.8](#28-statistik--genealogische-auswertungen))
- **Einstellungen** für Backups und Stammahnen ([Abschnitt 1.6](#16-speicherort-netzlaufwerke-backups--datumsformat), [Abschnitt 2.2.1](#221-stammahnen-probanden--zentrale-stämme--substämme-verwalten))
- Voraussetzung: Die GEDCOM-Datei (`.ged`, `.gedcom` oder `.gdz`) liegt lokal vor, und Sie wissen, ob sie einen eigenständigen Bestand oder eine Ergänzung zu Ihrem vorhandenen Stammbaum darstellt.

### Schritt-für-Schritt-Ablauf
1. **Ausgangsstand sichern:** Legen Sie unter **„⚙️ Einstellungen“** → **„Speicherort & Daten“** mit **„Backup jetzt erstellen“** eine Sicherung des aktiven Stammbaums an (siehe [Abschnitt 1.6](#16-speicherort-netzlaufwerke-backups--datumsformat)). Ergänzend können Sie den Bestand als GEDCOM-Datei ablegen ([Abschnitt 2.6.1](#261-gedcom-teilmengen-exportieren)).
   * *Hinweis:* Die automatischen Sicherheitskopien greifen nur bei bestimmten Aktionen (Löschen von Personen oder Zweigen, Zusammenführen einzelner Personen, Wiederherstellen). Die Übernahme einer GEDCOM-Datei, ob als **„Aktiven Stammbaum komplett ersetzen“** oder als **„Zusammenführung jetzt ausführen“**, legt keine eigene Sicherung an. Sichern Sie daher vorab bewusst selbst.
2. **Import-Modus wählen:** Importieren Sie die Datei über **„GEDCOM-Datei importieren“** ([Abschnitt 2.5.1](#251-gedcom-dateien-importieren-neues-projekt-vs-ersetzen)).
   * Für einen fremden, eigenständigen Bestand wählen Sie **„Neues Projekt anlegen (eigener Stammbaum)“**. Der bisherige Stammbaum bleibt unberührt, und Sie können in Ruhe bereinigen.
   * Für eine aktualisierte Datei zu einem bereits gepflegten Stammbaum wählen Sie **„In bestehenden Stammbaum einpflegen (Update / Merge)“** und fahren mit Schritt 3 fort.
3. **Unterschiede prüfen statt blind übernehmen (nur Merge):** Prüfen Sie nach **„Abgleich & Vorschau laden...“** zunächst die Reiter **„Nur mit Konflikten“** und **„Neue Personen“** ([Abschnitt 2.5.2](#252-der-intelligente-abgleich-assistent-staging--erkennung), [Abschnitt 2.5.3](#253-differentieller-3-wege-merge-mit-konfliktlösung)). Entscheiden Sie je Feld zwischen **„DB“** und **„Import“**. Für Zusatzattribute und Notizen legen Sie fest, ob Ihr Bestand erhalten bleibt, überschrieben oder ergänzt wird. Falsch erkannte Zuordnungen lösen Sie über **„Zuordnung lösen (als neu anlegen)“**.
   * *Hinweis:* Personen mit dem Schutz **„Gesperrt“** bleiben standardmäßig auf **„DB“** und werden von Sammel-Übernahmen ausgenommen ([Abschnitt 2.1.6](#216-revisionssichere-änderungsverfolgung)). Sperren Sie deshalb vor einem Merge Ihre bereits sicher belegten Einträge.
4. **Stammahnen festlegen:** Definieren Sie die Spitzenahnen des importierten Bestands als Stammahnen, damit Henry-Codes, Generationen und Stamm-Filter zur Verfügung stehen ([Abschnitt 2.2.1](#221-stammahnen-probanden--zentrale-stämme--substämme-verwalten), [Abschnitt 2.2.2](#222-das-henry-zählsystem-verstehen--berechnen)).
5. **Abgetrennte Zweige finden:** Öffnen Sie **„🔬 Forschung“** → **„🏝️ Isolierte Zweige & Inseln“** ([Abschnitt 2.7.5](#275-erkennung-und-analyse-isolierter-zweige-insel-finder)). Arbeiten Sie die Inseln nach der Kennzahl **„💡 Mit Vorschlägen“** ab:
   * **🔀 Duplikat:** Führen Sie die beiden Einträge über **„🔀 Zusammenführen...“** zusammen ([Abschnitt 2.7.6](#276-datenbankbereinigung--selektiver-personen-merge)).
   * **🌿 Verwandtschaft:** Verknüpfen Sie die Insel direkt als Elternteil, Kind oder Partner mit dem Hauptstamm.
   * **Bewusst getrennte Fragmente:** Markieren Sie sie als **„Bewusst separat“** oder **„Ignoriert“**, damit sie nicht länger in der offenen Arbeitsliste erscheinen.
   * Echte Fehleinträge entfernen Sie über **„🗑️ Zweig löschen“**.
   * *Hinweis:* Vor jedem Zusammenführen und Löschen legt LineageGraph automatisch eine Sicherheitskopie an. In der Backup-Liste der **Einstellungen** erkennen Sie sie an den Bezeichnungen **„Vor Merge“** bzw. **„Vor Löschung“** und können sie bei Bedarf wiederherstellen.
6. **Unplausible Verwandtschaft und Kennungen korrigieren:** Korrigieren Sie Fehler im **Editier-Modus** der **Tabelle** ([Abschnitt 2.1.2](#212-tabellarische-massenbearbeitung-im-editier-modus)) und im **Detail-Panel** ([Abschnitt 2.1.3](#213-elternteile-zuweisen--schutz-vor-zirkelbezügen), [Abschnitt 2.1.4](#214-ehen-partnerschaften-und-scheidungen-pflegen), [Abschnitt 2.1.5](#215-kinder-zuweisen-und-familienverbindungen-lösen)).
   * *Hinweis:* Beim Ändern einer Kennung prüft LineageGraph sofort das GEDCOM-Format und die Eindeutigkeit. Elternzuweisungen, die einen Zirkelbezug erzeugen würden, werden abgelehnt. Eine Person kann weder mit sich selbst als Partner noch als eigenes Kind verknüpft werden.
7. **Lücken sichtbar machen:** Wechseln Sie in **„🔬 Forschung“** zum Lücken-Finder ([Abschnitt 2.7.1](#271-automatische-lückenerkennung--genealogische-heuristiken)), und passen Sie bei Bedarf die Schwellenwerte an ([Abschnitt 2.7.4](#274-schwellenwerte--recherche-portale-konfigurieren-einstellungen)). Setzen Sie die Lücken im Forschungsdossier auf **„In Recherche“**, **„Erledigt“** oder **„Ignoriert“** ([Abschnitt 2.7.3](#273-personenzentriertes-forschungsdossier-lücken-matrix--batch-aktionen)).
8. **Qualität gegenprüfen:** Kontrollieren Sie in **„📊 Statistik“** → **„Qualität & Struktur“** die Vollständigkeit von Lebensdaten und Orten sowie die Implex-Analyse. Auffällige Balken oder Zeilen führen per Drilldown direkt zu den betroffenen Personen.
9. **Geprüfte Einträge schützen und Abschlussstand sichern:** Kennzeichnen Sie verifizierte Personen als **„Gesperrt“**. Klicken Sie danach in den Einstellungen auf **„Henry-Codes neu berechnen“**, falls Sie Geburtsdaten von Kindern korrigiert haben, und legen Sie erneut ein **„Backup jetzt erstellen“** an.

### Gesamtergebnis
Sie verfügen über einen deduplizierten, zusammenhängenden und geprüften Stammbaum mit gültigen Kennungen und aktuellen Henry-Codes. Verbleibende Lücken liegen als priorisierte Forschungsaufgaben vor, geprüfte Einträge sind gegen Überschreiben geschützt, und eine Sicherung dokumentiert den bereinigten Stand. Dieser Bestand ist die Grundlage für die Workflows in [4.2](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs) und [4.4](#44-vom-datenbestand-zum-wandposter) sowie für jeden Export im **Export-Center** ([Abschnitt 2.6](#26-export-center--chronik-erstellung)).

---

## 4.2 Modularer Aufbau eines mehrbändigen Familienbuchs

### Ziel & Anwendungsfall
Dieser Ablauf wird benötigt, wenn Ihre Familienforschung mehrere Stammlinien umfasst und als gedrucktes Buch erscheinen soll: ein Band je Stammahn, jeweils gegliedert in Stamm-Kapitel mit eigenen Einleitungen. Am Ende steht ein dauerhaft aktualisierbares LaTeX-Projekt, bei dem Ihre eigenen Texte und die automatisch erzeugten Daten sauber getrennt bleiben.

### Beteiligte Module & Voraussetzungen
- **Einstellungen**, Reiter **„Stammahnen & Stämme“** ([Abschnitt 2.2.1](#221-stammahnen-probanden--zentrale-stämme--substämme-verwalten))
- **Forschung** und **Statistik** zur Beurteilung der Reife einzelner Stämme ([Abschnitt 2.7](#27-forschungsassistent--lücken-finder), [Abschnitt 2.8](#28-statistik--genealogische-auswertungen))
- **Design Studio** mit Zweig-Designs, optional als Datenquelle des Buchs ([Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen), [Abschnitt 2.4.6](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs))
- **Export-Center**, Reiter **„Druckformat (LaTeX)“** ([Abschnitt 2.6.4](#264-druckfertige-buchchroniken-mit-latex-erzeugen))
- Voraussetzung: bereinigter Datenbestand (siehe [4.1](#41-datenbereinigung-nach-einem-gedcom-import)), eine installierte TeX-Distribution sowie ein TeX-Editor ([Abschnitt 2.6.4.2](#2642-latex-dateien-tex-öffnen-und-als-pdf-setzen-z-b-mit-miktex--texstudio)).

### Schritt-für-Schritt-Ablauf
1. **Bände festlegen:** Entscheiden Sie, welche Spitzenahnen je einen Band bilden. Legen Sie diese unter **„⚙️ Einstellungen“** → **„Stammahnen & Stämme“** über **„Festlegen & Berechnen“** an ([Abschnitt 2.2.1](#221-stammahnen-probanden--zentrale-stämme--substämme-verwalten)). Vergeben Sie sprechende Namen, Kürzel und Farben, denn sie erscheinen später in Überschriften und Stamm-Badges.
2. **Kapitel als Stämme definieren:** Legen Sie unterhalb jedes Stammahns die Stämme und Substämme an, die später Kapitel werden sollen. Für regelmäßige Gliederungen nutzen Sie die **Schnellanlage nach Generation**; einzelne Zweige definieren Sie direkt im **Detail-Panel** über **„Diesen Zweig als Stamm definieren“** ([Abschnitt 2.3.3](#233-das-eintragsdetail-panel-inspektor)).
   * *Hinweis:* Entfernen Sie später einen Stammahn, bietet LineageGraph an, dessen Stämme als **verwaist aufzubewahren** (empfohlen). Sie lassen sich beim erneuten Festlegen reaktivieren oder gezielt bereinigen. Die Stammbearbeitung ist in der **Freien Ansicht** schreibgeschützt; wählen Sie dafür einen Stammahn-Reiter.
3. **Nummerierung prüfen:** Kontrollieren Sie die [Henry-Codes](#glossar-henry-system) in der **Tabelle** ([Abschnitt 2.2.2](#222-das-henry-zählsystem-verstehen--berechnen)), und filtern Sie über den **Stamm-Filter** jedes Kapitel einzeln ([Abschnitt 2.3.1](#231-die-interaktive-datentabelle-nutzen)).
4. **Reife der Kapitel beurteilen:** Vergleichen Sie in **„📊 Statistik“** → **„Qualität & Struktur“** die **Stamm-Vergleichstabelle**, und schließen Sie in **„🔬 Forschung“** mit dem **Stamm-Filter** die wichtigsten Lücken je Kapitel ([Abschnitt 2.7.1](#271-automatische-lückenerkennung--genealogische-heuristiken)).
5. **Optional: Kapitel im Design Studio gestalten:** Lagern Sie die definierten Stämme über **„🌿 Stämme“** als Zweig-Designs aus und gestalten Sie sie getrennt ([Abschnitt 2.4.6](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs)). Speichern Sie den Arbeitsstand ([Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)). Er steht anschließend im Druckformat-Reiter als **Datenquelle** zur Verfügung.
6. **Datenquelle je Band einstellen:** Wählen Sie im Reiter **„Druckformat (LaTeX)“** unter **„Datenquelle & Linienführung“** den Stammahn des Bandes (oder einen Design-Arbeitsstand), die Linienführung und die Generationstiefe ([Abschnitt 2.6.4](#264-druckfertige-buchchroniken-mit-latex-erzeugen)). Wählen Sie die auszugebenden Stämme im Bereich **„Stämme & Substämme“**.
   * *Hinweis:* Alle Einstellungen werden pro Stammahn im Projekt gespeichert. Jeder Band behält so seine eigene Konfiguration.
7. **Einheitliches Erscheinungsbild für alle Bände:** Richten Sie über **„⚙️ Erscheinungsbild & Textmaske“** einmal eine Vorlage ein und speichern Sie sie als eigene Vorlage ([Abschnitt 2.6.4.1](#2641-erscheinungsbild--textmaske-latex-im-detail)). Wählen Sie dieselbe Vorlage bei jedem weiteren Band. Aktivieren Sie bei Bedarf Personen- und Ortsregister, **Stamm-Fortführungsverweise** und **Implex-Verweise**, damit Querverbindungen zwischen den Kapiteln im Buch auffindbar bleiben.
8. **Buchprojekt je Band anlegen:** Wählen Sie je Band einen eigenen **Buch-Projektordner**. Erzeugen Sie dort über **„Starter-Projekt (Master .tex) anlegen…“** eine kompilierbare Master-Datei, und legen Sie im Bereich **„Stämme & Substämme“** die Einleitungsdateien der Kapitel an.
9. **Synchronisieren:** Starten Sie **„export/ synchronisieren“** (alternativ den **Einmal-Export**).
   * *Hinweis:* Der Sync schreibt ausschließlich in `export/`. Ihre Master-Datei und alle Dateien in `texte/intros/` werden nie überschrieben; die Rückmeldung nennt die Zahl der geschützten Dateien. Benennen Sie einen Stamm später um, findet LineageGraph die zugehörige Einleitung weiterhin.
10. **PDF setzen:** Öffnen Sie in Ihrem TeX-Editor die Master-Datei, und setzen Sie das Buch wie in [Abschnitt 2.6.4.2](#2642-latex-dateien-tex-öffnen-und-als-pdf-setzen-z-b-mit-miktex--texstudio) beschrieben.
11. **Fortschreiben:** Pflegen Sie neue Erkenntnisse im Stammbaum, und wiederholen Sie nur Schritt 9 und 10. Ihre Vorworte, Widmungen und Intro-Texte bleiben erhalten.

### Gesamtergebnis
Sie erhalten pro Band ein eigenständiges, mit einem Klick aktualisierbares LaTeX-Projekt mit Stamm-Kapiteln, Einleitungen, Register und Querverweisen. Die zentral definierten Stämme liefern dabei dieselben Namen, Kürzel und Farben in Tabelle, **Stammbaum-Canvas**, **Design Studio**, **Statistik**, **Forschung**, **Teilen & Mobil (PWA)** und LaTeX-Export. Als Begleitmedien können Sie aus demselben Bestand eine verschlüsselte [`.lgview`-Freigabe / PWA](#265-plattformübergreifendes-teilen--mobil-ios--android--pwa) für die Familie und einen [Posterdruck](#44-vom-datenbestand-zum-wandposter) erzeugen.

---

## 4.3 Gemeinsame Forschung im Netzwerk

### Ziel & Anwendungsfall
Mehrere Familienmitglieder oder Forscher pflegen denselben Stammbaum von verschiedenen Rechnern aus (z. B. auf einem NAS oder einer Windows-Freigabe). Dieser Ablauf beschreibt die Einrichtung, die Arbeitsteilung in der Forschung, den Umgang mit Konflikten sowie die Absicherung und Weitergabe des Bestands.

### Beteiligte Module & Voraussetzungen
- **Einstellungen**, Reiter **„Speicherort & Daten“** ([Abschnitt 1.6](#16-speicherort-netzlaufwerke-backups--datumsformat), [Abschnitt 1.6.1](#161-netzlaufwerke--gemeinsames-arbeiten-im-netzwerk))
- **Forschung**: Lücken-Matrix, Dossiers und Insel-Finder ([Abschnitt 2.7](#27-forschungsassistent--lücken-finder))
- **Tabelle** und **Design Studio** mit Konfliktbannern ([Abschnitt 2.1.2](#212-tabellarische-massenbearbeitung-im-editier-modus), [Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen))
- **Export-Center** für die Weitergabe an Personen ohne Netzwerkzugang ([Abschnitt 2.6](#26-export-center--chronik-erstellung))
- Voraussetzung: eine Freigabe mit Schreibrechten für alle Beteiligten und ein stabiles Netzwerk oder VPN.

### Schritt-für-Schritt-Ablauf
1. **Freigabe bereitstellen (erster Rechner):** Tragen Sie in **„Speicherort & Daten“** das Netzlaufwerk oder den UNC-Pfad ein, und wählen Sie **„Daten verschieben“** oder **„Daten kopieren“** ([Abschnitt 1.6.1](#161-netzlaufwerke--gemeinsames-arbeiten-im-netzwerk)). Sichern Sie vorab den bisherigen Bestand ([Abschnitt 1.6](#16-speicherort-netzlaufwerke-backups--datumsformat)).
   * *Hinweis:* LineageGraph prüft Erreichbarkeit und Schreibrechte vorab. Das Verschieben ist nur möglich, solange keine weitere Instanz im bisherigen Ordner aktiv ist.
2. **Weitere Rechner anbinden:** Wählen Sie denselben Pfad, und nutzen Sie den Modus **„Nur Verzeichnis wechseln“**, damit nichts überschrieben wird.
3. **Anzeigenamen vergeben:** Tragen Sie bei jedem Teilnehmer einen eindeutigen **„Anzeigename für Mehrbenutzer-Sync“** ein (z. B. `Anna (Laptop)`), damit in der Übersicht **„Parallel aktiv“** erkennbar ist, wer gerade woran arbeitet.
4. **Zuständigkeiten abstecken:** Teilen Sie den Bestand nach Stämmen auf. Jeder Teilnehmer arbeitet im **Stamm-Filter** der **Tabelle** ([Abschnitt 2.3.1](#231-die-interaktive-datentabelle-nutzen)) und in der **Forschung** an seinem Stamm ([Abschnitt 2.7.1](#271-automatische-lückenerkennung--genealogische-heuristiken)). Vereinbaren Sie, dass die Design-Studio-Arbeit an einem Dokument jeweils nur eine Person übernimmt.
5. **Forschungsstand sichtbar machen:** Setzen Sie Lücken im Forschungsdossier auf **„In Recherche“** und halten Sie Fundstellen im Notizfeld fest ([Abschnitt 2.7.3](#273-personenzentriertes-forschungsdossier-lücken-matrix--batch-aktionen)). Änderungen anderer Teilnehmer werden automatisch erkannt und nachgeladen. Nutzen Sie die **Recherche-Leiste** der Portale ([Abschnitt 2.7.2](#272-kontextuelle-recherche-empfehlungen--konfigurierbare-online-archiv-suche)).
6. **Gesicherte Erkenntnisse schützen:** Kennzeichnen Sie abschließend geprüfte Personen als **„Gesperrt“** ([Abschnitt 2.1.6](#216-revisionssichere-änderungsverfolgung)). Die Markierung schützt vor versehentlichen Änderungen in Tabelle und Detail-Panel sowie vor Sammel-Übernahmen in einem späteren Merge.
7. **Konflikte auflösen:** Erscheint das Konfliktbanner, gehen Sie wie in [Abschnitt 1.6.1](#161-netzlaufwerke--gemeinsames-arbeiten-im-netzwerk) beschrieben vor: in der Tabelle mit **„Verwerfen & neu laden“**, im Design Studio mit **„Als Kopie speichern“**, **„Externe Version laden“** oder **„Trotzdem überschreiben“**. Speichern Sie bei unklarer Lage zuerst als Kopie.
8. **Regelmäßig sichern:** Legen Sie vor größeren Aktionen (Merge, Löschungen, Massenänderungen) ein **„Backup jetzt erstellen“** an, und sichern Sie in festen Abständen mit **„Alle Datenbanken in Ordner sichern…“** auf ein externes Medium ([Abschnitt 1.6](#16-speicherort-netzlaufwerke-backups--datumsformat), [Abschnitt 3.1](#31-das-zweistufige-sicherheitskonzept-gegen-datenverlust)).
   * *Hinweis:* Ein Stammbaum, der auf einem anderen Rechner geöffnet ist, kann nicht gelöscht werden; die Meldung nennt den betreffenden Rechner. Ein Rechner, der sich länger als etwa eine halbe Minute nicht mehr meldet, wird nicht mehr als „parallel aktiv“ angezeigt.
9. **Offline-Fallback beachten:** Ist die Freigabe beim Start nicht erreichbar, arbeitet LineageGraph im lokalen Standardverzeichnis. Erfassen Sie in diesem Zustand keine umfangreichen Änderungen, denn sie gelangen nicht auf das Netzlaufwerk. Verbinden Sie sich danach über **„Erneut verbinden“** wieder.
10. **Bestand an Externe weitergeben und Ergänzungen zurückholen:**
    * Für Verwandte ohne Netzzugang eignen sich eine [GEDCOM-Teilmenge](#261-gedcom-teilmengen-exportieren) oder ein verschlüsseltes [`.lgview`-Paket / PWA-Web-Paket](#265-plattformübergreifendes-teilen--mobil-ios--android--pwa) mit Rückmeldeformular.
    * Für die Übergabe des vollständigen Arbeitsstands nutzen Sie das passwortgeschützte **Projekt-Paket (`.lgproj`)** ([Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)). Es enthält den Datenbestand des aktiven Stammbaums (siehe Datenschutzhinweis in [Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)) und wird beim Import als neuer Stammbaum unter einem noch nicht vergebenen Namen angelegt. Geben Sie das Passwort getrennt vom Paket weiter.
    * Erhaltene Ergänzungen führen Sie über den Abgleich ein ([Abschnitt 2.5.2](#252-der-intelligente-abgleich-assistent-staging--erkennung)) und bereinigen sie wie in [4.1](#41-datenbereinigung-nach-einem-gedcom-import).

### Gesamtergebnis
Alle Beteiligten arbeiten an einem gemeinsamen Datenbestand, sehen gegenseitig ihre Aktivität und Forschungsstände und sind vor Datenverlust durch Konflikte, Gerätewechsel und Fehlbedienung geschützt. Der gemeinsam gepflegte Stand fließt unmittelbar in **Statistik**, **Design Studio** und **Export-Center** ein: Jeder Teilnehmer kann jederzeit ein Buch ([4.2](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs)), ein Poster ([4.4](#44-vom-datenbestand-zum-wandposter)) oder eine Chronik aus dem aktuellen Stand erzeugen.

---

## 4.4 Vom Datenbestand zum Wandposter

### Ziel & Anwendungsfall
Für ein Familientreffen oder Jubiläum soll aus einem gepflegten Stammbaum ein großformatiges, gestaltetes Schaubild mit Wappen entstehen, das als Bilddatei zum Druck gegeben wird. Der Ablauf verbindet Datenpflege, Design Studio und Bildexport.

### Beteiligte Module & Voraussetzungen
- **Design Studio** ([Abschnitt 2.4](#24-stammbaum-design-studio))
- **Export-Center**, Reiter **„Design Mode Bild (PNG / JPG / SVG)“** ([Abschnitt 2.6.3](#263-stammbaum-bilder-exportieren-png--jpg--svg))
- Voraussetzung: vollständig erfasste Lebensdaten der darzustellenden Linie ([4.1](#41-datenbereinigung-nach-einem-gedcom-import)), definierter Stammahn und eine Grafikdatei (PNG, JPG oder SVG) für Wappen oder Hintergrund.

### Schritt-für-Schritt-Ablauf
1. **Datenbasis prüfen:** Kontrollieren Sie die darzustellende Linie auf fehlende Namen, Daten und unplausible Verbindungen ([Abschnitt 2.7.1](#271-automatische-lückenerkennung--genealogische-heuristiken)).
2. **Neues Design anlegen:** Klicken Sie im **Design Studio** auf **„📄 Neu“**, und wählen Sie Stammahn und Entwurfsnamen ([Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)).
3. **Umfang strukturieren:** Lagern Sie umfangreiche Nachkommenlinien als Zweig-Designs aus ([Abschnitt 2.4.6](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs)), und prüfen Sie Geschwistergruppen und Linienführung ([Abschnitt 2.4.2](#242-geschwistergruppen-track-routing-und-leitungsbrücken)). Korrigieren Sie einzelne Linien, Ebenenabstände und Gruppen bei Bedarf mit der Feinsteuerung ([Abschnitt 2.4.8](#248-feinsteuerung-wegpunkte-ebenen-andocken--harmonisierung)).
4. **Karten gestalten:** Wählen Sie Zeileninhalte, Schriftschnitt und Jahreszahlen-Darstellung passend zur Postergröße ([Abschnitt 2.4.3](#243-individuelle-kachel--und-zeilengestaltung)). Verwenden Sie auf großen Postern eher reduzierte Zeilen.
5. **Wappen einbinden:** Hinterlegen Sie das Wappen mit geeigneter Deckkraft ([Abschnitt 2.4.4](#244-hintergrundbilder--familienwappen-einbinden)).
6. **Zielzonen, Auto-Placement und Prüfungen nutzen:** Soll das Schaubild einer Form folgen (z. B. einem Wappenumriss), zeichnen Sie Zielzonen und lassen die Kacheln automatisch einpassen ([Abschnitt 2.4.7](#247-zielzonen-auto-placement--prüfungen)) oder nutzen den KI-Layout-Austausch ([4.5](#45-ki-gestütztes-layout-großer-stammbäume-zero-pii)). Haben Sie nach dem ersten Layout Personen ergänzt, platzieren Sie sie mit **„Neu-Einträge nachplatzieren“** nach. Solche Karten tragen einen Prüfhinweis: Arbeiten Sie die Liste im Inspektor-Reiter **„Prüfungen“** ab, und bestätigen Sie jede Karte oder alle gemeinsam über **„Alle erledigt“**.
   * *Hinweis:* Manuell fixierte Elemente (Pins) bleiben beim Auto-Placement an ihrer Stelle und sind im selben Reiter einsehbar; mit **„Alle entpinnen“** heben Sie alle Fixierungen auf.
7. **Speichern und absichern:** Sichern Sie den Entwurf über **„💾 Speichern“** → **„In Stammbaum speichern“**. Mit `Strg + Z` machen Sie Schritte rückgängig, mit `Strg + Y` stellen Sie sie wieder her ([Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)).
8. **Bild exportieren:** Wählen Sie im Export-Center den gespeicherten Zustand, das Format und die Auflösung **2x** ([Abschnitt 2.6.3](#263-stammbaum-bilder-exportieren-png--jpg--svg)). Für den Druck großer Formate empfiehlt sich **SVG**.
9. **Weitergeben:** Geben Sie das Bild an den Copyshop, oder teilen Sie den Entwurf als `.json`-Datei bzw. Projekt-Paket mit Mitgestaltern.

### Gesamtergebnis
Sie erhalten ein druckreifes Poster-Schaubild und einen gespeicherten Entwurf, der bei neuen Erkenntnissen schnell aktualisiert werden kann. Derselbe Arbeitsstand lässt sich im LaTeX-Export als Datenquelle für das Familienbuch ([4.2](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs)) nutzen.

---

## 4.5 KI-gestütztes Layout großer Stammbäume (Zero-PII)

### Ziel & Anwendungsfall
Bei sehr großen Beständen (mehrere hundert bis über tausend Personen in mehreren Stämmen) lässt sich ein Schaubild kaum noch von Hand anordnen. Dieser Ablauf bringt den Bestand mithilfe einer KI in eine vorgegebene oder KI-erzeugte Außenform (z. B. mehrere Baumkronen), **ohne dass Namen, Orte oder Daten Ihren Rechner verlassen**. Nur anonyme Kennungen, Kachelmaße und Verwandtschaftsstruktur werden weitergegeben.

### Beteiligte Module & Voraussetzungen
- **Design Studio**, Inspektor-Reiter **„✨ Layout & KI“** ([Abschnitt 2.9.1](#291-ki-layout-austausch-zero-pii-für-große-stammbäume--außenformen))
- **Zweig-Designs** der einzelnen Stämme ([Abschnitt 2.4.6](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs))
- **Einstellungen**, Reiter **„Lokale KI“**, falls die KI vollständig auf Ihrem Rechner laufen soll
- **Export-Center** ([Abschnitt 2.6.3](#263-stammbaum-bilder-exportieren-png--jpg--svg))
- Voraussetzung: gepflegter Bestand ([4.1](#41-datenbereinigung-nach-einem-gedcom-import)), definierte Stämme ([Abschnitt 2.2.1](#221-stammahnen-probanden--zentrale-stämme--substämme-verwalten)) und entweder ein KI-Dienst mit Coding-Fähigkeit oder ein lokal installiertes Ollama.

### Schritt-für-Schritt-Ablauf
1. **Stämme einzeln vorbereiten:** Gestalten Sie große Stämme zunächst isoliert als Zweig-Designs ([Abschnitt 2.4.6](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs)). Bei sehr großen Familien können Sie jeden Stamm zuerst in seine eigene Silhouette optimieren lassen und danach im Master einbetten.
2. **Rohpaket exportieren:** Öffnen Sie im Master-Design den Reiter **„✨ Layout & KI“**, und klicken Sie auf **„📤 Rohpaket exportieren…“**. Belassen Sie den Modus **„Strict Zero-PII (Standard)“**, und aktivieren Sie bei vorgefertigten Stammblöcken **„🧱 Eingebettete Teilbäume als feste Blöcke behandeln“**.
3. **Inhalt kontrollieren:** Prüfen Sie mit **„👁️ Live-Payload-Vorschau anzeigen“**, dass keine Klardaten enthalten sind. Eine Suche nach einem echten Nachnamen muss *0 Treffer* liefern.
   * *Hinweis:* Das Paket enthält nur Pseudonym-Kennungen. Die Zuordnung zu den echten Personen bleibt ausschließlich in Ihrer lokalen Datenbank.
4. **Layout optimieren:** Wählen Sie einen der beiden Wege:
   * **Datei-Weg:** Lassen Sie die `.lgai.json` (optional mit Wireframe-Bild und Arbeitsanweisung) von einem externen oder lokalen KI-Werkzeug bearbeiten. Das ist beliebig oft wiederholbar.
   * **Direkte lokale KI:** Richten Sie unter **„⚙️ Einstellungen“** → **„Lokale KI“** Ollama und ein Modell ein, und geben Sie anschließend im Feld **„🔒 Direkte lokale KI“** Ihren Wunsch ein (z. B. *„3 unterschiedlich große Baumkronen, Hauptstamm in der Mitte“*). Starten Sie mit **„Layout lokal per KI anpassen“**.
   * *Hinweis:* Die direkte KI-Ausführung ist technisch auf Ihren eigenen Rechner (`127.0.0.1`) beschränkt. Adressen im Internet oder Netzwerk werden blockiert.
5. **Ergebnis übernehmen:** Klicken Sie auf **„📥 KI-Layout importieren…“**, wählen Sie die bearbeitete Datei, und prüfen Sie den Prüfbericht (Überlappungen, Formtreue, Kreuzungen, geschützte Pins). Bestätigen Sie mit **„✨ Layout übernehmen & mit Echtdaten füllen“**.
   * *Hinweis:* Zuvor fixierte Elemente (Pins) bleiben unverändert; mit `Strg + Z` nehmen Sie die gesamte Übernahme zurück.
6. **Optional: Außenform aus einem Bild gewinnen:** Wandeln Sie mit **„🖼️ PNG-Konturmaske importieren“** eine Silhouette lokal in eine Vektor-Zielzone um.
7. **Nacharbeiten und speichern:** Korrigieren Sie einzelne Karten und Linien von Hand ([Abschnitt 2.4.2](#242-geschwistergruppen-track-routing-und-leitungsbrücken), [Abschnitt 2.4.3](#243-individuelle-kachel--und-zeilengestaltung)), und sichern Sie den Stand ([Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)).
8. **Drucken oder teilen:** Exportieren Sie für Großformate als **SVG** ([Abschnitt 2.6.3](#263-stammbaum-bilder-exportieren-png--jpg--svg)). Beim Teilen als `.lgproj`-Paket erhält der Empfänger das fertige Design ohne KI-Einrichtung.
   * *Hinweis:* Ein `.lgproj`-Paket enthält die vollständige Stammbaum-Datenbank (siehe Datenschutzhinweis in [Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)). Geben Sie es nur an vertrauenswürdige Personen weiter.

### Gesamtergebnis
Sie erhalten ein Schaubild großer Bestände, das der gewünschten Außenform folgt. Alle personenbezogenen Daten blieben lokal. Das Ergebnis fließt wie jedes andere Design in Bildexport, Poster ([4.4](#44-vom-datenbestand-zum-wandposter)) und LaTeX-Datenquelle ([4.2](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs)) ein.

---

## 4.6 KI-Assistenz über den MCP-Server mit Vorschlagskorb

### Ziel & Anwendungsfall
Ein KI-Assistent (z. B. Claude Desktop oder Antigravity) soll Ihren Bestand auf Lücken, Dubletten, unplausible Angaben und Chronik-Entwürfe untersuchen. LineageGraph stellt dazu einen lokalen MCP-Server bereit. Die KI sieht nur so viele Daten, wie das gewählte Profil erlaubt, und **kann Ihre Kerndaten nie direkt ändern**: Jeder Vorschlag landet zunächst im **KI-Vorschlagskorb** und wird erst nach Ihrer Freigabe übernommen.

### Beteiligte Module & Voraussetzungen
- **Einstellungen**, Reiter **„MCP-Server“** ([Abschnitt 2.9.3](#293-mcp-server-client-profile--werkzeuge), [Abschnitt 2.9.6](#296-zugriffsprotokoll-audit-log--not-aus)) und optional **„Lokale KI“** ([Abschnitt 2.9.2](#292-lokale-ki-ollama-einrichten))
- **KI-Vorschlagskorb** in der Kopfzeile ([Abschnitt 2.9.5](#295-ki-vorschlagskorb-human-in-the-loop))
- **Forschung** und **Merge-Maske** ([Abschnitt 2.7](#27-forschungsassistent--lücken-finder), [Abschnitt 2.7.6](#276-datenbankbereinigung--selektiver-personen-merge))
- Voraussetzung: ein MCP-fähiger KI-Client auf demselben Rechner und ein aktuelles Backup ([Abschnitt 1.6](#16-speicherort-netzlaufwerke-backups--datumsformat)).

### Schritt-für-Schritt-Ablauf
1. **Sichern:** Legen Sie vorab ein **„Backup jetzt erstellen“** an.
2. **Profil anlegen:** Öffnen Sie **„⚙️ Einstellungen“** → **„MCP-Server“**, vergeben Sie unter **„Neues Client-Profil anlegen“** einen Namen, wählen Sie die Art **„Cloud-sicher“** (Online-Dienst) oder **„Lokal (Ollama)“**, und aktivieren Sie nur die benötigten Fähigkeiten (z. B. **„Staging-Vorschläge“**, **„Recherche-Hinweise anhängen“**). Klicken Sie auf **„Profil anlegen“**.
   * *Hinweis:* Cloud-Profile erhalten höchstens pseudonymisierte oder historische Daten. Die Stufe **„Tier 2b · Historisch“** (Klardaten sehr alter Personen ohne Notizen) gilt nur nach ausdrücklichem Opt-in. Der Vollzugriff **„Tier 3 · Lokal voll“** sowie Medien und Scans sind lokalen Profilen vorbehalten. Als privat oder vertraulich gekennzeichnete Personen (`RESN`) bleiben geschützt.
3. **Token sichern:** Kopieren Sie das **Einmal-Token** sofort (**„Token kopieren“**), oder kopieren Sie das fertige Snippet mit **„mcpServers-JSON kopieren“** in die Konfiguration Ihres KI-Clients. Das Token wird nicht erneut angezeigt; bei Verlust nutzen Sie **„Token rotieren“**.
4. **Server starten:** Klicken Sie auf **„MCP-Server starten“**. Der Server ist standardmäßig ausgeschaltet und lauscht nur auf `127.0.0.1`. Die grüne Pille **„MCP aktiv (:Port)“** in der Kopfzeile zeigt den laufenden Betrieb und bietet **„Stopp“**. Lassen Sie **„Beim App-Start automatisch starten“** ausgeschaltet, sofern Sie den Server nicht dauerhaft benötigen.
5. **KI arbeiten lassen:** Beauftragen Sie den Assistenten z. B. mit der Lückensuche ([Abschnitt 2.7.1](#271-automatische-lückenerkennung--genealogische-heuristiken)), dem Aufspüren von Namensdubletten, einem Plausibilitätsscan oder mit Chronik-Entwürfen zu einzelnen Stämmen. Die KI arbeitet mit Pseudonymen statt Klarnamen.
6. **Vorschläge prüfen:** Das Badge **„KI-Vorschlagskorb (n)“** zeigt offene Entwürfe. Jeder Eintrag trägt die Kennzeichnung **„KI-Entwurf (ungeprüft)“** und ist als **„Transkriptions-Extrakt“**, **„Feldkorrektur“**, **„Dubletten-Kandidat“** oder **„Chronik-Entwurf“** gekennzeichnet. Vergleichen Sie bei Korrekturen die Spalten **„Aktuell“** und **„Vorschlag“**, und wählen Sie **„Übernehmen“** oder **„Verwerfen“**. Dublettenvorschläge öffnen Sie mit **„Im Merge-Dialog öffnen“** ([Abschnitt 2.7.6](#276-datenbankbereinigung--selektiver-personen-merge)).
   * *Hinweis:* Für Personen mit Schreibschutz **Gesperrt** ist die Übernahme blockiert ([Abschnitt 2.1.6](#216-revisionssichere-änderungsverfolgung)). Eine übernommene Änderung aktualisiert den Änderungszeitstempel der Person.
7. **Zugriffe kontrollieren:** Das **Zugriffsprotokoll (Audit-Log)** listet Zeitpunkt, Client, Werkzeug, Stufe sowie die Zahl der gelieferten und geschützten Datensätze. Sie können es exportieren oder mit **„Leeren“** löschen.
8. **Beenden:** Stoppen Sie den Server nach der Sitzung. Bei Verdacht auf Missbrauch beenden Sie ihn sofort mit **„MCP stoppen (Not-Aus)“**. Das stoppt den Server und deaktiviert den Autostart. Ein Profil löschen oder deaktivieren Sie, sobald der Zugang nicht mehr gebraucht wird.

### Gesamtergebnis
Sie nutzen KI-Unterstützung für Auswertung und Entwürfe, während Ihre Kerndaten ausschließlich durch Ihre eigene Freigabe verändert werden. Freigegebene Korrekturen und Zusammenführungen fließen in Forschung, Statistik und alle Exporte ein; Chronik-Entwürfe dienen als Textgrundlage für Ihr Familienbuch ([4.2](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs)). Zugangsdaten verbleiben außerhalb Ihrer Stammbaum-Datenbank und gelangen weder in Backups noch in `.lgproj`-Pakete oder geteilte Netzwerkordner.

---

# Anhang: Glossar genealogischer & technischer Fachbegriffe

Dieses Glossar erläutert die wichtigsten Fachbegriffe der Genealogie sowie spezifische Konzepte und Verfahren in LineageGraph.

---

## A.1 Genealogische Kernbegriffe

### <a id="glossar-proband"></a>Proband (Ausgangsperson / Stammahn)
* **Genealogische Definition:**  
  Der Begriff **Proband** (von lat. *probandus* = „der zu Prüfende“, im Plural *Probanden*) bezeichnet in der traditionellen Genealogie die zentrale Ausgangs- bzw. Testperson einer genealogischen Tafel.  
  * Bei einer **Ahnentafel (Vorfahrenforschung)** ist der Proband die Person der jüngsten Generation (Kekule-Nummer `1`), von der aus systematisch die Eltern (`2`, `3`), Großeltern (`4`–`7`) und weiteren Ahnen in die Vergangenheit erforscht werden.
  * Bei einer **Nachkommentafel (Deszendenz)** steht der Proband an der Spitze der Tafel und alle absteigenden Generationen (Kinder, Enkel, Urenkel) werden von ihm abgeleitet.
* **Bedeutung & Funktion in LineageGraph:**  
  In LineageGraph wird der Begriff **Proband** pragmatisch und gleichbedeutend mit **Stammahn** bzw. **aktiver Bezugsperson** verwendet:
  1. **Wurzel der Nummerierung:** Jeder definierte Proband bildet den Ausgangspunkt für die Berechnung des [Henry-Zählsystems](#glossar-henry-system). Er erhält ein individuelles Startkürzel (z. B. `1`, `A` oder `Linie-Nord`), von dem sich die Kennungen aller Nachkommen chronologisch ableiten.
  2. **Perspektivenwechsel per Klick:** Für jeden Probanden legt die Software automatisch einen eigenen Tab in der Navigationsleiste an. Ein Klick schaltet den gesamten Stammbaum-Canvas sowie die Tabellenfilter auf die jeweilige Linie um.
  3. **Fokus im Forschungsassistenten & Export:** Teilauswertungen, Buchchroniken und mobile `.lgview`/PWA-Exporte können gezielt auf die Nachkommen oder Vorfahren des gewählten Probanden eingegrenzt werden.

---

### <a id="glossar-stammahn"></a>Stammahn / Spitzenahn
* **Definition:**  
  Die älteste urkundlich gesicherte Stammeltern-Person (Stammvater oder -mutter), von der eine bestimmte Familie oder ein Namensast in gerader Linie abstammt.
* **In LineageGraph:**  
  Spitzenahnen bilden die obersten Wurzelknoten des Stammbaum-Graphen. Wenn Sie Spitzenahnen als Probanden definieren, ermöglicht dies die saubere Aufteilung komplexer Gesamtdatenbestände in übersichtliche Familienzweige.

---

### <a id="glossar-zirkelbezug"></a>Zirkelbezug (Verwandtschaftsschleife / Zyklus)
* **Definition:**  
  Ein logischer Datenfehler in einem Stammbaum, bei dem eine Person direkt oder über Umwege als Vorfahre ihrer eigenen Ahnen eingetragen wird (z. B. Großvater wird irrtümlich als Sohn seines eigenen Enkels verknüpft). In der Graphentheorie spricht man von einem geschlossenen Zyklus in einem gerichteten Graphen.
* **In LineageGraph:**  
  Da Zirkelbezüge zu Endlosschleifen bei Generationsberechnungen führen würden, führt LineageGraph vor dem Speichern jeder Eltern-Kind-Verbindung eine zyklische Tiefenprüfung durch und blockiert unlogische Zuordnungen automatisch mit einer klaren Warnmeldung.

---

### <a id="glossar-isolierter-zweig"></a>Isolierter Zweig (Insel)
* **Definition:**  
  Eine Einzelperson oder eine Gruppe miteinander verwandter Personen in der Datenbank, die keinerlei verwandtschaftliche oder angeheiratete Verbindung zur Hauptfamilie besitzt. Inseln entstehen typischerweise durch Teilimporte, provisorische Zufallsfunde in Kirchenbüchern oder getrennt begonnene Forschungsansätze.
* **In LineageGraph:**  
  Der integrierte **Insel-Finder** (im Modus *Forschung*) analysiert alle zusammenhängenden Komponenten des Familiengraphen, identifiziert den Hauptstammbaum und schlägt für abgetrennte Inseln anhand von Nachnamen, Jahreszahlen und Orten automatische Anknüpfungspunkte vor.

---

## A.2 Verwandtschaftsanalyse & Berechnungen

### <a id="glossar-henry-system"></a>Henry-System (Henry-Nummerierung)
* **Definition:**  
  Ein 1935 von Reginald Buchanan Henry entwickeltes, weltweit standardisiertes Kennzeichnungssystem für Nachkommen.
* **Funktionsweise:**  
  * Der Proband / Stammahn erhält den Basis-Code `1`.
  * Das erste Kind erhält `11`, das zweite `12`, das dritte `13` usw.
  * Kinder des Kindes `12` erhalten `121`, `122`, `123`.
  * Ab dem 10. Kind werden Buchstaben verwendet (`A` für das 10. Kind, `B` für das 11. Kind), um die Generationslänge an der Anzahl der Stellen eindeutig ablesen zu können (z. B. 4 Stellen = 4. Generation).
* **In LineageGraph:**  
  Die Software berechnet Henry-Codes vollautomatisch und sortiert Geschwisterfolgen unter Berücksichtigung tatsächlicher Geburtsdaten chronologisch.

---

### <a id="glossar-verwandtschaftspfad"></a>Kürzester Verwandtschaftspfad (Shortest Path)
* **Definition:**  
  Die minimale Anzahl genealogischer Kanten (Eltern-, Kind- und Partnerschaftsbeziehungen), die erforderlich sind, um zwei beliebige Individuen in einer Familiendatenbank miteinander zu verbinden.
* **In LineageGraph:**  
  Mithilfe des Dijkstra-/BFS-Graphenalgorithmus berechnet die Anwendung in Echtzeit die kürzeste Kette zwischen zwei Personen (z. B. *„Ururgroßvater mütterlicherseits“* oder *„Schwägerin über Heirat des Bruders“*) und hebt den Pfad im interaktiven Stammbaum farblich hervor.

---

### <a id="glossar-konsanguinitaet"></a>Konsanguinität (Blutsverwandtschaft) vs. <a id="glossar-affinitaet"></a>Affinität (Schwägerschaft)
* **Konsanguinität (Blutsverwandtschaft):**  
  Verwandtschaft durch biologische Abstammung von mindestens einem gemeinsamen Vorfahren (z. B. Eltern, Geschwister, Tanten, Cousinen).
* **Affinität (Schwägerschaft):**  
  Die durch Heirat bzw. Partnerschaft begründete Verbindung zu den Verwandten des Ehepartners (z. B. Schwiegereltern, Stiefgeschwister, angeheiratete Onkel).
* **In LineageGraph:**  
  Bei der Pfadsuche und Verwandtschaftsanalyse können Sie per Schiebeschalter entscheiden, ob Schwägerschaften (*„Über Ehepartner“*) in die Berechnung einbezogen werden sollen oder reine Blutsverwandtschaftslinien gefordert sind.

---

## A.3 Datenintegrität, Abgleich & Forschung

### <a id="glossar-gedcom"></a>GEDCOM (GEnealogical Data COMmunication)
* **Definition:**  
  Das international führende, von *FamilySearch* entwickelte Dateiformat (`.ged` bzw. als komprimiertes GEDZIP-Archiv `.gdz`) zum Austausch genealogischer Rohdaten zwischen unterschiedlicher Software und Webportalen.
* **In LineageGraph:**  
  LineageGraph unterstützt den vollständigen Import von **GEDCOM 5.5, 5.5.1, 5.5EL, 5.5.5 und 7.0.x** (`.ged`/`.gedcom`/`.gdz`) sowie den selektiven Export von Gesamt- und Teilbäumen im modernen **GEDCOM-7.0-Standard** (`.ged` und `.gdz`) inklusive Mehrfachnamen, strukturierter Ereignisse, Negativaussagen (`NO`), Assoziationen (`ASSO`), externer IDs (`EXID`), Datenschutz-Flags (`RESN`) und nicht-ehelicher Partnerschaften (`1 NO MARR`).

---

### <a id="glossar-3-wege-merge"></a>3-Wege-Merge (Differentieller Datenabgleich)
* **Definition:**  
  Ein Abgleichverfahren, bei dem zwei Datenstände (die bestehende Datenbank und eine neu importierte GEDCOM-Datei) miteinander verglichen werden, um Ergänzungen automatisch einzupflegen und Widersprüche transparent offenzulegen.
* **In LineageGraph:**  
  Anstatt vorhandene Datensätze blind zu überschreiben, analysiert der Abgleich-Assistent die Daten feldweise. Sie sehen für jede abweichende Angabe (z. B. abweichender Sterbeort) beide Werte nebeneinander und entscheiden per Mausklick, welcher Wert in Ihre Chronik übernommen wird.

---

### <a id="glossar-lueckenheuristik"></a>Lücken-Heuristik & Forschungsstatus
* **Definition:**  
  Genealogische Plausibilitätsregeln und mathematische Prüfmuster, die Unvollständigkeiten in der Quellenüberlieferung aufdecken.
* **In LineageGraph:**  
  Der Forschungsassistent prüft fortlaufend Heuristiken wie:
  * Fehlen von Sterbedaten bei Personen mit Geburtsjahr vor über 110 Jahren (`MISSING_DEATH`).
  * Unnatürlich große Geburtenabstände von mehr als 3,5 Jahren zwischen Geschwistern (`CHILD_GAP`).
  * Fehlende Elternzuweisungen an Linienenden (`MISSING_PARENTS`).
  * Fehlende Lebensorte bei bekannten Datumsangaben (`MISSING_PLACE`).
  Jedes Finding kann mit einem Bearbeitungsstatus (`Offen`, `In Recherche`, `Erledigt`, `Ignoriert`) versehen und mit persönlichen Forschungsnotizen dokumentiert werden.

---

### <a id="glossar-quellen"></a>Primär- und Sekundärquellen
* **Primärquellen:**  
  Zeitnah zum Ereignis verfasste Originalurkunden und Amtsbücher (z. B. Kirchenbuch-Einträge zu Taufe, Trauung und Begräbnis, standesamtliche Geburts- und Sterbeurkunden, notarielle Testamente). Sie besitzen die höchste Beweiskraft.
* **Sekundärquellen:**  
  Spätere Zusammenstellungen, Abhandlungen oder mündliche Berichte (z. B. gedruckte Ortsfamilienbücher, Ahnentafeln dritter Forscher, Internet-Forenbeiträge). Sie bieten wertvolle Hinweise, bedürfen jedoch stets der Verifikation an den Originalquellen.

---

### <a id="glossar-mcp"></a>MCP (Model Context Protocol)
* **Definition:**  
  Ein offener Standard, über den KI-Assistenten gezielt definierte Werkzeuge einer Anwendung anfragen können.
* **In LineageGraph:**  
  Der optionale, lokal auf `127.0.0.1` laufende MCP-Server ist standardmäßig deaktiviert und erlaubt KI-Assistenten nur die per Client-Profil, Token und Datenschutz-Stufe freigegebenen Auswertungen ([Abschnitt 2.9.3](#293-mcp-server-client-profile--werkzeuge)).

---

### <a id="glossar-pseudonym-token"></a>Pseudonym-Token
* **Definition:**  
  Ein anonymer Platzhalter (z. B. `p1`, `f1`, `b1`), der in einem Datenaustausch einen echten Namen oder eine interne Kennung ersetzt.
* **In LineageGraph:**  
  Sowohl beim KI-Layout-Austausch als auch beim MCP-Server erhalten externe Dienste nur stabile Pseudonym-Tokens; die Zuordnung zu den echten Personen verbleibt ausschließlich in Ihrer lokalen Datenbank.

---

### <a id="glossar-tier"></a>Datenschutz-Stufe (Tier)
* **Definition:**  
  Eine verbindliche Freigabestufe, die regelt, wie detailliert ein MCP-Client-Profil Daten sehen darf ([Abschnitt 2.9.4](#294-datenschutz-stufen-tier-0-bis-tier-3)).
* **In LineageGraph:**  
  Reicht von **Tier 0 · Zero-PII** (nur Layout-Struktur) über **Tier 1** (Kennzahlen), **Tier 2** (pseudonymisiert) und **Tier 2b** (historisch mit Opt-in) bis **Tier 3 · Lokal voll** (ausschließlich für lokale Ollama-Profile).

---

### <a id="glossar-staging"></a>Staging / KI-Entwurf
* **Definition:**  
  Ein Zwischenbereich, in dem vorgeschlagene Änderungen zunächst gesammelt und geprüft werden, bevor sie in den eigentlichen Datenbestand übernommen werden.
* **In LineageGraph:**  
  Alle von einer KI eingereichten Extrakte, Korrekturen, Dubletten-Paare und Chronik-Entwürfe landen mit der Kennzeichnung **„KI-Entwurf (ungeprüft)“** im **KI-Vorschlagskorb** und werden erst nach Ihrer Freigabe wirksam ([Abschnitt 2.9.5](#295-ki-vorschlagskorb-human-in-the-loop)).

---

## A.4 Darstellungs-, Export- & Archivformate

### <a id="glossar-latex"></a>LaTeX & PDF-Satz
* **Definition:**  
  Ein professionelles, quelltextbasiertes Schriftsatzsystem, das weltweit im wissenschaftlichen Buchdruck verwendet wird. Es trennt Inhalt strikt vom Layout und berechnet Satzspiegel, Trennungen und Schriftbilder typografisch perfekt.
* **In LineageGraph:**  
  Das Programm generiert vollständige, compilierfertige `.tex`-Dateien im 2+1-Modell für Ahnentafeln und Nachkommenchroniken inklusive Stammbaumstrukturen, Namensnormalisierung und genealogischen Sonderzeichen (`*`, `†`, `≈`, `⚭`, `⚮`, `⚯`), die mit Editoren wie TeXstudio und Distributionen wie MiKTeX direkt in hochwertige Buch-PDFs verwandelt werden können.

---

### <a id="glossar-lgview"></a>Verschlüsselter Stammbaum-Container (`.lgview`) & Zero-Knowledge-PWA
* **Definition:**  
  Ein clientseitig mit **AES-256-GCM** (PBKDF2-SHA256 + Gzip) verschlüsseltes Datenpaket, das ausschließlich lokal im Browser des Empfängers (iOS Safari, Android Chrome/Edge/Firefox, Desktop) über eine statische, datenlose Progressive Web App (PWA) entschlüsselt wird.
* **In LineageGraph:**  
  Ermöglicht datenschutzkonformes, plattformübergreifendes Teilen über Messenger, E-Mail oder eigenes Web-Hosting (`.zip`) inklusive 3 Datenschutz-Stufen für lebende Personen, Offline-Nutzung (`Service Worker` + `IndexedDB`), Multi-Stammbaum-Speicher, *Mein Einstieg*, *Verwandtschafts-Finder*, *2D-QR-Code-Scanner* (`<Basis-URL>#rel=<Henry-Code>`) und serverlosem Hybrid-Feedback.

---

### <a id="glossar-svg"></a>Vektorgrafik (SVG) vs. Rastergrafik (PNG / JPG)
* **SVG (Scalable Vector Graphics):**  
  Ein auf mathematischen Linien, Kurven und Vektoren basierendes Bildformat. Stammbäume im SVG-Format können beliebig vergrößert werden (z. B. auf riesige Wandplaner im DIN-A0-Format), ohne unscharf zu werden oder Pixelkanten zu zeigen.
* **PNG / JPG (Rastergrafiken):**  
  Pixelbasierte Formate. PNG eignet sich durch Transparenz und Schärfe hervorragend für digitale Bildschirmanzeigen und Collagen; JPG für Fotos und platzsparende Druckdateien. LineageGraph bietet hochauflösenden Export (2x Druckqualität) für alle drei Formate.

