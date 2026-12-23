# Interne Entwicklungsnotiz · erster Vergleichsprototyp

## Entscheidung

Für Windows 10 und 11 x64 verwendet der Prototyp die Windows-API über die Rust-Bindings von Microsoft. Das Fenster, die gesamte Darstellung, die Ereignisverarbeitung und der Simulator sind in Rust geschrieben. Windows liefert native Schaltflächen, Schieberegler und Menüs. Die Darstellung erfolgt doppelt gepuffert mit GDI. Pro Monitor ist eine eigene DPI-Skalierung aktiviert. Die Lösung benötigt keine Web-Laufzeit und keinen zusätzlichen Shader-Compiler. Dafür müssen wir Layout, Fokus, Zeichnen und die Sicherheit der Windows-Aufrufe selbst warten.

| Kriterium | GPUI 0.3.0 | Iced 0.14.0 | Rust mit Win32 |
| --- | --- | --- | --- |
| Praktischer Versuch | Testfenster mit gpui und gpui_platform. Der Build brach im Direct3D-11-Renderer bei der Suche nach dem Windows SDK ab. Auch der isolierte Shader-Bauschritt schlug fehl. | Minimalfenster mit Knopf und Regler im Debug-Build erfolgreich gestartet. tiny-skia, thread-pool und crisp ohne Standardfeatures. | Getesteter Release-Build der Monitorübersicht |
| Grafik und Skalierung | Direct3D 11, Windows-Shader benötigen hier SDK und fxc. DPI-Verhalten auf diesem System ungeprüft. | Softwareausgabe ohne wgpu funktionierte. Skalierungsfaktoren über die Fenster-API. | GDI, logische Maße, WM_DPICHANGED. Fenstergrößen geprüft, Wechsel zwischen verschiedenen DPI-Stufen offen. |
| Tastatur und Hilfstechniken | Fokus, Tastenbindungen und AccessKit sind dokumentiert, kein Laufzeittest möglich. | In der Probe erkannte Windows UI Automation nur den Fensterrahmen. Tab meldete keinen Fokus auf Knopf oder Regler. | Windows UI Automation meldete alle Bildschirmknöpfe, Status und drei Regler samt Namen und Werten. Vollständiger Narrator-Test offen. |
| Tray | Separate Windows-Anbindung einplanen | Separate Windows-Anbindung einplanen | Shell_NotifyIconW und eigenes Menü im Nachrichtenablauf |
| Pflege und Lizenz | Apache-2.0, vor 1.0, mögliche API-Änderungen | MIT, deklarative Oberfläche, weitere Arbeit für Windows-Zugänglichkeit | Zwei Cargo-Abhängigkeiten, mehr eigener Windows-Code. Unsichere Aufrufe auf die Fensterschicht beschränkt. |
| Start und Speicher | Nicht messbar | Funktionsumfang und Buildprofil nicht vergleichbar | Messung unten |

Quellen für die Auswahl sind die [GPUI-Dokumentation](https://gpui.rs/), die [veröffentlichte Version](https://docs.rs/crate/gpui/0.3.0), der [Direct3D-Bauschritt](https://docs.rs/crate/gpui_renderer_d3d11/0.3.0/source/build.rs), [Iced-Features](https://docs.rs/crate/iced/0.14.0/features), [Iced-Fenster](https://docs.rs/iced/0.14.0/iced/window/index.html), [Microsofts Rust-Bindings](https://github.com/microsoft/windows-rs), [Windows-Regler](https://learn.microsoft.com/windows/win32/controls/trackbar-controls) und [Infobereich](https://learn.microsoft.com/windows/win32/shell/notification-area). Die Vergleichsprogramme waren lokale Versuche und sind keine Bestandteile der Ausgabe.

## Herkunft und Abhängigkeiten

DDCFlow wird unter GPL-3.0-only entwickelt. Testgeräte und Beispiele sind frei erfunden.

Das Lockfile enthält neben diesem Projekt nur windows-sys 0.61.2 und windows-link 0.2.1. Beide bieten MIT oder Apache-2.0 an. Für diese Kombination mit GPL-3.0-only werden die MIT-Bedingungen samt unveränderten Hinweisen in `licenses/` verwendet. Der MIT-Hinweis des Rust-Projekts liegt ebenfalls dort. Siehe [Rust-Lizenzhinweise](https://rustc-dev-guide.rust-lang.org/licenses.html) und [GNU zur GPLv3](https://www.gnu.org/licenses/quick-guide-gplv3.pdf). Vor einer Weitergabe sind die vollständigen Laufzeit- und Toolchain-Hinweise einschließlich der Standardbibliothek und MinGW sowie Quelltextbereitstellung gesondert zu prüfen. Dies ist keine Freigabe zur Distribution.

## Aufbau und Grenzen

* Der Kern in `src/lib.rs` verbietet unsicheren Code. Stabile fiktive IDs sind unabhängig von der Reihenfolge. Die Positionen stammen aus virtuellen Rechtecken mit verschiedenen Auflösungen. Es gibt keine Erkennung echter Geräte.
* Ein Arbeitsthread besitzt das Backend und verarbeitet die Aufträge der Reihe nach. Vor Profiländerungen werden alle Ziele geprüft. Leseversuche warten nach einem Ausfall 60 und dann 120 ms. Schreibaufträge werden nicht wiederholt. Bei verkürzter Eingangsliste wird der vorhandene Vorrat ergänzt. Testfehler sind außerhalb der Backend-Schnittstelle eingespeist.
* Eine echte Implementierung braucht zusätzlich Hotplug-Schutz, eindeutige Gerätekennungen, bestätigte Rückmeldungen pro Schreibvorgang, Zeitgrenzen und Begrenzung schnell aufeinanderfolgender Regleraufträge. Die [Etappen](PLAN.md) beginnen mit reiner Erkennung und Lesebetrieb.
* `src/main.rs` verbindet Ereignisse und Warteschlange. `src/paint.rs` berechnet Layout und Darstellung. Die Sprachdateien enthalten pro Zeile einen Schlüssel und einen Wert, getrennt durch das erste Gleichheitszeichen. Texte werden als Daten eingebettet. Eine neue Sprache erfordert einen neuen Eintrag in `src/lang.rs` und eine Auswahltaste.
* Das Fenster hat eine separate Klassenkennung. Ein Tray-Symbol pro laufender Vorschau. Die Sitzung hat keinen dauerhaften Speicher und verwendet nur simulierte Geräte.

## Reproduzieren

Getestet mit Rust 1.100.1 für x86_64-pc-windows-gnu und passendem MinGW-Linker unter Windows 11 x64. Benötigt werden Cargo, rustfmt, Clippy und der Python-3-Launcher. In einer entsprechenden PowerShell im Projektordner ausführen.

```powershell
./scripts/build.ps1
py -3 scripts/privacy.py --staged --history --package out/DDCFlow-Preview.exe
```

Der zweite Aufruf verlangt eine lokal verifizierte Identität. Das Bauskript prüft Format, Tests und Clippy mit Warnungen als Fehler, baut mit festgeschriebenen Abhängigkeiten, prüft die Binärdatei und vergleicht den Hash der Kopie. Es setzt Pfadabbildungen für Quelltext, Toolchain, Benutzerverzeichnis, Cargo und Buildausgabe. Die EXE besteht unabhängig vom lokalen Buildverzeichnis. Durch `cargo test --locked --release --lib` lässt sich die Kernlogik ohne Fenster prüfen.

## Verifikation und Messung

* Formatprüfung, 14 Rust-Tests, Clippy für alle Ziele, Release-Build und sechs Datenschutztests erfolgreich. Die Rust-Tests decken Geometrie, stabile Zuordnung, Einzelauswahl, Profile, die Warteschlange, Leseprobleme, lokalisierte Beschriftungen, Platzhalter und kollisionsfreie Positionen ab.
* Am laufenden Fenster geprüft wurden vier Geräte, Sprachwechsel in beide Richtungen mit vorgemerktem Eingang, bewusstes Umschalten, Maus und Zifferntasten, alle drei Regler, beide Profile mit Ausnahme, Einzelansicht, Mindestbreite und Mindesthöhe, Fokusverlust sowie alle drei Lesetests. Die kleine Ansicht wurde auf diesem System bis zum sichtbaren Fenstermaß von etwa 760 × 633 Pixeln verkleinert. Keine DDC-Zugriffe auf reale Hardware.
* Die Schaltfläche blendete das Fenster in den Infobereich aus. Die private Symbolnachricht und die Öffnen- und Beenden-Befehle wurden am gestarteten Messprozess direkt ausgelöst. Ein vollständiger manueller Klicktest im Windows-Infobereich bleibt offen.
* Einzelner Prozessstart der fertigen EXE bis zur ersten wartenden Nachrichtenschleife mit antwortendem Fenster nach etwa 116 ms. Messung per Stoppuhr ab Prozessstart mit WaitForInputIdle, Fensterhandle und Responding. Kein Neustart des Rechners und kein geleerter Dateicache, daher kein garantierter Kaltstart. Keine Messung des genauen Zeitpunkts der Bildausgabe.
* Nach zwei Sekunden Beruhigungszeit jeweils 20 Stichproben im Abstand von etwa 500 ms. Sichtbar im Mittel 17,77 MiB Working Set und 2,88 MiB privater zugesicherter Speicher. Ausgeblendet 20,55 MiB und 3,18 MiB. In beiden Intervallen von gut zehn Sekunden betrug die gemessene Differenz der Prozess-CPU-Zeit 0 ms innerhalb der Messauflösung. Der Tray-Test folgte auf Fensterinspektion und Hilfstechniken. Der Unterschied lässt sich dem Tray nicht isoliert zuschreiben.
* Windows 10, mehrere Grafiktreiber und verschiedene DPI-Stufen sind noch nicht praktisch geprüft.

## Datenschutz

Nur lokale Git-Konfiguration. Der Abgleich erfolgte mit der tatsächlich vom angemeldeten GitHub-Konto zugeordneten Noreply-Identität. Die Hooks prüfen den vollständigen Index über Git-Objekte, die effektiven Autor- und Committer-Werte, Signaturoptionen und die Commit-Nachricht. Keine globale Konfiguration ändern. Keine Personen- oder Gerätewerte in Meldungen aufnehmen.

`scripts/privacy.py` prüft Textmuster und lokal ermittelte Namen. Zusätzliche private Suchbegriffe können über `DDCFLOW_PRIVATE_TERMS` nur im Prozess mit senkrechtem Strich getrennt vorgegeben werden. Die Suche ist heuristisch und kann keine vollständige Anonymität garantieren. Prüfe Inhalte zusätzlich manuell. Die Prüfergebnisse enthalten nur Kategorien. Für Pakete werden ZIP-Inhalte, Textdateien und x64-EXE einschließlich UTF-16 in beiden Ausrichtungen, Debug-Verzeichnis, COFF-Symbolen und CodeView-Markierungen geprüft. Die untersuchte EXE enthält Namen von DWARF-Abschnitten als Text, aber keine entsprechenden PE-Abschnitte, Debug-Verzeichnisse oder PDB-Verweise. Bilder sind separat visuell zu kontrollieren. Komprimierte Installer benötigen später eigene Entpack- und Prüfverfahren.
