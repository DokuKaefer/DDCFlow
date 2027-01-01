# Entwicklungsplan für DDCFlow

## Git und Datenschutz

Das GitHub-Repository **DDCFlow** ist öffentlich. Für freigegebene Versionen gilt der [Release-Ablauf](#releases). Die lokale Lesereferenz bleibt unverändert. Zwischenstände nur auf ausdrücklichen Auftrag übertragen.

- Nur im geprüften Projektordner arbeiten. Fremde Arbeitsverzeichnisse und deren Git-Daten bleiben unverändert. Keine Übernahme von Git-Objekten oder lokalen Berichten. Eine ausdrücklich beauftragte Übernahme von Einstellungen bleibt im privaten Konfigurationsordner der Vorschau. Vorher die Zieldaten sichern, anschließend Zuordnungen und unveränderte Quelle prüfen.
- Beiträge für Leser schreiben, die DDCFlow zum ersten Mal sehen. Kommentare erläutern den Code, seine Wirkung und seine Grenzen. Keine Projektvergleiche, historischen Versionsverweise oder privaten Entstehungsnotizen. Erforderliche Lizenz- und Urheberhinweise erhalten.
- Titel und Beschreibung neuer Commits auf Englisch verfassen. Bestehende Commit-Nachrichten beibehalten.
- Vor jedem Commit effektiven Autor und Committer einschließlich Umgebungsvariablen und Signaturen prüfen. Ausschließlich DokuKaefer und die bestätigte Noreply-Adresse verwenden. Keine globalen Änderungen.
- Dateien einzeln vormerken und den vollständigen Git-Index inhaltlich und mit dem lokalen Prüfer kontrollieren. Keine persönlichen Namen, Mailadressen, Benutzer- oder Rechnernamen, privaten Pfade, Zugangsdaten, echten Gerätekennungen, EDID-Datensätze, Profile, private Koordinaten, Sicherungen oder Protokolle einchecken. Ausschließlich erfundene Testdaten. Die Offline-Ortssuche enthält ausschließlich gerundete, öffentliche Ortsmittelpunkte aus GeoNames. Keine Suchanfragen, Ortswahl oder Nutzerstandorte aufnehmen. Funde nur maskiert melden.
- Pfade im Build ersetzen. EXE inklusive UTF-16, Debug-Sektionen und PDB-Verweisen sowie spätere Pakete samt entpackten Inhalten getrennt prüfen. Buildausgaben und Aufnahmen des Desktops bleiben lokal. Für die READMEs ausschließlich geprüfte Vektorgrafiken oder direkt vom Simulator erzeugte PNGs verwenden. Vor der Aufnahme in Git alle Sprach- und Farbvarianten auf Inhalte und Metadaten kontrollieren. Die Freigabe je Dateiname und Prüfsumme ist in [INTERNAL.md](INTERNAL.md#bilder-für-die-readmes) beschrieben. Bei unklaren Funden anhalten.
- Vor einem genehmigten Push Kontozuordnung, Zieladresse, öffentliche Sichtbarkeit und erwarteten Stand kontrollieren. Gesamte erreichbare Historie einschließlich Dateinamen, Nachrichten und Tag-Metadaten prüfen. Nur den überprüften Hauptbranch und den zum Versionsauftrag gehörenden Tag übertragen.
- Für jede freigegebene Version die Lizenzhinweise und den Zugang zu den passenden Quellen prüfen. Testgrenzen und Signaturstatus direkt bei den Downloads angeben.

## Releases

1. Zu jeder neuen freigegebenen Version den Changelog für Anwender abschließen und die Änderungen in `docs/RELEASE-<Version>.md` zusammenfassen. In beiden READMEs den Link `/releases/latest` mit der aktuellen Versionsnummer beschriften und die direkten Downloadlinks abgleichen.
2. Setup, EXE, App-ZIP, Stream-Deck-ZIP und SHA-256-Datei prüfen. Nach den lokalen Datenschutzprüfungen den Versionscommit und den annotierten Tag `v<Version>` gemeinsam ins öffentliche Repository übertragen.
3. Den Release zum Tag mit den geprüften Dateien und den Release-Notizen anlegen. Die neueste Version regulär als **Latest** kennzeichnen. Nur auf ausdrücklichen Wunsch einen Pre-Release erstellen. Ein Pre-Release ersetzt den letzten regulären Release nicht.
4. Öffentliche Sichtbarkeit, Zielcommit, Release-Text, Dateinamen und SHA-256-Werte auf GitHub kontrollieren. Für die neueste reguläre Version zusätzlich prüfen, dass `/releases/latest` auf ihren Tag verweist. Bei reinen Textkorrekturen den bestehenden Release bearbeiten und Tag sowie Downloads beibehalten.

## Anwendung

Die Windows-App hat eine native Rust-Oberfläche. Anthrazit, türkise Akzente, die Seitenleiste und die räumliche Monitoranordnung gehören zum Design. Gerätedaten, Profilbearbeitung und Steuerbefehle bleiben voneinander getrennt.

1. Monitorübersicht mit Schnellwechsel, Identifikation, Eingang und drei Reglern. Die Darstellung folgt den Windows-Koordinaten und skaliert mit dem Fenster.
2. Profile, Eingänge, Steuerung, Automatisierung, Diagnose, Einstellungen und Changelog in vier Sprachen. Unbestätigte Bearbeitung und Navigation dürfen keine Gerätebefehle auslösen.
3. Tests mit virtuellen Geräten. Windows-Geräte ausschließlich nach Auswahl einlesen. Die Betriebsart darf gespeichert werden. Direkte Eingaben in der App und im Infobereich dürfen die ausgewählten Monitore steuern. Die Freigabe für Automatik und externe Änderungen gilt nur für die Sitzung. Bei Hardwareprüfungen nur lesen. Für Schreibtests ist ein gesonderter Auftrag nötig.
4. Tastatur, Infobereich, Skalen, Bildschirmhinweise, Zeitpläne, Import und Schnittstellen einzeln prüfen. Den Teststand und offene Punkte in [INTERNAL.md](INTERNAL.md) festhalten.
5. Lokale EXE und synthetische Ansichten prüfen. Vor einer Verteilung Pakete und Lizenzunterlagen prüfen. Den Stand der Geräte-, Kompatibilitäts- und Barrierefreiheitstests dokumentieren. Für 0.5.2 sind die [Ergebnisse und Testgrenzen](INTERNAL.md#verifikation-von-052) dokumentiert.

## Übergabe zu DDCFlow 0.5.2

DDCFlow übernimmt die Windows-Anzeigesprache, wenn für die aktuelle Betriebsart keine Sprache gespeichert ist. Die Bestätigung beim ersten Klick wurde für 0.3.15 im Modus Windows-Monitore bestätigt. Die Umbenennung auf DDCFlow betrifft den Produktnamen und das Setup. Die internen Kennungen bleiben für Updates und bestehende Daten erhalten. Prüfergebnisse stehen in [INTERNAL.md](INTERNAL.md#stand-und-einstiegspunkte).

**Vorgeschlagener nächster Arbeitsschritt nach 0.5.2** ist die Profilauswahl im Stream-Deck-Modul. Danach folgen die eindeutige Monitorauswahl, die Entscheidung zur portablen Speicherung und der Aufruf von Desktopverknüpfungen bei geschlossener App. Diese Reihenfolge ist ein Vorschlag. Die offenen Prüfpunkte bleiben separat bestehen.

### Was erhalten bleiben soll

* Die räumliche Monitoransicht, Profile und Favoriten, Eingänge, Gruppen, Helligkeitsabgleich, Taskleistensymbole, Bildschirmanzeige, Zeitpläne und Programmregeln sind vorhanden. Gleiches gilt für die lokale API, den API-Test, das Stream-Deck-Modul, Setup und Deinstallation. Die Übernahme vorhandener Einstellungen und Profile ist abgeschlossen. Keine erneute Übernahme oder Änderung der Originaldaten ohne Auftrag.
* Beim visuellen Vergleich das native Design mit dünnem blauem Aktivrahmen, dunkler Titelleiste im dunklen Design, eigenen Menüs und Dialogen sowie den Symbolen beibehalten. Die Farbauswahl darf im Dropdown bleiben. Uhrzeitauswahl, lokale Ortssuche, Zielgruppen, Zeitplanvorschau, Monatskalender im Urlaubsmodus und Suche nach laufenden Programmen erhalten.
* Die Diagnose bietet eine Sammelaktion **Werte auslesen** und weiterhin **Code lesen** für einzelne Werte. Die früheren zwei Sammelaktionen entfallen auf Wunsch. Eingabegrenzen und sichtbare Gründe für gesperrtes Speichern beibehalten.
* Die Freigabe der Automatik bleibt von manueller Bedienung getrennt und gilt nur für die Sitzung. Die Möglichkeit zur Direktsteuerung in der App erteilt keine Erlaubnis für physische Schreibtests. Für Tests am Gerät ausschließlich `--check-ddc` oder `--read-only` verwenden. Für alle Bedien- und Schreibtests die isolierte Simulation verwenden.

### Offene Funktionen und Entscheidungen

- [x] **Fensterzustand.** Die Vorschau 0.3.11 stellt Position, normale Größe und Maximierung beim Neustart wieder her. [Prüfstand für Infobereich, Skalierung und fehlende Bildschirme](INTERNAL.md#verifikation-der-vorschau-0311).
- [x] **Werteverlauf.** 100 Änderungen, Gruppierung nach 1,5 Sekunden Mausradpause, Uhrsymbol pro Monitor und bestätigte Wiederherstellung. [Rückmeldung zum ersten Klick](INTERNAL.md#verifikation-der-vorschau-0315).
- [x] **Energiesteuerung.** Freigaben pro Monitor, Einzelbefehle und Statusabfrage im Hauptfenster und auf der Befehlszeile. [Grenzen und Prüfung](INTERNAL.md#verifikation-von-044). Sammelbefehle, Umschalten, Zeitpläne und die Energieanbindung an Stream Deck bleiben zurückgestellt.
- [x] **Scrollen und Speichern.** Zeitbasierte Mausradbewegung mit Windows-Animationsvorgabe, wiederverwendete Ansicht und Hintergrundspeicherung für Schalter. [Messwerte und Grenzen](INTERNAL.md#verifikation-von-045).
- [x] **Speicherorte.** Einstellungen und Profile beim Wechsel auf `Settings.json` automatisch sichern und übernehmen. [Prüfung der Migration](INTERNAL.md#verifikation-von-046).
- [x] **Autostart.** Windows-Freigabe beim Anzeigen und Einschalten des eigenen Autostarteintrags berücksichtigen. [Prüfung des Autostarts](INTERNAL.md#verifikation-von-047).
- [x] **Monitorprofile.** Eingänge und optionale Werte je Monitor, getrennte Entwürfe, Übernahme der verfügbaren Werte, gemeinsame Zielprüfung und Rückmeldungen. [Prüfung der Profile](INTERNAL.md#verifikation-von-050). [Monitorzeilen und Prozentfelder](INTERNAL.md#verifikation-von-051).
- [ ] **Stream Deck.** Profilauswahl per Dropdown und Schaltfläche zum Aktualisieren ergänzen. Gespeicherte Zuordnung beim Aktualisieren erhalten und entfernte Profile erkennbar machen. Kurzes Drücken und Halten weiter prüfen.
- [ ] **Befehlszeile.** Die Monitorauswahl um die Seriennummer ergänzen. Nur eindeutige Treffer zulassen. Fehlende und doppelte Kennungen mit erfundenen Daten testen. Keine Kennungen in Ausgaben oder Protokolle übernehmen.
- [ ] **Portables ZIP.** Entscheiden, ob das frisch entpackte App-Archiv mit `.portable` starten soll. Erststart, vorhandene Zieldaten und schreibgeschützte Ordner getrennt prüfen. Reguläre Installation und bestehende Nutzerdaten schützen.
- [ ] **Desktopverknüpfungen.** Beim Start ohne laufende App blockiert die gesperrte Automatik den Profilaufruf. Eine verständliche Rückmeldung oder eine ausdrücklich bestätigte Einmalaktion vorsehen. Keine stillschweigende Automatikfreigabe. Die Schreibsperre muss uneingeschränkt gelten.

### Update-Suche

- [x] **Stufe 1 in 0.4.1.** Manuelle Suche und ausdrücklich bestätigte, standardmäßig ausgeschaltete Intervallprüfung beim öffentlichen GitHub-Projekt. Versionsvergleich und übersprungene Version bleiben lokal. Nur Klartext, Hinweise am Changelog und im Infobereich und eine bewusst geöffnete Release-Seite. [Umsetzung und Prüfgrenzen](INTERNAL.md#update-suche-in-041). Seit 0.4.2 erscheint die [Rückfrage im Hauptfenster](INTERNAL.md#bestätigung-der-automatischen-update-suche-in-042). In 0.4.3 kommen die [gegliederte Vorschau und der Direktlink](INTERNAL.md#darstellung-der-update-hinweise-in-043) hinzu.
- [ ] **Stufe 2 zurückgestellt.** Integrierten Download und Installation erst mit unabhängig signierten Update-Metadaten vorsehen. Separaten geschützten Schlüssel außerhalb von GitHub, eingebauten Vertrauensanker, Prüfsummen, Schutz vor Rückstufung sowie veralteten Metadaten, Schlüsselwechsel und sichere Fehlerbehandlung planen. TUF prüfen. Bei einem übernommenen GitHub-Konto reichen HTTPS und SHA-256 vom selben Release allein nicht. Windows-Codesignierung und SignPath separat behandeln. Erst nach Bestätigung installieren. Setup und portable Variante, Erhalt von Einstellungen und Profilen und Wiederherstellung nach fehlgeschlagenem Update berücksichtigen. [Offene Sicherheitsfragen](INTERNAL.md#stufe-2-bleibt-zurückgestellt).

### Später prüfen

- [ ] **Codesignierung mit der SignPath Foundation.** Sobald öffentliche Rückmeldungen und die bisherige Projektpflege eine Einschätzung erlauben, die Aufnahmebedingungen für die kostenlose Signierung von App und Setup erneut prüfen. Antrag und Umstellung des Release-Ablaufs bleiben zurückgestellt. [Voraussetzungen und technische Schritte](INTERNAL.md#codesignierung-mit-der-signpath-foundation).

### Noch ausstehende Prüfungen

- [ ] Alle Seiten, Unterseiten, Dialoge, Dropdowns, Traymenüs und das Setup mit der Referenz vergleichen. Insbesondere Textpositionen bei Fokuswechsel, Mausrad, Regler, Farben, Changelog und kompakte Fenster in beiden Designs prüfen. Deutsch und Englisch durchgehen, Französisch und Spanisch auf abgeschnittene Texte prüfen.
- [ ] Die Diagnose der 0.3.10 an Windows-Monitoren nur lesend prüfen. Erste Grundwerte, anschließende Zusatzwerte, Abbruch, Einzelabfrage und Dauer bis zur ersten Anzeige und zum Abschluss getrennt beurteilen. Keine fremde Instanz beenden.
- [ ] Echte Wechsel zwischen unterschiedlich skalierten Bildschirmen, geänderte Monitoranordnung und Wiedererkennung nach dem Anstecken prüfen. Die simulierten Skalierungen von 100 bis 400 Prozent decken den physischen Wechsel nur teilweise ab.
- [ ] Anmeldung, Abmeldung, Neustart, globale Kürzel, Mausrad und Stream Deck einschließlich Mobile in einer geeigneten Testumgebung prüfen. Keine echten Anmeldeoptionen ändern oder physische Wechsel auslösen.
- [ ] Tastaturbedienung und Windows-Sprachausgabe durchgängig prüfen. Windows 10, weitere Grafiktreiber und Dockingstationen bleiben offen.

## Prüfliste für die nächste Sitzung

* Build- und Testdateien auf dem Projektlaufwerk halten. Keine Auslagerung auf das Systemlaufwerk.
* Nur synthetische Daten in Ansichten, Tests, Beispielen und Git. Seriendaten, Beschriftungen aus Nutzerprofilen und lokale Pfade dürfen auch in Commitnachrichten und Paketmetadaten nicht vorkommen.
* Für die lokale Vorschau werden die EXE, das App-Archiv, das separate Zusatzmodul und der vollständige Inhalt von Setup und Deinstaller mit dem Paketprüfer kontrolliert. Prüfsummen der Pakete, Testansichten und Programmdateien bleiben im ignorierten Ausgabeordner. Die geprüften README-Bilder liegen separat im Dokumentationsordner.
* Die genehmigte Geräteprüfung umfasst ausschließlich das Auslesen. Keine Kennungen oder Messwerte in Berichte, Screenshots oder Git übernehmen. Die Freigabe zum lokalen Commit umfasst weder Geräteschreibtests noch eine externe Sicherung.
* Setup-Tests ausschließlich mit getrennten Testordnern, Testverknüpfungen und einer eigenen temporären Registrierung durchführen. Keine Installation oder Änderung der echten Anmeldeoptionen auf dem Arbeitsrechner. Vor einer späteren Installation die gleichzeitige Nutzung mit anderen Programmen, Dateizuordnungen und Autostart prüfen. Vor einer Verteilung Installations- und Deinstallationswege, Sprachwahl und den vollständigen Inhalt der Pakete testen.
