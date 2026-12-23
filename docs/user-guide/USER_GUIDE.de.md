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
    - [2.4.7 KI-Layout-Austausch (Zero-PII) für große Stammbäume & Außenformen](#247-ki-layout-austausch-zero-pii-für-große-stammbäume--außenformen)
  - [2.5 GEDCOM-Import & 3-Wege-Datenabgleich](#25-gedcom-import--3-wege-datenabgleich)
    - [2.5.1 GEDCOM-Dateien importieren: Neues Projekt vs. Ersetzen](#251-gedcom-dateien-importieren-neues-projekt-vs-ersetzen)
    - [2.5.2 Der intelligente Abgleich-Assistent (Staging & Erkennung)](#252-der-intelligente-abgleich-assistent-staging--erkennung)
    - [2.5.3 Differentieller 3-Wege-Merge mit Konfliktlösung](#253-differentieller-3-wege-merge-mit-konfliktlösung)
  - [2.6 Export-Center & Chronik-Erstellung](#26-export-center--chronik-erstellung)
    - [2.6.1 GEDCOM-Teilmengen exportieren](#261-gedcom-teilmengen-exportieren)
    - [2.6.2 Tabellen-Export als CSV für Excel](#262-tabellen-export-als-csv-für-excel)
    - [2.6.3 Interaktive HTML-Chronik für den Webbrowser](#263-interaktive-html-chronik-für-den-webbrowser)
    - [2.6.4 Stammbaum-Bilder exportieren (PNG / JPG / SVG)](#264-stammbaum-bilder-exportieren-png--jpg--svg)
    - [2.6.5 Druckfertige Buchchroniken mit LaTeX erzeugen](#265-druckfertige-buchchroniken-mit-latex-erzeugen)
      - [2.6.5.1 Erscheinungsbild & Textmaske (LaTeX) im Detail](#2651-erscheinungsbild--textmaske-latex-im-detail)
      - [2.6.5.2 LaTeX-Dateien (.tex) öffnen und als PDF setzen (z. B. mit MiKTeX & TeXstudio)](#2652-latex-dateien-tex-öffnen-und-als-pdf-setzen-z-b-mit-miktex--texstudio)
  - [2.7 Forschungsassistent & Lücken-Finder](#27-forschungsassistent--lücken-finder)
    - [2.7.1 Automatische Lückenerkennung & genealogische Heuristiken](#271-automatische-lückenerkennung--genealogische-heuristiken)
    - [2.7.2 Kontextuelle Recherche-Empfehlungen & konfigurierbare Online-Archiv-Suche](#272-kontextuelle-recherche-empfehlungen--konfigurierbare-online-archiv-suche)
    - [2.7.3 Personenzentriertes Forschungsdossier, Lücken-Matrix & Batch-Aktionen](#273-personenzentriertes-forschungsdossier-lücken-matrix--batch-aktionen)
    - [2.7.4 Schwellenwerte & Recherche-Portale konfigurieren (Einstellungen)](#274-schwellenwerte--recherche-portale-konfigurieren-einstellungen)
    - [2.7.5 Erkennung und Analyse isolierter Zweige (Insel-Finder)](#275-erkennung-und-analyse-isolierter-zweige-insel-finder)
    - [2.7.6 Datenbankbereinigung & Selektiver Personen-Merge](#276-datenbankbereinigung--selektiver-personen-merge)
  - [2.8 Statistik & Genealogische Auswertungen](#28-statistik--genealogische-auswertungen)
- [Kapitel 3: Praktische Tipps, Fehlersicherheiten & Best Practices](#kapitel-3-praktische-tipps-fehlersicherheiten--best-practices)
  - [3.1 Das zweistufige Sicherheitskonzept gegen Datenverlust](#31-das-zweistufige-sicherheitskonzept-gegen-datenverlust)
  - [3.2 Warum der Schutz vor Verwandtschaftsschleifen unverzichtbar ist](#32-warum-der-schutz-vor-verwandtschaftsschleifen-unverzichtbar-ist)
  - [3.3 Der sichere Umgang mit Personenabgleichen beim Merge](#33-der-sichere-umgang-mit-personenabgleichen-beim-merge)
  - [3.4 Empfohlene Arbeitsabläufe für die Familienforschung](#34-empfohlene-arbeitsabläufe-für-die-familienforschung)
- [Kapitel 4: Praxis-Workflows (End-to-End-Arbeitsabläufe)](#kapitel-4-praxis-workflows-end-to-end-arbeitsabläufe)
  - [4.1 Datenbereinigung nach einem GEDCOM-Import](#41-datenbereinigung-nach-einem-gedcom-import)
  - [4.2 Modularer Aufbau eines mehrbändigen Familienbuchs](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs)
  - [4.3 Gemeinsame Forschung im Netzwerk](#43-gemeinsame-forschung-im-netzwerk)
  - [4.4 Vom Datenbestand zum Wandposter](#44-vom-datenbestand-zum-wandposter)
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
   * **Aktionsschaltflächen:** Schneller Zugriff auf *„+ Person anlegen“*, *„GEDCOM importieren“* und die *„⚙️ Einstellungen“*.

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
3. **Backups verwalten:** Im Reiter **„Stammbäume“** bzw. **„Speicherort & Daten“** können Sie jederzeit ein manuelles Backup des aktiven Stammbaums anlegen, frühere Sicherungen wiederherstellen, nicht mehr benötigte Snapshots löschen oder mit **„Alle Datenbanken sichern“** sämtliche Stammbäume gesammelt in einen Zielordner exportieren.
4. **Datumsformat einstellen:** Im Reiter **„Allgemein“** wählen Sie unter *„Datumsformat“* zwischen automatischer Anpassung an die Programmsprache oder festen Formaten (`TT.MM.JJJJ`, `JJJJ-MM-TT`, `TT/MM/JJJJ`, `MM/TT/JJJJ`, `TT MMM JJJJ`, `GEDCOM`).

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
4. **ID ändern:** Wenn Sie eine Kennung ändern, prüft das System in Echtzeit, ob das Format gültig ist und noch nicht anderweitig vergeben wurde. Bei Bestätigung werden alle Verknüpfungen der Person automatisch angepasst.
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
4. **Neuen Partner verknüpfen:** Klicken Sie auf **„+ Partner verknüpfen“**, wählen Sie zwischen **Ehe** und **Nicht-ehelich**, suchen Sie die Person aus der Liste und bestätigen Sie.
5. Speichern Sie abschließend zentral über **„Alle Änderungen speichern“** im Fußbereich des Detail-Panels.

#### Was ist das Ergebnis?
Die Partnerschaftsdaten werden konsistent in allen Ansichten und Exporten aktualisiert. Ehen werden mit `⚭` (bei Scheidung `⚮`), nicht-eheliche Partnerschaften mit `⚯` (und im Canvas mit gestrichelter bzw. gepunkteter Verbindungslinie sowie optionalem Trennungshinweis `getr.`) dargestellt.

---

### 2.1.5 Kinder zuweisen und Familienverbindungen lösen

#### Was macht die Funktion?
Ermöglicht das direkte Hinzufügen weiterer Kinder zu einer bestehenden Ehe oder das vollständige Auflösen einer Partnerschaft, ohne die Personen selbst zu löschen.

#### Wie bediene ich sie?
1. **Kind zuordnen:** Klicken Sie im Detail-Panel der Familie auf **„+ Kind zuordnen“**, wählen Sie das Kind aus der Liste und bestätigen Sie.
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
4. **Spalten anpassen & sortieren:** Sie können Spalten direkt in der Tabelle neu anordnen, indem Sie den jeweiligen **Spaltenkopf gedrückt halten und per Drag & Drop** an die gewünschte Position ziehen (ein kurzer Klick sortiert weiterhin die Zeilen). Alternativ öffnen Sie **„⚙️ Einstellungen“ → „Tabellarische Ansicht“**, um Spalten (z. B. Stamm, Alt. Namen / Rufname, Schutz (`RESN`), Ereignisse, Beruf, Religion oder Taufdaten) für Tabelle und Detail-Seitenleiste ein-/auszublenden und die Reihenfolge per **Drag & Drop** (über das Griff-Symbol links an der Zeile) oder über **▲ / ▼** anzupassen. Beide Wege bleiben automatisch synchron. Alle Symbole und gekürzten Einträge zeigen beim Überfahren mit der Maus automatisch positionierte Tooltips an.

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
> Beim Öffnen aus LineageGraph startet das Anwenderhandbuch automatisch in der eingestellten Programmsprache (mit Englisch als Fallback für Sprachen ohne eigene Handbuch-Übersetzung). In der Werkzeugleiste des Handbuch-Fensters steht zudem ein nicht-persistenter Sprachumschalter für die laufende Sitzung bereit.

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
* **Spurabstand & Linienbrücken einstellen:** Öffnen Sie die Einstellungen (*Reiter „Design Mode"*) und passen Sie bei Bedarf den vertikalen Abstand paralleler Querlinien sowie den Bogenradius der Linienbrücken an.
* **Gruppen anpassen:** Über Schaltflächen an den Karten können Sie Geschwistergruppen bei Bedarf auftrennen (*„✂️ Gruppe auflösen"*) oder als geschlossenen Block verschieben.

#### Was ist das Ergebnis?
Ein übersichtliches, kreuzungsminimiertes Schaubild im Design Mode und beim Bild-/SVG-Export ohne optisch verschmelzende Linien.

---

### 2.4.3 Individuelle Kachel- und Zeilengestaltung

#### Was macht die Funktion?
Sie bestimmen bis ins Detail, wie die einzelnen Personenkarten im Stammbaum aussehen: Schriftgrößen, Rahmenfarben für Geschlechter, Schatteneffekte und welche Datenzeilen gedruckt werden.

#### Wie bediene ich sie?
1. Klicken Sie in der oberen Werkzeugleiste des Design Studios auf **„⚙️ Kachel- & Layout-Optionen“** (oder öffnen Sie die Einstellungen im Reiter *„Design Mode“*).
2. **Inhalte wählen:** Bestimmen Sie für jede der 5 Datenzeilen die Anzeige (z. B. Henry-ID, Vorname, Geburts- und Sterbedaten, Heiratsdatum, Partnerangaben).
3. **Formatierung:** Stellen Sie Zeilen nach Wunsch auf **Fett** oder *Kursiv*.
4. **Jahreszahlen-Schalter:** Schalten Sie mit einem Klick zwischen vollen Datumsangaben (`* 12.05.1845`) und reinen Jahreszahlen (`* 1845`) um, um Platz zu sparen.
5. **Linien & Brücken:** Wechseln Sie im Popover auf den Reiter *„📐 Linien & Brücken“*, um Spurabstände und Bogenradien anzupassen.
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
* **Verschlüsseltes Projekt-Paket (.lgproj):** Für die sichere Weitergabe kompletter Design-Projekte inklusive eingebetteter Zweig-Layouts und Hintergrundbilder/Wappen steht der passwortgeschützte Projekt-Export und -Import (`.lgproj` mit AES-256-GCM-Verschlüsselung) zur Verfügung.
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

#### Was ist das Ergebnis?
Komplexe und weit verzweigte Stammbäume lassen sich übersichtlich in handhabbare Teilstämme zerlegen und unabhängig pflegen. Im Master-Stammbaum ist der Zweig optisch durch ein Zweig-Symbol (**🌿**) an der Personenkarte, ein Vorhängeschloss (**🔒**) an den Gruppen und eine dezente grüne Umrandung gekennzeichnet. Lokale Hintergrundbilder und Wappen des Teilstamms werden maßstabsgetreu und harmonisch an der Position des Zweigs eingeblendet.

### 2.4.7 KI-Layout-Austausch (Zero-PII) für große Stammbäume & Außenformen

#### Was macht die Funktion?
Ermöglicht das automatisierte Platzieren großer Stammbäume (300–1.000+ Personen über mehrere Stämme) in vorgegebene oder KI-erzeugte Außenformen (z. B. eine oder mehrere unterschiedlich große Baumkronen) mithilfe externer oder lokaler KI-Werkzeuge – **ohne dass personenbezogene Daten LineageGraph verlassen**. Im Standardmodus (*Strict Zero-PII*) exportiert LineageGraph ausschließlich lokal gemessene Kachelgrößen, die Verwandtschaftstopologie, Außenkonturen und anonyme Pseudonym-Tokens (`n1`, `g1`, `st1`, `z1`, `e1`) als `.lgai.json` (optional ergänzt um ein anonymes Wireframe-PNG für Vision-Modelle, ein Wireframe-SVG und eine KI-Arbeitsanweisung). Nach der Optimierung importieren Sie das Ergebnis wieder nach LineageGraph, wo es automatisch geprüft und lokal mit allen echten Personendaten gefüllt wird.

**Voraussetzungen je Einsatzart:**
* **Online-Coding-Agent (nur `Strict Zero-PII`):** Account bei einem Coding-fähigen KI-Dienst (z. B. Claude, ChatGPT/Codex, Gemini/Antigravity, Mistral oder Cursor); empfohlen wird zusätzlich **Python 3.10+** (`shapely`, `networkx`, `numpy`, `scipy`) für große Bäume.
* **100 % Lokale Offline-KI (direkt in LineageGraph):** Lokal installiertes **Ollama** (`http://127.0.0.1:11434`, Standardport frei lokal anpassbar) mit einem kuratierten europäischen/US-Modell (z. B. Mistral Small 3.1, Devstral, Gemma 4, Phi-4 oder Mistral 7B). Bei Vision-fähigen Modellen (z. B. Gemma 4, Mistral Small 3.1) überträgt LineageGraph optional ein strikt PII-freies Wireframe-PNG mit zur visuellen Beurteilung. Der entkoppelte `.lgai.json`-Datei-Workflow (Stufe 1) bleibt darüber hinaus unabhängig von Ollama mit jedem externen oder lokalen Tool nutzbar.
* **KI-Hintergrundbilder & Konturmasken (optional):** Lokales **ComfyUI**, Bild-KIs oder Grafikprogramme (z. B. Inkscape) zur Nutzung der exportierten `.lgai.wireframe.png` / `.lgai.wireframe.svg`.

#### Wie bediene ich sie?
1. Öffnen Sie im Design Studio im rechten Inspektor den Reiter **✨ Layout & KI** und klicken Sie im Bereich **🤖 KI-Layout-Austausch (Zero-PII)** auf **📤 Rohpaket exportieren…**.
2. Belassen Sie für externe/Online-KIs den Modus auf **Strict Zero-PII (Standard)** und wählen Sie bei Bedarf die Kachelmaß-Rundung (4 px empfohlen) sowie die Begleitdateien (`.lgai.wireframe.png`, `.lgai.wireframe.svg` und `.lgai.prompt.md`).
3. Prüfen Sie den Export bei Bedarf direkt über **👁️ Live-Payload-Vorschau anzeigen** und das integrierte Selbstkontroll-Suchfeld (Suche nach einem echten Nachnamen liefert `0 Treffer`).
4. Speichern Sie das Paket, lassen Sie das Layout extern oder lokal (z. B. mit einem Coding-Agenten oder `optimize_lgai.py`) optimieren – dieser Schritt lässt sich beliebig oft iterativ wiederholen.
5. Klicken Sie anschließend auf **📥 KI-Layout importieren…**, wählen Sie die bearbeitete `.lgai.json` aus, prüfen Sie den angezeigten Prüfbericht (Überlappungen, Formtreue, Kreuzungen, geschützte Pins, optionales PNG-Hintergrundbild) und bestätigen Sie mit **✨ Layout übernehmen & mit Echtdaten füllen**.
6. **PNG-Konturmasken als Vektor-Zielzone importieren:** Im Bereich *Erweitert: SVG- & PNG-Konturmasken* im Tab **✨ Layout & KI** können Sie über **🖼️ PNG-Konturmaske importieren** jede PNG-Silhouette (mit Transparenz oder klarem Hell-/Dunkel-Kontrast) rein lokal in eine skalierbare Vektor-Zielzone (Polygon) umwandeln.

#### Was ist das Ergebnis?
Alle Kacheln, Außenformen, Verbindungslinien-Waypoints und ggf. eingebettete PNG-Hintergrundbilder erscheinen sofort mit den echten Personendaten im Design Studio. Zuvor manuell gepinnte Elemente (`📌`) bleiben unverändert geschützt, ein automatischer Undo-Snapshot ermöglicht die sofortige Rücknahme per `Strg+Z`, und später neu ergänzte Nachkommen werden automatisch mit dem Live-Kanten-Router nachgeführt. Beim Teilen des gesamten Projekts als `.lgproj` erhält der Empfänger das fertige Design vollständig (ohne KI-Setup und ohne die lokale Pseudonym-Tabelle).

* **Direkte lokale KI-Steuerung über Ollama (127.0.0.1):** Über **Einstellungen → 🤖 Lokale KI** erkennt LineageGraph automatisch Ihre Grafikkarte (VRAM), RAM und freien Speicherplatz, zeigt kuratierte europäische & US-amerikanische Modellfamilien mit Herkunftsflagge (EU-Flagge für Mistral AI, US-Flagge für Google **Gemma 4** und Microsoft Phi-4) und direkter Varianten-Auswahl (`E2B`, `E4B`, `12B`, `26B`), listet alle lokal auf Ollama installierten Modelle dynamisch inkl. Vision-Status auf, erlaubt das Nachladen eigener Ollama-Tags sowie das sichere Entfernen mit Bestätigungsabfrage. Sobald Ollama auf `127.0.0.1` erreichbar ist (Standardport `11434`, lokal frei anpassbar), erscheint im Tab **✨ Layout & KI** zusätzlich die Box **🔒 Direkte lokale KI**, über die Sie Layout-Wünsche direkt als Textanweisung eingeben können – bei Vision-Modellen optional unterstützt durch das anonyme Wireframe-PNG (mit automatischem Text-Only-Fallback; ohne Python-Pflicht dank eingebautem nativem Rust-Optimierer). Externe Cloud-Adressen werden dabei technisch strikt blockiert.
* **Modularer Baukasten-Workflow (Einzelstamm → Gesamtbaum):** Bei sehr großen Familien können Sie einzelne Stämme zuerst isoliert im Zweig-Modus per KI (Datei-Workflow oder lokale Direkt-KI) in ihre eigene Baum-Silhouette optimieren und anschließend im Master einbetten – gespeicherte Kanten-Waypoints werden im Master automatisch koordinatengenau mitgeführt. Aktivieren Sie beim anschließenden Master-Export bzw. in der lokalen Direkt-KI die Option **🧱 Eingebettete Teilbäume als feste Blöcke behandeln**, damit die KI Ihre einzeln optimierten Stämme innen unverändert lässt und im Gesamtstammbaum ausschließlich als ganze Blöcke anordnet und moderat skaliert.
* **Verlustfreier Vektor-Druckexport bleibt erhalten:** Das Raster-PNG dient ausschließlich dem KI-/Vision-Austausch sowie optionalen Hintergrundbildern. Für den finalen **Großformatdruck (z. B. A0 / Poster)** exportiert LineageGraph im Grafikexport weiterhin **verlustfreie Vektor-SVGs** für sämtliche Kacheln, Schriften, Verbindungslinien, Pfeile, Linienbrücken und Zielkonturen.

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
5. Bei neuen Personen können Sie einzelne Personen abwählen, falls diese nicht importiert werden sollen.
6. Klicken Sie auf **„Zusammenführung jetzt ausführen“**.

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

### 2.6.3 Interaktive HTML-Chronik für den Webbrowser

#### Was macht die Funktion?
Erzeugt eine vollständig autarke, [interaktive HTML-Chronik](#glossar-html-chronik), die Sie per E-Mail, WhatsApp, AirDrop oder USB-Stick an Ihre Familie weitergeben können. Empfänger benötigen keinerlei Software-Installation oder Internetverbindung – die Datei öffnet sich nativ auf allen Plattformen:
* **Desktop-Computer:** Unter Windows, macOS und Linux in jedem modernen Webbrowser (Edge, Chrome, Safari, Firefox).
* **Apple iOS (iPhone & iPad):** Nativ in der iOS-Dateien-App (Quick Look), in Safari sowie direkt innerhalb von WhatsApp-, Signal- oder E-Mail-Vorschauen.
* **Android-Smartphones & -Tablets:** Im Standard-Browser oder Dateimanager mit voller Gesten- und Touch-Steuerung.
* **Webserver / Intranet:** Kann ohne Modifikationen auf beliebigen Webservern gehostet werden.

#### Wie bediene ich sie?
1. Wählen Sie im Export-Modul den Reiter **„Interaktiver HTML-Export“**.
2. Wählen Sie den gewünschten Stammahn aus.
3. Vergeben Sie nach Wunsch einen Titel, hinterlegen Sie optional **Erstellername & Kontakt** sowie das **Rückmeldeformular** und wählen Sie die gewünschte **Exportsprache** (`Deutsch`, `English`, `Français`, `Português`).
4. Testen Sie die interaktive Vorschau direkt im Fenster:
   * **Desktop-Modus:** Großflächige Ansicht mit Maus-Navigation und ausklappbarer Seitenleiste.
   * **Mobile-Modus:** Testen Sie die Ansicht im Smartphone-Mockup (umschaltbar zwischen Hoch- und Querformat mit Notch- und Safe-Area-Simulation).
5. Klicken Sie auf **„Als HTML-Datei speichern“**.

#### Was ist das Ergebnis?
Eine einzige, 100 % in sich geschlossene `.html`-Datei ohne externe Server- oder CDN-Abhängigkeiten. Sie enthält:
* Einen interaktiven Vektor-Stammbaum mit D3-Zoom, Touch-Gesten und optimierten Touch-Zielen (mindestens 44x44 Pixel).
* Bei definierten zentralen Stämmen ein interaktives **„🌿 Stämme“**-Menü in der Werkzeugleiste zum direkten Anspringen oder isolierten Fokussieren einzelner Familienzweige (*„Alle Stämme anzeigen“* hebt den Fokus wieder auf) sowie eine durchgängige Farbcodierung über Abstammungslinien, Knotenringe, Stamm-Anker-Badges und die Stamm-Badge im Detail-Drawer (sofern für den Stamm eine Farbe gewählt wurde).
* Blitzschnelle clientseitige Volltextsuche nach Namen, Geburtsorten und Henry-Codes (auf Smartphones dauerhaft vollflächig sichtbar mit frei schwebender Vorschlagsliste).
* Ein kompaktes mobiles Kontextmenü (`[☰ Menü]`), das alle Navigationsaktionen (Zentrieren, Äste isolieren, Einklappen, Generationen ausklappen, Ehepartner ein/aus) übersichtlich und ohne horizontales Leistenscrollen bereitstellt.
* Einen aufklappbaren Detail-Drawer mit biografischen Daten, Ehen (`⚭` / `⚮`), nicht-ehelichen Partnerschaften (`⚯` inkl. Trennungsangaben), Geschlecht `X`, Implex-Sprüngen und anklickbaren Kinder-Listen.
* Optional ein integriertes **Info- & Rückmeldeformular** (*„Korrektur / Ergänzung melden“*), über das Familienmitglieder Änderungswünsche zu Personendaten, Ehepartnern, Kindern oder allgemeine Hinweise direkt per E-Mail absenden oder in die Zwischenablage kopieren können.
* Fehlertolerante Zustandsspeicherung (Sprache DE/EN/FR/PT und Ehepartner-Anzeige) mit automatischem Fallback für restriktive Sandbox-Umgebungen.

---

### 2.6.4 Stammbaum-Bilder exportieren (PNG / JPG / SVG)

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

### 2.6.5 Druckfertige Buchchroniken mit LaTeX erzeugen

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
4. Öffnen Sie **„⚙️ Erscheinungsbild & Textmaske“**, um eine Vorlage zu wählen oder Darstellung, Namensregeln, Felder, Register und optional eigene AST-Masken einzurichten – alle Optionen dieses Dialogs sind detailliert in [Kapitel 2.6.5.1](#2651-erscheinungsbild--textmaske-latex-im-detail) beschrieben.
5. **Buchverzeichnis synchronisieren (empfohlen):** Wählen Sie Ihren Projektordner:
   * LineageGraph erkennt automatisch, ob bereits eine (auch umbenannte) Master-`.tex`-Datei vorhanden ist. Falls noch keine existiert, erstellen Sie sie bequem unter beliebigem Dateinamen über **„Starter-Projekt (Master .tex) anlegen…“**.
   * Starten Sie den **Sync nach `export/`**: Neue oder aktualisierte Dateien unter `export/` werden geschrieben; optional werden nicht mehr benötigte `stamm_*.tex`-Dateien bereinigt. Ihre Master-Datei und Ihre Dateien in `texte/intros/` bleiben unangetastet. Alternativ nutzen Sie den **Einmal-Export** für ein eigenständiges Gesamtpaket.

#### Was ist das Ergebnis?
Ein klar strukturiertes, beliebig oft aktualisierbares LaTeX-Buchprojekt, bei dem Sie nach Ergänzungen im Stammbaum lediglich `export/` neu synchronisieren und Ihr Buch erneut als PDF setzen.

---

#### 2.6.5.1 Erscheinungsbild & Textmaske (LaTeX) im Detail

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

#### 2.6.5.2 LaTeX-Dateien (.tex) öffnen und als PDF setzen (z. B. mit MiKTeX & TeXstudio)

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
   * Aktivieren oder deaktivieren Sie die Kontrollkästchen für die einzelnen Archive.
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
   * **Geschlecht:** Alle, Männlich oder Weiblich.
   * **Zeitraum (`Von` – `Bis`):** Eingrenzung auf bestimmte Geburtsjahre.
   * **Nur exakte Daten:** Schließt ungefähre Datumsangaben (`ABT`, `BEF`, `AFT` etc.) aus.
   * **Familiengruppierung:** Gruppierung nach Elternpaaren oder Einzelpersonen.
3. Wechseln Sie zwischen den fünf Analyse-Tabs:
   * **Demografie:** Lebenserwartung, Altersverteilung, Geburten/Sterbefälle nach Jahrhunderten, Sterbespitzen und Geschlechterverteilung (mit Querverweis zur Saisonalitäts-Windrose).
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

---

# Kapitel 3: Praktische Tipps, Fehlersicherheiten & Best Practices

## 3.1 Das zweistufige Sicherheitskonzept gegen Datenverlust
Das versehentliche Löschen eines Stammbaums kann die Forschungsarbeit vieler Jahre vernichten. LineageGraph schützt Sie daher dreifach:
1. **Zwei getrennte Hürden:** Ein Stammbaum wird niemals mit einem einzigen Klick entfernt. Sie müssen den Löschwunsch in zwei aufeinanderfolgenden Fenstern ausdrücklich bestätigen.
2. **Abbrechen hat Vorrang (Autofokus):** In beiden Fenstern ist der Button **„Abbrechen“** farblich hervorgehoben und besitzt den Tastaturfokus. Wenn Sie aus Schreck oder Versehen die `Enter`- oder `Leertaste` drücken, bricht der Vorgang sofort ab.
3. **Isolierte Speicherung:** Jeder Stammbaum liegt in einer separaten Datei. Selbst wenn Sie einen Stammbaum löschen, bleiben alle anderen Stammbäume absolut unberührt.

---

## 3.2 Warum der Schutz vor Verwandtschaftsschleifen unverzichtbar ist
In der manuellen Genealogie passiert schnell ein Tippfehler: Aus Versehen wählt man beim Urgroßvater dessen eigenen Enkel als Vater aus.
* **Die Gefahr:** Ohne Schutz geraten Stammbaum-Programme bei solchen „Zeitschleifen“ in Endlosberechnungen und stürzen ab.
* **Die Lösung von LineageGraph:** Bevor eine Elternzuweisung gespeichert wird, prüft das Programm im Hintergrund blitzschnell den gesamten Vorfahrenbaum. Wird erkannt, dass die Zielperson bereits ein biologischer Nachkomme ist, wird das Speichern blockiert und eine verständliche Fehlermeldung ausgegeben.

---

## 3.3 Der sichere Umgang mit Personenabgleichen beim Merge
Wenn Sie neue Daten in einen bestehenden Stammbaum einpflegen, beachten Sie folgende Best Practices:
* **Vorab sichern:** Speichern Sie vor einem großen Merge zur Sicherheit Ihren Stammbaum als GEDCOM-Datei ab.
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
   * Für den schnellen Austausch in der Familie: Erzeugen Sie eine **Interaktive HTML-Chronik** – Ihre Verwandten werden begeistert sein, wie einfach sie auf dem Smartphone oder PC durch die Familiengeschichte stöbern können.
   * Für runde Geburtstage oder Familientreffen: Gestalten Sie im **Design Studio** ein Wappen-Poster und exportieren Sie es als hochauflösendes **PNG** oder **SVG** für den Copyshop.

---

# Kapitel 4: Praxis-Workflows (End-to-End-Arbeitsabläufe)

Die Kapitel 1 bis 3 beschreiben jede Funktion für sich. Dieses Kapitel zeigt, wie Sie mehrere Funktionen zu vollständigen Arbeitsabläufen verbinden. Einzelne Schaltflächen werden hier nicht erneut erklärt; die Verweise führen Sie jeweils zum ausführlichen Abschnitt.

| Workflow | Typischer Anlass |
| :--- | :--- |
| [4.1 Datenbereinigung nach einem GEDCOM-Import](#41-datenbereinigung-nach-einem-gedcom-import) | Sie haben eine fremde oder alte GEDCOM-Datei übernommen und möchten den Bestand verlässlich machen. |
| [4.2 Modularer Aufbau eines mehrbändigen Familienbuchs](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs) | Sie planen ein gedrucktes Familienbuch mit mehreren Stammlinien oder Bänden. |
| [4.3 Gemeinsame Forschung im Netzwerk](#43-gemeinsame-forschung-im-netzwerk) | Mehrere Personen pflegen denselben Stammbaum auf einem NAS oder Dateiserver. |
| [4.4 Vom Datenbestand zum Wandposter](#44-vom-datenbestand-zum-wandposter) | Sie möchten für ein Familientreffen ein druckreifes Schaubild gestalten. |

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
- **Export-Center**, Reiter **„Druckformat (LaTeX)“** ([Abschnitt 2.6.5](#265-druckfertige-buchchroniken-mit-latex-erzeugen))
- Voraussetzung: bereinigter Datenbestand (siehe [4.1](#41-datenbereinigung-nach-einem-gedcom-import)), eine installierte TeX-Distribution sowie ein TeX-Editor ([Abschnitt 2.6.5.2](#2652-latex-dateien-tex-öffnen-und-als-pdf-setzen-z-b-mit-miktex--texstudio)).

### Schritt-für-Schritt-Ablauf
1. **Bände festlegen:** Entscheiden Sie, welche Spitzenahnen je einen Band bilden. Legen Sie diese unter **„⚙️ Einstellungen“** → **„Stammahnen & Stämme“** über **„Festlegen & Berechnen“** an ([Abschnitt 2.2.1](#221-stammahnen-probanden--zentrale-stämme--substämme-verwalten)). Vergeben Sie sprechende Namen, Kürzel und Farben, denn sie erscheinen später in Überschriften und Stamm-Badges.
2. **Kapitel als Stämme definieren:** Legen Sie unterhalb jedes Stammahns die Stämme und Substämme an, die später Kapitel werden sollen. Für regelmäßige Gliederungen nutzen Sie die **Schnellanlage nach Generation**; einzelne Zweige definieren Sie direkt im **Detail-Panel** über **„Diesen Zweig als Stamm definieren“** ([Abschnitt 2.3.3](#233-das-eintragsdetail-panel-inspektor)).
   * *Hinweis:* Entfernen Sie später einen Stammahn, bietet LineageGraph an, dessen Stämme als **verwaist aufzubewahren** (empfohlen). Sie lassen sich beim erneuten Festlegen reaktivieren oder gezielt bereinigen. Die Stammbearbeitung ist in der **Freien Ansicht** schreibgeschützt; wählen Sie dafür einen Stammahn-Reiter.
3. **Nummerierung prüfen:** Kontrollieren Sie die [Henry-Codes](#glossar-henry-system) in der **Tabelle** ([Abschnitt 2.2.2](#222-das-henry-zählsystem-verstehen--berechnen)), und filtern Sie über den **Stamm-Filter** jedes Kapitel einzeln ([Abschnitt 2.3.1](#231-die-interaktive-datentabelle-nutzen)).
4. **Reife der Kapitel beurteilen:** Vergleichen Sie in **„📊 Statistik“** → **„Qualität & Struktur“** die **Stamm-Vergleichstabelle**, und schließen Sie in **„🔬 Forschung“** mit dem **Stamm-Filter** die wichtigsten Lücken je Kapitel ([Abschnitt 2.7.1](#271-automatische-lückenerkennung--genealogische-heuristiken)).
5. **Optional: Kapitel im Design Studio gestalten:** Lagern Sie die definierten Stämme über **„🌿 Stämme“** als Zweig-Designs aus und gestalten Sie sie getrennt ([Abschnitt 2.4.6](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs)). Speichern Sie den Arbeitsstand ([Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)). Er steht anschließend im Druckformat-Reiter als **Datenquelle** zur Verfügung.
6. **Datenquelle je Band einstellen:** Wählen Sie im Reiter **„Druckformat (LaTeX)“** unter **„Datenquelle & Linienführung“** den Stammahn des Bandes (oder einen Design-Arbeitsstand), die Linienführung und die Generationstiefe ([Abschnitt 2.6.5](#265-druckfertige-buchchroniken-mit-latex-erzeugen)). Wählen Sie die auszugebenden Stämme im Bereich **„Stämme & Substämme“**.
   * *Hinweis:* Alle Einstellungen werden pro Stammahn im Projekt gespeichert. Jeder Band behält so seine eigene Konfiguration.
7. **Einheitliches Erscheinungsbild für alle Bände:** Richten Sie über **„⚙️ Erscheinungsbild & Textmaske“** einmal eine Vorlage ein und speichern Sie sie als eigene Vorlage ([Abschnitt 2.6.5.1](#2651-erscheinungsbild--textmaske-latex-im-detail)). Wählen Sie dieselbe Vorlage bei jedem weiteren Band. Aktivieren Sie bei Bedarf Personen- und Ortsregister, **Stamm-Fortführungsverweise** und **Implex-Verweise**, damit Querverbindungen zwischen den Kapiteln im Buch auffindbar bleiben.
8. **Buchprojekt je Band anlegen:** Wählen Sie je Band einen eigenen **Buch-Projektordner**. Erzeugen Sie dort über **„Starter-Projekt (Master .tex) anlegen…“** eine kompilierbare Master-Datei, und legen Sie im Bereich **„Stämme & Substämme“** die Einleitungsdateien der Kapitel an.
9. **Synchronisieren:** Starten Sie **„export/ synchronisieren“** (alternativ den **Einmal-Export**).
   * *Hinweis:* Der Sync schreibt ausschließlich in `export/`. Ihre Master-Datei und alle Dateien in `texte/intros/` werden nie überschrieben; die Rückmeldung nennt die Zahl der geschützten Dateien. Benennen Sie einen Stamm später um, findet LineageGraph die zugehörige Einleitung weiterhin.
10. **PDF setzen:** Öffnen Sie in Ihrem TeX-Editor die Master-Datei, und setzen Sie das Buch wie in [Abschnitt 2.6.5.2](#2652-latex-dateien-tex-öffnen-und-als-pdf-setzen-z-b-mit-miktex--texstudio) beschrieben.
11. **Fortschreiben:** Pflegen Sie neue Erkenntnisse im Stammbaum, und wiederholen Sie nur Schritt 9 und 10. Ihre Vorworte, Widmungen und Intro-Texte bleiben erhalten.

### Gesamtergebnis
Sie erhalten pro Band ein eigenständiges, mit einem Klick aktualisierbares LaTeX-Projekt mit Stamm-Kapiteln, Einleitungen, Register und Querverweisen. Die zentral definierten Stämme liefern dabei dieselben Namen, Kürzel und Farben in Tabelle, **Stammbaum-Canvas**, **Design Studio**, **Statistik**, **Forschung**, HTML- und LaTeX-Export. Als Begleitmedien können Sie aus demselben Bestand eine [interaktive HTML-Chronik](#263-interaktive-html-chronik-für-den-webbrowser) für die Familie und einen [Posterdruck](#44-vom-datenbestand-zum-wandposter) erzeugen.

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
    * Für Verwandte ohne Netzzugang eignen sich eine [GEDCOM-Teilmenge](#261-gedcom-teilmengen-exportieren) oder eine [HTML-Chronik](#263-interaktive-html-chronik-für-den-webbrowser) mit Rückmeldeformular.
    * Für die Übergabe des vollständigen Arbeitsstands nutzen Sie das passwortgeschützte **Projekt-Paket (`.lgproj`)** ([Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)). Es enthält den Datenbestand des aktiven Stammbaums und wird beim Import als neuer Stammbaum unter einem noch nicht vergebenen Namen angelegt. Geben Sie das Passwort getrennt vom Paket weiter.
    * Erhaltene Ergänzungen führen Sie über den Abgleich ein ([Abschnitt 2.5.2](#252-der-intelligente-abgleich-assistent-staging--erkennung)) und bereinigen sie wie in [4.1](#41-datenbereinigung-nach-einem-gedcom-import).

### Gesamtergebnis
Alle Beteiligten arbeiten an einem gemeinsamen Datenbestand, sehen gegenseitig ihre Aktivität und Forschungsstände und sind vor Datenverlust durch Konflikte, Gerätewechsel und Fehlbedienung geschützt. Der gemeinsam gepflegte Stand fließt unmittelbar in **Statistik**, **Design Studio** und **Export-Center** ein: Jeder Teilnehmer kann jederzeit ein Buch ([4.2](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs)), ein Poster ([4.4](#44-vom-datenbestand-zum-wandposter)) oder eine Chronik aus dem aktuellen Stand erzeugen.

---

## 4.4 Vom Datenbestand zum Wandposter

### Ziel & Anwendungsfall
Für ein Familientreffen oder Jubiläum soll aus einem gepflegten Stammbaum ein großformatiges, gestaltetes Schaubild mit Wappen entstehen, das als Bilddatei zum Druck gegeben wird. Der Ablauf verbindet Datenpflege, Design Studio und Bildexport.

### Beteiligte Module & Voraussetzungen
- **Design Studio** ([Abschnitt 2.4](#24-stammbaum-design-studio))
- **Export-Center**, Reiter **„Design Mode Bild (PNG / JPG / SVG)“** ([Abschnitt 2.6.4](#264-stammbaum-bilder-exportieren-png--jpg--svg))
- Voraussetzung: vollständig erfasste Lebensdaten der darzustellenden Linie ([4.1](#41-datenbereinigung-nach-einem-gedcom-import)), definierter Stammahn und eine Grafikdatei (PNG, JPG oder SVG) für Wappen oder Hintergrund.

### Schritt-für-Schritt-Ablauf
1. **Datenbasis prüfen:** Kontrollieren Sie die darzustellende Linie auf fehlende Namen, Daten und unplausible Verbindungen ([Abschnitt 2.7.1](#271-automatische-lückenerkennung--genealogische-heuristiken)).
2. **Neues Design anlegen:** Klicken Sie im **Design Studio** auf **„📄 Neu“**, und wählen Sie Stammahn und Entwurfsnamen ([Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)).
3. **Umfang strukturieren:** Lagern Sie umfangreiche Nachkommenlinien als Zweig-Designs aus ([Abschnitt 2.4.6](#246-hierarchische-stamm--und-zweig-layouts-zweig-designs)), und prüfen Sie Geschwistergruppen und Linienführung ([Abschnitt 2.4.2](#242-geschwistergruppen-track-routing-und-leitungsbrücken)).
4. **Karten gestalten:** Wählen Sie Zeileninhalte, Schriftschnitt und Jahreszahlen-Darstellung passend zur Postergröße ([Abschnitt 2.4.3](#243-individuelle-kachel--und-zeilengestaltung)). Verwenden Sie auf großen Postern eher reduzierte Zeilen.
5. **Wappen einbinden:** Hinterlegen Sie das Wappen mit geeigneter Deckkraft ([Abschnitt 2.4.4](#244-hintergrundbilder--familienwappen-einbinden)).
6. **Nachgetragene Personen kontrollieren:** Wenn Sie nach dem ersten Layout Personen ergänzt haben, platziert das Design Studio diese bei Bedarf automatisch nach. Solche Karten tragen einen Prüfhinweis. Arbeiten Sie die Liste im Inspektor-Reiter **„Prüfungen“** ab, und bestätigen Sie jede Karte oder alle gemeinsam über **„Alle erledigt“**.
   * *Hinweis:* Manuell fixierte Elemente (Pins) bleiben bei automatischer Platzierung an ihrer Stelle und sind im selben Reiter einsehbar.
7. **Speichern und absichern:** Sichern Sie den Entwurf über **„💾 Speichern“** → **„In Stammbaum speichern“**. Mit `Strg + Z` machen Sie Schritte rückgängig, mit `Strg + Y` stellen Sie sie wieder her ([Abschnitt 2.4.5](#245-design-zustände-anlegen-öffnen-speichern-und-teilen)).
8. **Bild exportieren:** Wählen Sie im Export-Center den gespeicherten Zustand, das Format und die Auflösung **2x** ([Abschnitt 2.6.4](#264-stammbaum-bilder-exportieren-png--jpg--svg)). Für den Druck großer Formate empfiehlt sich **SVG**.
9. **Weitergeben:** Geben Sie das Bild an den Copyshop, oder teilen Sie den Entwurf als `.json`-Datei bzw. Projekt-Paket mit Mitgestaltern.

### Gesamtergebnis
Sie erhalten ein druckreifes Poster-Schaubild und einen gespeicherten Entwurf, der bei neuen Erkenntnissen schnell aktualisiert werden kann. Derselbe Arbeitsstand lässt sich im LaTeX-Export als Datenquelle für das Familienbuch ([4.2](#42-modularer-aufbau-eines-mehrbändigen-familienbuchs)) nutzen.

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
  3. **Fokus im Forschungsassistenten & Export:** Teilauswertungen, Buchchroniken und HTML-Exporte können gezielt auf die Nachkommen oder Vorfahren des gewählten Probanden eingegrenzt werden.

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

## A.4 Darstellungs-, Export- & Archivformate

### <a id="glossar-latex"></a>LaTeX & PDF-Satz
* **Definition:**  
  Ein professionelles, quelltextbasiertes Schriftsatzsystem, das weltweit im wissenschaftlichen Buchdruck verwendet wird. Es trennt Inhalt strikt vom Layout und berechnet Satzspiegel, Trennungen und Schriftbilder typografisch perfekt.
* **In LineageGraph:**  
  Das Programm generiert vollständige, compilierfertige `.tex`-Dateien im 2+1-Modell für Ahnentafeln und Nachkommenchroniken inklusive Stammbaumstrukturen, Namensnormalisierung und genealogischen Sonderzeichen (`*`, `†`, `≈`, `⚭`, `⚮`, `⚯`), die mit Editoren wie TeXstudio und Distributionen wie MiKTeX direkt in hochwertige Buch-PDFs verwandelt werden können.

---

### <a id="glossar-html-chronik"></a>Interaktive HTML-Chronik
* **Definition:**  
  Eine autarke Webanwendung, die als einzelne, in sich geschlossene HTML-Datei ohne externe Abhängigkeiten oder Serveranbindung gespeichert wird.
* **In LineageGraph:**  
  Mit der HTML-Chronik exportieren Sie Ihren Stammbaum für Verwandte und Interessierte. Die Datei läuft auf jedem Computer, Tablet und Smartphone in jedem Standardbrowser und bietet interaktiven D3-Zoom, Volltextsuche, Detail-Drawers und responsive Layouts ohne jede Softwareinstallation.

---

### <a id="glossar-svg"></a>Vektorgrafik (SVG) vs. Rastergrafik (PNG / JPG)
* **SVG (Scalable Vector Graphics):**  
  Ein auf mathematischen Linien, Kurven und Vektoren basierendes Bildformat. Stammbäume im SVG-Format können beliebig vergrößert werden (z. B. auf riesige Wandplaner im DIN-A0-Format), ohne unscharf zu werden oder Pixelkanten zu zeigen.
* **PNG / JPG (Rastergrafiken):**  
  Pixelbasierte Formate. PNG eignet sich durch Transparenz und Schärfe hervorragend für digitale Bildschirmanzeigen und Collagen; JPG für Fotos und platzsparende Druckdateien. LineageGraph bietet hochauflösenden Export (2x Druckqualität) für alle drei Formate.

