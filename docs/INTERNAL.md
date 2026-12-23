# Entwicklung und Prüfung von DDCFlow

## Entscheidung für die erste Monitorübersicht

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

Der aktuelle Stand verwendet Win32, GDI und GDI+ über die Microsoft-Bindings. Die eingebetteten Konturen für die Bedienelemente tragen die Lizenzhinweise von Lucide und Feather. Die Quellen der Abhängigkeiten sind in Cargo.lock festgeschrieben. Die Hinweise für das Windows-Ziel liegen in [Dependencies.md](../licenses/Dependencies.md) und [Lucide.txt](../licenses/Lucide.txt). Vor einer Verteilung sind Laufzeit- und Toolchain-Hinweise einschließlich der Standardbibliothek und MinGW sowie Quelltextbereitstellung separat zu prüfen.

## Architektur und Grenzen

* Der Kern in `src/lib.rs`, `workspace.rs`, `migration.rs` und `commands.rs` verbietet unsicheren Code. Er prüft Werte, Konfiguration, Termine, Kürzel, Befehle und XML. Die Windows-Schicht hält Gerätezugriffe, Shell-Funktionen und Benutzeroberfläche getrennt.
* `engine.rs` serialisiert Geräteaufträge. Unterschiedliche Geräte können parallel antworten. Vor dem Schreiben prüft das Backend Gerätekennung und Topologie. Ein physisches Gerät kann trotz Vorprüfung getrennt werden. Mehrere Schreibvorgänge sind keine atomare Transaktion. Bei Teilfehlern werden erfolgreiche Monitore getrennt aktualisiert.
* Bei einem ungültigen oder fehlgeschlagenen Leseversuch vor einer Pegeländerung folgen höchstens zwei Wiederholungen mit 60 und 120 ms Pause. Schreibaufträge werden nicht automatisch wiederholt. Ein einzelner Treiberaufruf lässt sich nicht abbrechen. Die Diagnose prüft die Abbruchanforderung vor der nächsten Zusatzabfrage.
* Ohne Auswahl startet die Simulation. Die Datei `.windows` im Konfigurationsordner merkt die Wahl des Lesemodus. Der Start wartet auf die Windows-Abfrage, bevor er Aufrufparameter verarbeitet. Bei Fehlern gibt es einen eigenen Zustand mit Wiederholung und Rückkehr zur Simulation. Der Schreibzugriff erfordert eine Freigabe in der laufenden Sitzung. Ein Windows-Anmeldestart kann damit kein Profil auf physischen Geräten auslösen. Abmeldeaktionen hängen vom verfügbaren Zeitfenster des Betriebssystems ab.
* Die lokale Zuordnung nutzt opake Schlüssel. Die ursprüngliche Gerätekennung bleibt in der Sitzung. Die Schlüssel sind keine Anonymisierung. Konfigurationsdateien und Backups bleiben privat. Eine Konfigurationssicherung gehört ausschließlich in die dafür vorgesehene Importfunktion.
* `view.rs`, `pages.rs`, `dialogs.rs` und `controls.rs` erzeugen die Darstellung. `paint.rs` und `vector.rs` zeichnen sie samt Untergrund der Kindfenster. `dropdown.rs`, `popup.rs` und `prompt.rs` implementieren Auswahllisten, Infobereich und Rückfragen. Die Fenstergestaltung setzt ausschließlich Hell-Dunkel-Modus, Titel- und Textfarbe. Den Rahmen steuert Windows. Vier TSV-Dateien liefern die integrierten Texte. Zusätzliche JSON-Dateien werden auf Sprachkürzel, Größe, Schlüssel, Steuerzeichen und Platzhalter geprüft.
* `pipe.rs` stellt auf Wunsch eine Windows Named Pipe bereit. Der separate API-Test kommuniziert über diese Schnittstelle. Der Simulationsmodus des Testfensters arbeitet nur mit Testdaten. Die Stream-Deck-Anbindung in `deck.rs` empfängt [native WebSocket-Ereignisse](https://docs.elgato.com/streamdeck/sdk/v1/references/websocket/plugin/) ausschließlich über eine Verbindung zu Loopback. Halten blättert durch die Profile, kurzes Drücken fordert eine bestehende Zuordnung an. Ein positiver API-Bescheid bestätigt die Annahme der Anfrage.

## Reproduzieren

Getestet mit Rust 1.100.1 für x86_64-pc-windows-gnu und passendem MinGW-Linker unter Windows 11 x64. Benötigt werden Cargo, rustfmt, Clippy und der Python-3-Launcher. Für die Ressourcen muss windres im Suchpfad liegen. Für das Setup wird NSIS 3.13 über DDCFLOW_NSIS oder den Suchpfad benötigt. In einer entsprechenden PowerShell im Projektordner ausführen.

```powershell
./scripts/build.ps1
py -3 scripts/package.py --setup
py -3 scripts/test_setup.py
py -3 scripts/test_deck.py
py -3 scripts/privacy.py --staged --history --package out/DDCFlow-Rust-0.3.2.exe out/DDCFlow-Rust-0.3.2.zip out/DDCFlow-Rust-0.3.2-StreamDeck.zip out/DDCFlow-Rust-0.3.2-Setup-x64.exe out/DDCFlow-Rust-0.3.2-SHA256SUMS.txt
```

Der letzte Aufruf verlangt eine lokal verifizierte Identität. Das Bauskript prüft Format, Tests und Clippy mit Warnungen als Fehler, baut mit festgeschriebenen Abhängigkeiten, prüft die Binärdatei und vergleicht den Hash der Kopie. Es setzt Pfadabbildungen für Quelltext, Toolchain, Benutzerverzeichnis, Cargo und Buildausgabe. Die EXE besteht unabhängig vom lokalen Buildverzeichnis. Durch `cargo test --locked --release --lib` lässt sich die Kernlogik ohne Fenster prüfen.

## Windows-Setup und Fensterrahmen

* Der Unicode-Assistent nutzt NSIS 3.13 und MUI2. Die Installation verwendet einen eigenen Programmordner und getrennte Einträge für Deinstallation und Anmeldung. Die NSIS-Routinen und Einrichtungstexte basieren auf dem DDCFlow-Setup von DokuKaefer. Die benötigten NSIS-Hinweise liegen unter licenses/NSIS.txt.
* Der Paketprüfer baut den lokalen Assistenten erneut und verlangt bytegleiche Ausgabe. Er prüft Blockgrenzen, Prüfsumme, eingebettete Hilfsprogramme, Dialogressourcen, das rekonstruierte Deinstallationsprogramm und alle Einzeldateien. Nur der NSIS-Starter und seine Module sind 32-Bit. Das Anwendungsprogramm ist x64. Komprimierte oder abweichende Pakete werden zurückgewiesen.
* Der Testassistent erhält einen eigenen zufälligen Registrierungsschlüssel und temporäre Ordner im Projekt. Startmenü, Desktop und Run-Einträge sind im Test umgeleitet. Die Abschlussseite startet keine installierte App. Im Test werden ausschließlich eigene Testdateien entfernt.
* Der Rahmen folgt WM_ACTIVATE über die Windows-Fensterverwaltung. Die Titelleiste hat eine eigene Farbe. Die Layoutprüfung läuft in der Gerätewarteschlange und vergleicht aktive Windows-Pfade. Ein unverändertes Layout löst keine zusätzliche DDC-Abfrage aus.

## Verifikation der Vorschau 0.3.2

* Unter Windows 11 x64 bestanden die Formatprüfung, 17 Kerntests, 54 Tests der Windows-Anwendung, der separate Kerntest, Clippy mit Warnungen als Fehler, der optimierte Build und acht Datenschutztests. Der Paketprüfer verglich den Inhalt beider Archive, des Setups und der Deinstallation. Die vier Prüfsummen wurden unabhängig mit den Dateien abgeglichen.
* Fünf isolierte Setup-Tests umfassen den Assistenten in vier Sprachen einschließlich Zurück und Weiter, eine Erstinstallation, Aktualisierung, Reparatur, Verschieben, Ablehnung einer älteren Version, belegte Zielordner, fremde Startoptionen, gesperrte Programmdateien, portable Daten, Deinstallation und manipulierte Pakete. Bei einem frühen Durchlauf blieb der Deinstaller selbst zurück. Das Entfernen wartet nun auf die Freigabe der Dateien. Der Wiederholungstest hält die Datei vorübergehend geöffnet.
* Native Fenster mit Testdaten und die synthetische Browseransicht wurden lokal verglichen. Neben der Übersicht wurden Eingänge, Profile samt Editor, Steuerung, Automatisierung, Diagnose, Einstellungen, Changelog und Infobereich verglichen. Für die Layouttests wurden vier Fensterbreiten und vier Sprachen verwendet. Das laufende Fenster wurde mit getrennten Entwürfen für zwei Monitorkarten sowie mit Speichern, Abbrechen, Löschrückfrage und der angehefteten Schnellsteuerung geprüft.
* Am sichtbaren Simulationsfenster wurden Aktivierung und Deaktivierung über Fensternachrichten ausgelöst. Die vier Kanten hatten aktiv jeweils einen blauen Pixel und wechselten beim Deaktivieren zur Systemfarbe. Die Messung gilt für die getestete Skalierung. Die abgerundeten Außenecken wurden für lokale Bilder ausgespart. Die Titelleiste wird von Windows gezeichnet.
* Die freigegebene Geräteprüfung bestand aus dem Auslesen und dem Abgleich der Konfiguration. Der Start fand die vorhandenen Profile, die Profilaktionen blieben gesperrt und die ausführliche Diagnose lieferte Antworten. Die Quelldatei und beide Zieldateien waren nach der Prüfung unverändert. Ein Wechsel der Monitoranordnung wurde mit simulierten Nachrichten und getrennten Testkanälen geprüft.
* Der lokale Elgato-Prüfer akzeptierte das entpackte Modul. Ein lokaler WebSocket-Test mit dem Paket und der Simulation prüfte Anmeldung, Tastenzuordnung, erneute Anzeige, langen und kurzen Tastendruck, verschwundene Tasten und eine fehlende Zuordnung. Kein externer Dienst und keine reale Profilaktivierung.
* Offen bleiben eine echte Installation im Benutzerkonto, Windows 10, unterschiedliche DPI-Stufen am laufenden System, physisches Ab- und Anstecken, An- und Abmeldung, globale Eingabegeräte und Tasten am Stream Deck. Die Simulation deckt Schreibbefehle ab. An realen Monitoren wurde ausschließlich gelesen. Der Sichtvergleich belegt keine vollständige Pixelgleichheit.

## Verifikation der Vorschau 0.3.1

* Formatierung, Clippy mit Warnungen als Fehler, optimierter Build, 17 Kerntests, 48 Windows-Tests und acht Tests der Datenschutzprüfung bestanden. Der separate Kerntest wurde ebenfalls ausgeführt. Beide ZIP-Dateien wurden nach dem Erstellen inhaltlich abgeglichen. Der lokale Elgato-Prüfer akzeptiert das entpackte Modul.
* Bei der direkten Übernahme wird zuerst die gesamte Eingabe geprüft. Alle Verweise auf denselben Monitor erhalten denselben lokalen Schlüssel. Die Sicherung enthält bytegetreue Kopien der vorhandenen Konfigurationsdateien. Erst danach wird die neue Windows-Datei atomar ersetzt und erneut eingelesen. In der Vorschau bleiben die Simulation und der lokale Verlauf erhalten. Profilkürzel werden übernommen, die Registrierung und die lokale Schnittstelle bleiben bei der direkten Übernahme ausgeschaltet.
* Der Test der Übernahme verglich die unveränderte Quelle und Simulation, den Inhalt der Sicherung, die Gerätezuordnungen, Profile, Eingänge, Favoriten, Gruppen und Bedienoptionen. In diesem Bericht stehen keine privaten Daten. Synthetische Fälle decken auch Zeitpläne, Regeln, Symbole, ungültige Zuordnungen und den sicheren Import über die Vorschau ab.
* Die lokale EXE wurde im Windows-Lesemodus gestartet. Alle sieben Bereiche, das Laden der Profile, die gesperrten Profilaktionen und „Alle auslesen“ im Diagnosefenster wurden geprüft. Der separate Leseaufruf `--check-ddc` verwendet denselben Hintergrunddienst. Er ermittelt Monitore über Windows, liest die vier Grundwerte und ergänzt geeignete gemeldete VCP-Funktionen. Die Anzahl erfolgreicher Antworten ist keine Bewertung der Plausibilität einzelner Gerätewerte.
* Die EXE wurde außerdem in einer isolierten Simulation über ihre Fenster und Bedienelemente geprüft. Dazu gehörten das Anheften der Schnellsteuerung, Abbrechen und Bestätigen beim Verwerfen, Löschen und Rückkehr zum Profilentwurf. Die lokalen Fensteraufnahmen enthalten ausschließlich simulierte Daten. Die Titelleiste war dunkel. Der vom Desktop Window Manager gezeichnete Außenrand ist in der Fensteraufnahme nicht verlässlich erkennbar.

| Bereich | Prüfstand |
| --- | --- |
| Windows-Start, DDC/CI-Lesen, Profilübernahme | Funktionsfähig im lokalen Lesetest |
| Navigation, Profilbearbeitung, Rückfragen, Infobereich | Funktionsfähig in der Vorschau |
| Eingangswechsel, Regler, Gerätefehler, Anpassung über Regeln und Zeitpläne | Nur simuliert geprüft. Keine echten Schreibbefehle |
| XML-Import, lokale API, Stream-Deck-Tasten | Mit Testdaten geprüft. Physisches Stream Deck offen |
| Installation, Deinstallation, Autostart, globale Eingabe, Hotplug und DPI-Wechsel | Offen |

Die lokale Ausgabe umfasst EXE und ZIP-Dateien. Die Freigabe zur Übernahme und zum Auslesen umfasst weder Installationen noch Schreibtests an Monitoren. Die grafische Prüfung belegt keine vollständige Pixelgleichheit für alle Farbschemata, Skalierungen und Windows-Versionen.

## Verifikation der Vorschau 0.3.0

* Windows x64, 15 Tests des Kerns und 43 Tests der Windows-Anwendung. Formatprüfung, Clippy mit Warnungen als Fehler und optimierter Build bestanden. Die acht Tests der lokalen Datenschutzprüfung schließen die Paketprüfung ein.
* Der Test mit verborgenem Win32-Fenster erzeugt echte Kindfenster, prüft die Navigation und Texte auf Deutsch und Englisch und sendet eine Regleränderung an ein simuliertes Gerät. Weitere Tests prüfen das Layout für vier Sprachen und drei Fenstergrößen, Sperren, Profilwechsel, Eingabefehler, Zuordnungen, Gruppen, Diagnosewerte, Zeitberechnung, Symbolkonturen und Bildschirmhinweise.
* Der IPC-Test verbindet einen Testclient mit einer eigenen kurzlebigen Pipe und prüft gültige und ungültige Profilanfragen. Keine Benutzerprofile und keine echten DDC-Befehle. Die Tastenlogik für Stream Deck wurde mit synthetischen Ereignissen geprüft. Die lokale Prüfung des entpackten Moduls mit dem Elgato-Prüfwerkzeug war erfolgreich. Beide ZIP-Dateien wurden zusätzlich mit der Dateiliste und den Eingabebytes abgeglichen.
* Mit der Prozessvariablen DDCFLOW_VIEWS und dem Test render_synthetic_views lassen sich die Ansichten für Deutsch im dunklen und Englisch im hellen Design neu erzeugen. Die lokal gerenderten Ansichten enthalten synthetische Daten. Verglichen wurden Übersicht, Profile, Eingänge, Steuerung, Automatisierung, Diagnose, Einstellungen, Changelog, Auswahlliste und Tray einschließlich Dialogen. Zusätzlich prüft native_controls_and_messages_on_hidden_test_window die Win32-Bedienelemente in einem verborgenen Fenster. Mit DDCFLOW_VIEWS werden die tatsächlichen Fensterabmessungen und Inhalte ausgelesen und in ein eigenes Bitmap gerendert. Der Desktop wird nicht aufgenommen. Der Vergleich ist visuell. Er deckt keine Bildschirmtreiber oder individuellen Windows-Einstellungen ab.
* Offene Prüfung an physischen Geräten betrifft DDC/CI, Adapter, Hotplug, dynamische Skalierung, globales Mausrad, Nutzbarkeit mit Hilfstechniken, Anmelden und Abmelden sowie die tatsächliche Stream-Deck-Anbindung. Das Setup und eine vollständige Übernahme abweichender JSON-Schemata sind offen. Die lokale Vorschau ist keine Freigabe für eine Veröffentlichung.

## Messung der ersten Monitorübersicht

Diese Zahlen stammen ausschließlich vom ersten Prototyp. Sie beschreiben weder die aktuelle EXE noch eine Geschwindigkeitsdifferenz zu anderen Programmen.

* Formatprüfung, 14 Rust-Tests, Clippy für alle Ziele, Release-Build und sechs Datenschutztests erfolgreich. Die Rust-Tests decken Geometrie, stabile Zuordnung, Einzelauswahl, Profile, die Warteschlange, Leseprobleme, lokalisierte Beschriftungen, Platzhalter und kollisionsfreie Positionen ab.
* Am laufenden Fenster geprüft wurden vier Geräte, Sprachwechsel in beide Richtungen mit vorgemerktem Eingang, bewusstes Umschalten, Maus und Zifferntasten, alle drei Regler, beide Profile mit Ausnahme, Einzelansicht, Mindestbreite und Mindesthöhe, Fokusverlust sowie alle drei Lesetests. Die kleine Ansicht wurde auf diesem System bis zum sichtbaren Fenstermaß von etwa 760 × 633 Pixeln verkleinert. Keine DDC-Zugriffe auf reale Hardware.
* Die Schaltfläche blendete das Fenster in den Infobereich aus. Die private Symbolnachricht und die Öffnen- und Beenden-Befehle wurden am gestarteten Messprozess direkt ausgelöst. Ein vollständiger manueller Klicktest im Windows-Infobereich bleibt offen.
* Einzelner Prozessstart der fertigen EXE bis zur ersten wartenden Nachrichtenschleife mit antwortendem Fenster nach etwa 116 ms. Messung per Stoppuhr ab Prozessstart mit WaitForInputIdle, Fensterhandle und Responding. Kein Neustart des Rechners und kein geleerter Dateicache, daher kein garantierter Kaltstart. Keine Messung des genauen Zeitpunkts der Bildausgabe.
* Nach zwei Sekunden Beruhigungszeit jeweils 20 Stichproben im Abstand von etwa 500 ms. Sichtbar im Mittel 17,77 MiB Working Set und 2,88 MiB privater zugesicherter Speicher. Ausgeblendet 20,55 MiB und 3,18 MiB. In beiden Intervallen von gut zehn Sekunden betrug die gemessene Differenz der Prozess-CPU-Zeit 0 ms innerhalb der Messauflösung. Der Tray-Test folgte auf Fensterinspektion und Hilfstechniken. Der Unterschied lässt sich dem Tray nicht isoliert zuschreiben.
* Windows 10, mehrere Grafiktreiber und verschiedene DPI-Stufen sind noch nicht praktisch geprüft.

## Datenschutz

Nur lokale Git-Konfiguration. Der Abgleich erfolgte mit der tatsächlich vom angemeldeten GitHub-Konto zugeordneten Noreply-Identität. Die Hooks prüfen den vollständigen Index über Git-Objekte, die effektiven Autor- und Committer-Werte, Signaturoptionen und die Commit-Nachricht. Keine globale Konfiguration ändern. Keine Personen- oder Gerätewerte in Meldungen aufnehmen.

`scripts/privacy.py` prüft Textmuster und lokal ermittelte Namen. Zusätzliche private Suchbegriffe können über `DDCFLOW_PRIVATE_TERMS` nur im Prozess mit senkrechtem Strich getrennt vorgegeben werden. Die Suche ist heuristisch und kann keine vollständige Anonymität garantieren. Prüfe Inhalte zusätzlich manuell. Die Prüfergebnisse enthalten nur Kategorien. Für Pakete werden ZIP-Inhalte, Textdateien und x64-EXE einschließlich UTF-16 in beiden Ausrichtungen, Debug-Verzeichnis, COFF-Symbolen und CodeView-Markierungen geprüft. Die untersuchte EXE enthält Namen von DWARF-Abschnitten als Text, aber keine entsprechenden PE-Abschnitte, Debug-Verzeichnisse oder PDB-Verweise. Für das Stream-Deck-Zusatzmodul akzeptiert der Paketprüfer nur die festgelegte Projektkennung im Autorenfeld. Die beiden PNG-Dateien und die SVG-Symbole müssen an festgelegten Pfaden bytegenau mit den generierten Grafiken übereinstimmen. Sonstige Bilder sind separat visuell zu kontrollieren. Komprimierte Installer benötigen später eigene Entpack- und Prüfverfahren.
