<p align="center"><img src="crates/app/assets/brand/fylix-vine.svg" width="96" alt="Fylix-Logo"></p>

<h1 align="center">Fylix</h1>

<p align="center"><b>Ein schneller, GPU-gerenderter Datei-Explorer für Windows, der niemals einfriert.</b><br>
Geschrieben in Rust, angetrieben von GPUI, ausgeliefert als einzelne ausführbare Datei.</p>

<p align="center">
  <a href="https://github.com/seanmars/fylix/releases"><img src="https://img.shields.io/github/v/release/seanmars/fylix?label=download" alt="Aktuelle Version"></a>
  <a href="https://github.com/seanmars/fylix/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/seanmars/fylix/ci.yml?label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 und 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a></p>

<p align="center"><img src=".github/assets/preview.png" alt="Fylix im dunklen Design mit geöffneter Vorschauleiste"></p>

## Warum Fylix

**Bleibt immer reaktionsschnell.** Verzeichnisauflistung, Sortierung, Miniaturansichten,
Ordnergrößen, Suche und Dateioperationen laufen vollständig abseits des UI-Threads. Weder eine
nicht erreichbare Netzwerkfreigabe noch ein Ordner mit 100.000 Dateien blockiert das Scrollen,
Tippen oder Wechseln von Tabs.

**Sofortige Suche.** Filtern Sie den aktuellen Ordner unscharf während des Tippens, durchsuchen Sie
Unterordner in nativer Geschwindigkeit oder durchsuchen Sie den gesamten PC über einen lokalen
Dateinamen-Index. Mit dem optionalen Hintergrunddienst liest Fylix direkt die NTFS Master File Table
und verfolgt das USN-Änderungsjournal, sodass der Index automatisch aktuell bleibt.

**Schnelle, zuverlässige Dateioperationen.** Große lokale Ordner landen im Bruchteil einer Sekunde
im Windows-Papierkorb und lassen sich wie gewohnt wiederherstellen. Kopier- und Verschiebevorgänge
zeigen den Fortschritt live an, reihen sich pro physischem Laufwerk ein, lassen sich pausieren sowie
rückgängig machen und kopieren viele kleine Dateien auf lokalen SSDs parallel.

**Gebaut für die Arbeit mit vielen Ordnern.** Vertikale Tabs in der Seitenleiste lassen sich
anheften oder als benannte Arbeitsbereiche speichern. Jeder Tab lässt sich in zwei Bereiche teilen
– mit synchronisiertem Durchsuchen und Ordnervergleich. Ziehen Sie Dateien direkt auf Tabs,
Favoriten oder Segmente der Pfadleiste.

**Respektiert System und Privatsphäre.** Keine Telemetrie und keine unerwünschten
Hintergrundverbindungen. Fylix schreibt nur dann in die Registry, wenn Sie „Ordner in Fylix öffnen“
aktivieren (bisherige Werte werden gesichert und beim Deaktivieren sauber wiederhergestellt).
Shell-Erweiterungen anderer Programme laufen in einem isolierten Prozess, sodass fehlerhafte
Erweiterungen Fylix nicht zum Absturz bringen können.

Wenn Fylix Ihnen weiterhilft, hilft ein ⭐ auf GitHub anderen, das Projekt zu entdecken.

## Funktionen

<table>
  <tr>
    <td width="50%"><img src=".github/assets/split-view.png" alt="Geteilte Ansicht mit Details links und Symbolen rechts"></td>
    <td width="50%"><img src=".github/assets/context-menu.png" alt="Fylix-Kontextmenü mit der Option Als Fylix-Hintergrund festlegen"></td>
  </tr>
  <tr>
    <td>Jeden Tab in zwei Bereiche teilen – mit synchronisiertem Durchsuchen, Ordnervergleich und getrennten Ansichten.</td>
    <td>Ein schnelles eigenes Kontextmenü mit angehefteten Windows-Befehlen und dem vollen Shell-Menü einen Klick entfernt.</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/quick-look.png" alt="Schnellvorschau einer Markdown-Datei mit Checkliste, Tabelle und Codeblock"></td>
    <td width="50%"><img src=".github/assets/properties.png" alt="Fylix-Eigenschaftenfenster mit visueller Speicherplatz-Aufschlüsselung"></td>
  </tr>
  <tr>
    <td>Schnellvorschau (Leertaste) für Markdown im GitHub-Stil, Bilder, PDFs, Office-Dateien und Code mit Syntaxhervorhebung.</td>
    <td>Eigenes Eigenschaftenfenster (Alt+Enter) mit Speicherplatz-Aufschlüsselung, SHA-256-Prüfsummen und Entsperren von Downloads.</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/icons-light.png" alt="Symbolansicht im hellen Design mit Vorschauleiste"></td>
    <td width="50%"><img src=".github/assets/themes.png" alt="Darstellungseinstellungen mit Designs, Materialien und Akzentfarben"></td>
  </tr>
  <tr>
    <td>Detail-, Symbol- (bis 256 px) und Spaltenansicht samt integrierter, skalierbarer Vorschauleiste.</td>
    <td>Hell, Dunkel, Dunkelgrau und System-Design, Mica/Acrylic/Einfarbig, eigene Akzentfarben und Hintergrundbilder.</td>
  </tr>
</table>

### Durchsuchen & Organisieren

- **Drei Ansichten**: Details, Symbole (stufenlos bis 256 px per `Strg+Mausrad`) und Spaltenansicht.
  Die Detailansicht unterstützt ausklappbare Ordnerbäume, Sortierung nach mehreren Spalten,
  verschiebbare Spalten, Linkziele sowie einklappbare Gruppen. Jeder Ordner kann seine eigene
  Ansicht und Sortierung merken.
- **Tabs, Arbeitsbereiche & geteilte Ansicht**: Tabs anheften, als Arbeitsbereiche speichern, in ein
  eigenes Fenster herausziehen oder in zwei Bereiche mit gemeinsamer Vorschau, synchronisiertem
  Durchsuchen und Ordnervergleich teilen. Mittelklick oder `Strg+Klick` in Seitenleiste, Startseite
  oder Adressleiste öffnet Ordner in einem neuen Tab (`Strg+Doppelklick` in der Dateiliste).
- **Einzelfenster als Standard**: Ordner aus anderen Apps, `Win+E` oder ein erneuter Start von Fylix
  öffnen einen neuen Tab im aktiven Fenster (in den Einstellungen abschaltbar). Mit „Neue Fenster
  öffnen: Letzte Tabs“ werden alle Fenster und Tabs nach einem Neustart wiederhergestellt.
- **Favoriten, Startseite & Ablage**: Favoriten als Kacheln oder Liste anheften, per Drag-and-Drop
  sortieren oder entfernen und ohne Umbenennen des Ordners mit eigenen Namen versehen. Windows-Schnellzugriffe
  werden automatisch übernommen. Die Ablage sammelt Dateien aus verschiedenen Ordnern; aufspringende
  Ordner öffnen sich beim Ziehen automatisch.
- **Flexible Oberfläche & Gesten**: Seitenleiste vergrößern oder auf Symbole einklappen (`Strg+B`,
  optional mit Hover-Vorschau), Bereiche ausblenden, über `›` in der Pfadleiste springen, mit zwei
  Fingern auf dem Touchpad vor- und zurückwischen und die Oberfläche unabhängig von Windows (80%–150%)
  skalieren.
- **Befehlspalette & Tastenkürzel**: `Strg+Umschalt+P` startet jeden Befehl; alle Kürzel lassen sich
  unter Einstellungen › Tastenkürzel anpassen.

### Vorschau & Schnellvorschau

- Größenveränderbare Vorschauleiste und **Schnellvorschau (`Leertaste`)** für Bilder (inkl. SVG),
  PDF, Word, Excel, PowerPoint, Markdown, Code und Text mit Syntaxhervorhebung, Archive, `.gz`-Dateien
  und Ordner.
- Echte Videobild- und PDF-Titelbild-Miniaturen. Zoom per `Strg+Mausrad` in der Schnellvorschau;
  optional leitet die Leertaste an externe Vorschauprogramme wie QuickLook weiter.

### Suche

- Sofortiges Filtern während des Tippens im aktuellen Ordner, schnelle rekursive Unterordnersuche
  und indizierte PC-weite Suche mit unscharfer Suche sowie Filtern für Typ, Erweiterung, Größe und
  Datum ([Suchsyntax](#suchsyntax)).
- Volltextsuche in Textdateien, Quellcode, PDFs und Office-Dokumenten in Ordnern und Unterordnern.
- Häufig geöffnete Dateien und Ordner erscheinen bei der PC-weiten Suche weiter oben (nur lokal; in
  Einstellungen › Suche abschalt- und löschbar).

### Dateioperationen

- Basiert auf der Windows-Shell-Engine mit Fortschrittsanzeige, Pause, Rückgängig und Wiederholen.
  Vorgänge auf demselben Laufwerk reihen sich automatisch ein. Optional mit Kopierprüfung,
  parallelem Kopieren vieler kleiner Dateien auf lokalen SSDs oder Übergabe an externe Kopiertools
  wie TeraCopy *(experimentell)*.
- Mehrfachumbenennen, „In neuen Ordner verschieben“ und Rechtsklick-Ziehen / `Alt`-Ablegen für
  Verschieben, Kopieren oder Verknüpfung.
- Eigenes **Eigenschaftenfenster (`Alt+Enter`)** mit Größen, visueller Speicherplatz-Aufschlüsselung,
  Attributen, Standard-App, SHA-256-Prüfsumme und Entsperren heruntergeladener Dateien – Windows'
  eigenes Fenster ist einen Klick entfernt.
- **Schneller Papierkorb**: Auf lokalen Laufwerken landen große Ordnerbäume in Millisekunden im
  Windows-Papierkorb und lassen sich regulär wiederherstellen. Netzlaufwerke, OneDrive, gesperrte
  Dateien und Richtlinien-Pfade fallen automatisch auf Windows zurück (in Einstellungen abschaltbar).

### Netzwerk, Cloud, Geräte & Archive

- **Netzwerk & Remote**: Nicht erreichbare SMB-Freigaben melden sich schnell zurück und zeigen den
  letzten bekannten Stand; `\\server` listet Freigaben auf. Integriertes SFTP und WebDAV
  *(experimentell; unverschlüsseltes HTTP nur nach expliziter Freigabe pro Ort)*. Eigene Anzeigenamen
  für Netzlaufwerke und Remote-Orte innerhalb von Fylix.
- **Cloud & USB-Geräte**: Synchronisationsstatus für OneDrive und Cloud-Ordner, ohne bei der Vorschau
  Online-Dateien herunterzuladen. USB-Smartphones und MTP-Geräte erscheinen unter „Dieser PC“ zum
  Durchsuchen, Öffnen und Kopieren auf den PC (schreibgeschützt).
- **Archive**: Vorschau und Entpacken von ZIP, 7z (auch passwortgeschützt), tar (`.gz`, `.xz`,
  `.bz2`, `.zst`) und RAR; Komprimieren zu ZIP. RAR sowie `.xz`/`.bz2`/`.zst`-tar nutzen Windows'
  integriertes `libarchive` (am besten ab Windows 11 23H2).

### Windows-Integration & Effizienz

- **Eigenständige Menüs**: Kontextmenüs öffnen sich in eigenen Popup-Fenstern, sodass sie am
  Fensterrand nicht abgeschnitten werden. Heften Sie Befehle aus „Weitere Optionen“ (Git Bash,
  Windows Terminal, VS Code, 7-Zip, NanaZip …) direkt ins Hauptmenü; `Umschalt+Rechtsklick` zeigt
  erweiterte Einträge.
- **Integrations-API**: Launcher und Skripte (Listary, ALTRun, AutoHotkey, PowerShell) können
  Fenster, Tabs und Auswahl abfragen oder Befehle über eine einheitliche JSON-Schnittstelle
  ausführen ([docs/integration.md](docs/integration.md)).
- **Sparsam im Leerlauf**: Keine Neuzeichnungen ohne Änderung, Hintergrundindizierung im
  Windows-Effizienzmodus, Freigabe von Caches im Infobereich.
- **Optionaler Ordner-Handler *(experimentell)***: Öffnet Ordner (inkl. „Im Ordner anzeigen“ aus
  Browsern) in Fylix statt im Explorer, optional samt `Win+E` und Taskleisten-Symbol; beim
  Deaktivieren wird alles sauber zurückgesetzt.
- **Updates & Sprachen**: Signierte Hintergrund-Updates installieren sich beim nächsten Neustart
  (nie während Dateiübertragungen oder über getaktete Verbindungen). Native x64- und ARM64-Builds,
  Sprunglisten, sicheres USB-Auswerfen, Einstellungs-Backup, Screenreader-Unterstützung und 7
  Oberflächensprachen.

*Experimentelle* Funktionen sind durch automatisierte Tests abgedeckt, reifen aber noch im Alltag;
Feedback in [Issues](https://github.com/seanmars/fylix/issues) ist herzlich willkommen.

## Leistung

<p align="center"><img src=".github/assets/responsive.gif" alt="Fylix öffnet einen Ordner mit 100.000 Dateien, scrollt flüssig, sortiert nach Größe um und filtert in Echtzeit beim Tippen"></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="Suche nach einem Dokument in 100.000 Dateien und Unterordnern: Windows Datei-Explorer vs. Fylix (2× Geschwindigkeit; Timer zeigt Echtzeit)"></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="20.000 Dateien (~320 MB) in den Windows-Papierkorb verschieben: Fylix 0.1.0 in 0,19 s vs. Windows Datei-Explorer in 2,8 s (Echtzeit)"></p>

| Benchmark | Fylix 0.1.0 | Windows Datei-Explorer |
| --- | --- | --- |
| Ordner mit 100.000 Dateien öffnen (Kaltstart) | **0,23 s** bis zur vollständigen Liste (erster Frame 142 ms; List + Sort headless 80 ms, 31 MB Spitzen-RAM) | — |
| 1 Datei in 100.000 Dateien & Unterordnern finden | **< 1,2 s** (Treffer erscheinen beim Tippen) | 8,5 s |
| 20.000 Dateien (~320 MB) in den Papierkorb verschieben | **0,19 s** (regulär wiederherstellbar) | 2,8 s |

<details>
<summary>Wie gemessen wurde</summary>

Gemessen auf einem Windows-11-Pro-System (Build 26300) mit AMD Ryzen 7 9800X3D, 128 GB RAM und
NVMe-SSD bei aktiviertem Windows-Defender-Echtzeitschutz und warmen Dateisystem-Caches.

- **100.000-Dateien-Ordner**: Erzeugt via `cargo run --release -p genfiles -- 100000` (100.001
  Einträge). Kaltstart ist der Median aus drei Läufen `fylix <ordner> --bench startup`
  (`first_frame_ms`: 141,9 ms, `first_listing_ms`: 225,2 ms, Frame-Zeit p95 beim Laden: 17,0 ms).
  Headless-Messung mit `fylix <ordner> --bench list` (`list_total_ms`: 79,7 ms, Peak Working Set:
  30,7 MB).
- **100.000-Dateien-Suche**: Beide Programme durchsuchten denselben nicht von Windows Search
  indizierten 100.000-Dateien-Baum nach einer PDF-Datei in einem Unterordner.
- **Papierkorb**: Zwei identische Ordner mit 20.000 Dateien (20 Unterordner × 1.000 Dateien, je
  ~320 MB) auf derselben NVMe-SSD direkt hintereinander: Fylix mit schnellem Papierkorb (`0,187 s`)
  gegenüber dem Windows Datei-Explorer (`2,795 s`). Beide ließen sich regulär wiederherstellen.

Eigene Messungen jederzeit per:

```bash
fylix --bench list     # 100.000 Einträge headless auflisten und sortieren
fylix --bench index    # Gesamt-PC-Suchindex von Grund auf messen
```

</details>

## Installation

Laden Sie die aktuelle Version unter [Releases](https://github.com/seanmars/fylix/releases) herunter:

- **Eigenständige Exe** (`fylix-<version>.exe`): Keine Laufzeitumgebung nötig, startet aus jedem
  Ordner. Standardmäßig liegen Einstellungen in `%APPDATA%\Fylix` und Caches/Logs in
  `%LOCALAPPDATA%\Fylix`. Für einen **vollständig portablen Modus** legen Sie eine leere Datei
  namens `portable` (oder einen Ordner namens `data`) neben `fylix.exe` an.
- **Installer** (`fylix-<version>-setup.exe`): Installiert Fylix ohne Adminrechte für Ihr Konto oder
  systemweit unter Programme, inkl. Startmenü und Deinstallation über Windows-Einstellungen › Apps.

Für ARM64-PCs stehen die `-arm64`-Pakete bereit (`fylix-<version>-arm64.exe`,
`fylix-<version>-arm64-setup.exe`).

Die Builds sind noch nicht Authenticode-signiert; SmartScreen fragt beim ersten Start eventuell nach.
Details zur Prüfung finden Sie unter [Downloads prüfen](#downloads-prüfen).

<details>
<summary><b>Optionaler Hintergrund-Suchdienst</b></summary>

Über **Einstellungen › Suche › Live-Updates** lässt sich ein kleiner Windows-Dienst (`FylixIndex`,
einmalige Admin-Freigabe) installieren. Er liest ausschließlich NTFS-MFT und USN-Änderungsjournal –
niemals Dateiinhalte – und meldet keine Pfade aus anderen Benutzerprofilen. Entfernung erfolgt an
derselben Stelle.

</details>

## Suchsyntax

Drücken Sie `Strg+F` für das Suchfeld; `Tab` wechselt in das Panel für Suchbereich (**dieser Ordner**,
**Unterordner**, **dieser PC**) und Filter. Der aktuelle Ordner wird unscharf gefiltert (`rprt` findet
`report`); beginnend mit `'` (`'report`) werden nur exakte Treffer angezeigt.

| Filter | Beispiel | Bedeutung |
| --- | --- | --- |
| `type:` | `type:image;video`, `type:folder` | Dateityp: `folder`, `document`, `image`, `audio`, `video`, `archive`, `code`, `app` |
| `ext:` oder `*.` | `ext:pdf;docx`, `*.png` | Dateiendung |
| `size:` | `size:>10mb`, `size:1mb..10mb`, `size:large` | Dateigröße (`empty`, `tiny`, `small`, `medium`, `large`, `huge`, `gigantic`) |
| `dm:` | `dm:today`, `dm:7d`, `dm:2026-12`, `dm:>2026-01-01` | Änderungsdatum: Schlüsselwort, relativer Zeitraum oder Datumsbereich |
| `file:` / `folder:` | `folder: photos` | Nur Dateien oder nur Ordner |
| `ordner\name` | `docs\report` | Element in einem Ordner passend zu `docs` |
| `content:` | `content:"Frist"` | Textsuche innerhalb von Dateien inkl. PDF und Office (Ordner & Unterordner) |

## Tastatur

<details>
<summary>Tastenkürzel</summary>

| Tasten | Aktion |
| --- | --- |
| `Strg+T` | Zu Ordner wechseln (Verlauf, offene Tabs und Pfade) |
| `Strg+Umschalt+P` | Befehlspalette (alle Befehle; alle Kürzel in den Einstellungen änderbar) |
| `Strg+N` | Neues Fenster im aktuellen Ordner |
| `Strg+W` · `Strg+Umschalt+T` | Tab schließen (oder aktiven Split-Bereich) · geschlossenen Tab wiederherstellen |
| `Strg+Tab` · `Strg+Umschalt+Tab` · `Strg+1…9` | Tabs wechseln |
| `Strg+Umschalt+S` · `Strg+Umschalt+D` | Dual-Pane: synchronisiertes Durchsuchen · Ordner vergleichen |
| `Alt+C` · `Alt+M` | Geteilte Ansicht: Auswahl in anderen Bereich kopieren · verschieben |
| `Strg+F` · `Strg+Umschalt+F` · `Strg+K` | Suchen: dieser Ordner · Unterordner · ganzer PC |
| `Strg+L` · `Alt+D` | Pfad bearbeiten |
| `F6` · `Umschalt+F6` | Hauptbereiche wechseln |
| `Tab` · `Umschalt+Tab` | Fokusstopps durchlaufen |
| `Alt+←` · `Alt+→` · `Alt+↑` | Zurück · vorwärts · eine Ebene höher |
| `F5` · `Strg+R` | Aktualisieren |
| `Leertaste` | Schnellvorschau |
| `Alt+Enter` | Eigenschaften |
| `F2` | Umbenennen (bei Mehrfachauswahl: Stapelumbenennen) |
| `Umschalt+F10` | Kontextmenü |
| `Strg+Umschalt+N` | Neuer Ordner |
| `Strg+C` · `Strg+X` · `Strg+V` | Kopieren · Ausschneiden · Einfügen |
| `Strg+Umschalt+C` | Vollständigen Pfad kopieren |
| `Strg+Z` · `Strg+Y` / `Strg+Umschalt+Z` | Letzte Dateioperation rückgängig · wiederholen |
| `Strg+Umschalt+A` | Zur Ablage hinzufügen |
| `Entf` · `Umschalt+Entf` | Papierkorb · endgültig löschen |
| `Strg+H` | Versteckte Elemente ein-/ausblenden |
| `Strg+B` | Seitenleiste ein-/ausklappen |
| `Strg+Umschalt+1…4` · `Strg+Umschalt+6` | Symbole (extragroß bis klein) · Detailansicht |
| `Strg+,` | Einstellungen öffnen |

</details>

## Barrierefreiheit

Fylix unterstützt Windows-Screenreader über UI Automation (Narrator, NVDA, JAWS) und wurde mit NVDA
sowie UI-Automation-Werkzeugen geprüft. Eine vollständige Übersicht aller Kürzel nach Bereich bietet
der [Tastatur-Leitfaden](docs/keyboard.md). Fehler oder fehlende Ansagen melden Sie bitte per
[Issue](https://github.com/seanmars/fylix/issues) inklusive Name und Version Ihres Screenreaders.

## FAQ

<details>
<summary><b>Schränkt AGPL-3.0 die private oder geschäftliche Nutzung ein?</b></summary>

Nein. Verpflichtungen entstehen erst beim Weitergeben einer modifizierten Version oder beim
Anbieten über ein Netzwerk. Die reguläre Nutzung – auch im Unternehmen – ist uneingeschränkt frei.

</details>

<details>
<summary><b>Was ändert Fylix an meinem System?</b></summary>

Nichts ohne Ihre ausdrückliche Zustimmung. Einstellungen und Caches liegen in `%APPDATA%\Fylix` und
`%LOCALAPPDATA%\Fylix` (oder im lokalen `data`-Ordner im portablen Modus). Der optionale Suchdienst
registriert `FylixIndex`; die optionale Einstellung „Ordner in Fylix öffnen“ schreibt nur unter
`HKEY_CURRENT_USER\Software\Classes` (samt Sicherung für lückenlose Wiederherstellung via
`fylix --restore-explorer`) und fragt einmalig per UAC nach einer COM-Klasse für Programme mit
Adminrechten (Fylix selbst läuft nie erhöht).

</details>

<details>
<summary><b>Wie entferne ich Fylix vollständig?</b></summary>

Über **Einstellungen › Über › Fylix von diesem PC entfernen** (oder Windows-Einstellungen › Apps beim
Installer), alternativ per Terminal: `fylix --uninstall` (`--keep-settings`, `--quiet`, `--dry-run`).
Vor manuellem Löschen einer eigenständigen Exe bitte „Ordner in Fylix öffnen“ deaktivieren oder
`fylix --restore-explorer` ausführen.

</details>

<details>
<summary><b>Warum warnen SmartScreen oder mein Antivirenprogramm?</b></summary>

Die Builds sind noch nicht Authenticode-signiert. Jedes Release enthält SHA-256-Prüfsummen,
minisign-Signaturen, GitHub-Build-Attestierungen (`gh attestation verify fylix-<version>.exe -R seanmars/fylix`)
und VirusTotal-Links – oder Sie kompilieren selbst aus dem Quellcode.

</details>

<details>
<summary><b>Wird es eine Linux- oder macOS-Version geben?</b></summary>

Derzeit nicht geplant. Zwar sind `crates/core` und `crates/formats` weitgehend plattformunabhängig,
doch die zentralen Geschwindigkeitsvorteile von Fylix beruhen auf Windows-spezifischen APIs
(NTFS-MFT/USN-Journal, isolierte Shell-Menüs, schneller Papierkorb).

</details>

## Bewusste Grenzen

Um Fylix dauerhaft schnell, stabil und wartbar zu halten, sind einige Punkte bewusst ausgeschlossen:

- **In-Process-Plugins**: Fremdcode im Hauptprozess führt zu Abstürzen, Rucklern und API-Altlasten.
  **Alternative:** die externe JSON-[Integrations-API](docs/integration.md).
- **Code-Injektion (Ersetzen von Öffnen/Speichern-Dialogen)**: Keine DLL-Injektion in fremde Prozesse.
- **Selbstständige Ausführung als Administrator**: Fylix läuft stets mit normalen Benutzerrechten;
  einzelne privilegierte Dateiaktionen laufen über Windows UAC.
- **Spezialcode für einzelne Dritt-Apps**, **ungefragter Netzwerkverkehr**, **eingebetteter Browser**
  und **Funktionen, die Fylix verlangsamen**.
- **Pull Requests (derzeit)**: Externe PRs werden aktuell nicht angenommen (siehe
  [CONTRIBUTING.md](CONTRIBUTING.md)); Fehlerberichte und Ideen sind in
  [Issues](https://github.com/seanmars/fylix/issues) willkommen.

## Problem melden

Am schnellsten direkt über **Einstellungen › Über › Problem melden › Issue auf GitHub öffnen**
(Systemdaten und Logs werden automatisch anonymisiert), oder über `%LOCALAPPDATA%\Fylix\fylix.log`.

## Aus dem Quellcode bauen

Voraussetzungen: Windows 10 oder 11, Visual Studio MSVC-Buildtools und `rustup`.

```bash
cargo fylix                                     # bauen und starten
cargo fylix -- "C:\Windows"                     # bestimmten Ordner öffnen
cargo nextest run --workspace --test-threads 1  # Tests seriell ausführen
cargo lint                                      # strenges Clippy wie in der CI
```

| Pfad | Beschreibung |
| --- | --- |
| `crates/core` | Plattformunabhängiges Modell: Auflistung, Sortierung, Filter, Suche, Index |
| `crates/formats` | Parser für Vorschau & Inhaltssuche: Office, Markdown, PDF-Text, EXIF, Encodings, Syntax-Highlighting |
| `crates/remote` | Remote-Dateisysteme (SFTP und WebDAV) |
| `crates/platform` | OS-Schicht ohne UI-Abhängigkeit: Dateioperationen, isolierte Shell-Menüs, Laufwerke, Papierkorb |
| `crates/ui` | Designsystem und GPUI-Komponenten |
| `crates/app` | GPUI-Desktopanwendung und Windows-Anbindung |
| `crates/indexd` | Optionaler Windows-Hintergrunddienst (NTFS MFT & USN-Journal) |
| `crates/notes` | Release-Notes-Parser und lokalisierte Changelogs |
| `tools/xtask` | Release-Automatisierung: Changesets, Versionierung, Lizenzen, Paketierung |

## Downloads prüfen

- **GitHub-Build-Attestierung**: `gh attestation verify fylix-<version>.exe -R seanmars/fylix`
- **Minisign-Signatur**: Jedes Artefakt bringt eine `.minisig`-Datei mit; der integrierte Updater
  installiert ausschließlich mit dem Fylix-Schlüssel signierte Updates.

## Datenschutz

Fylix erfasst keinerlei Telemetrie. Netzwerkverbindungen erfolgen ausschließlich für optionale
Update-Prüfungen bei GitHub Releases, für selbst angestoßene Update-Downloads sowie für SMB-, SFTP-
oder WebDAV-Orte, die Sie selbst öffnen. Unter **Einstellungen › Über › Updates › Download-Route**
lässt sich bei Bedarf ein eigener HTTPS-Mirror oder HTTP-Proxy angeben; die Signaturprüfung bleibt
stets aktiv.

## Danksagungen

Fylix basiert auf [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) von Zed und
den in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) aufgeführten Open-Source-Crates. Die
Suchsyntax orientiert sich an [Everything](https://www.voidtools.com/), das Design an
[Files](https://files.community/) und die vertikale Tab-Leiste an Arc.

Fylix begann ursprünglich als Fork von [Arke](https://github.com/Koimsurai/Arke) von Koimsurai und
den Mitwirkenden. Vielen Dank für diese Grundlage.

## Lizenz

Veröffentlicht unter [AGPL-3.0](LICENSE). Fylix ist eine modifizierte Version von
[Arke](https://github.com/Koimsurai/Arke), abgezweigt von Commit `fff996f` (2026-12-05) und am
2026-12-06 in Fylix umbenannt; ursprüngliche Urheberrechtshinweise bleiben erhalten. Hinweise zu
Drittanbietern stehen in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), vollständige
Lizenztexte in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
