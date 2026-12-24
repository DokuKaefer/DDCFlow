# Entwicklungsplan für DDCFlow

## Git und Datenschutz

Aktuell gilt ausschließlich lokale Entwicklung. Das separate private GitHub-Repository bleibt leer. Kein Push, kein Tag, kein Release und keine Änderung der Sichtbarkeit. Für jede spätere Übertragung braucht es eine ausdrückliche Freigabe. Der Repositoryname kann später geändert werden.

- Nur im geprüften Projektordner arbeiten. Fremde Arbeitsverzeichnisse und deren Git-Daten bleiben unverändert. Keine Übernahme von Git-Objekten oder lokalen Berichten. Eine ausdrücklich beauftragte Übernahme von Einstellungen bleibt im privaten Konfigurationsordner der Vorschau. Vorher die Zieldaten sichern, anschließend Zuordnungen und unveränderte Quelle prüfen.
- Beiträge für Leser schreiben, die DDCFlow zum ersten Mal sehen. Kommentare erläutern den Code, seine Wirkung und seine Grenzen. Keine Projektvergleiche, historischen Versionsverweise oder privaten Entstehungsnotizen. Erforderliche Lizenz- und Urheberhinweise erhalten.
- Vor jedem Commit effektiven Autor und Committer einschließlich Umgebungsvariablen und Signaturen prüfen. Ausschließlich DokuKaefer und die bestätigte Noreply-Adresse verwenden. Keine globalen Änderungen.
- Dateien einzeln vormerken und den vollständigen Git-Index inhaltlich und mit dem lokalen Prüfer kontrollieren. Keine persönlichen Namen, Mailadressen, Benutzer- oder Rechnernamen, privaten Pfade, Zugangsdaten, echten Gerätekennungen, EDID-Datensätze, Profile, private Koordinaten, Sicherungen oder Protokolle einchecken. Ausschließlich erfundene Testdaten. Die Offline-Ortssuche enthält ausschließlich gerundete, öffentliche Ortsmittelpunkte aus GeoNames. Keine Suchanfragen, Ortswahl oder Nutzerstandorte aufnehmen. Funde nur maskiert melden.
- Pfade im Build ersetzen. EXE inklusive UTF-16, Debug-Sektionen und PDB-Verweisen sowie spätere Pakete samt entpackten Inhalten getrennt prüfen. Ausgaben und Bilder bleiben lokal. Bei unklaren Funden anhalten.
- Vor einem genehmigten Push Kontozuordnung, Zieladresse, private Sichtbarkeit und erwarteten Stand kontrollieren. Gesamte erreichbare Historie einschließlich Dateinamen, Nachrichten und Tag-Metadaten prüfen. Nur den überprüften Hauptbranch sichern.
- Eine öffentliche Veröffentlichung ist eine eigene Entscheidung. Dafür Kontosichtbarkeit, Name, rechtliche Angaben, Lizenzen und Datenschutz einzeln prüfen.

## Anwendung

Die Windows-App hat eine native Rust-Oberfläche. Anthrazit, türkise Akzente, die Seitenleiste und die räumliche Monitoranordnung gehören zum Design. Gerätedaten, Profilbearbeitung und Steuerbefehle bleiben voneinander getrennt.

1. Monitorübersicht mit Schnellwechsel, Identifikation, Eingang und drei Reglern. Die Darstellung folgt den Windows-Koordinaten und skaliert mit dem Fenster.
2. Profile, Eingänge, Steuerung, Automatisierung, Diagnose, Einstellungen und Changelog in vier Sprachen. Unbestätigte Bearbeitung und Navigation dürfen keine Gerätebefehle auslösen.
3. Tests mit virtuellen Geräten. Windows-Geräte ausschließlich nach Auswahl einlesen. Die Betriebsart darf gespeichert werden. Direkte Eingaben in der App und im Infobereich dürfen die ausgewählten Monitore steuern. Die Freigabe für Automatik und externe Änderungen gilt nur für die Sitzung. Bei Hardwareprüfungen nur lesen. Für Schreibtests ist ein gesonderter Auftrag nötig.
4. Tastatur, Infobereich, Skalen, Bildschirmhinweise, Zeitpläne, Import und Schnittstellen einzeln prüfen. Den Teststand und offene Punkte in [INTERNAL.md](INTERNAL.md) festhalten.
5. Lokale EXE und synthetische Ansichten prüfen. Vor einer Verteilung sind Geräte- und Kompatibilitätstests, Paketprüfung, Barrierefreiheit und vollständige Lizenzunterlagen erforderlich.

## Übergabe nach 0.3.10

Der lokale Anwendungsstand ist `a5e63cf`. Ziel bleibt die Übereinstimmung mit der Referenz bei Gestaltung und Bedienung. Der vollständige Abgleich steht noch aus. Die folgenden Aufgaben sind ein Vorschlag für 0.3.11. Vor Beginn den aktuellen Git-Stand und [die technischen Hinweise](INTERNAL.md#stand-und-einstiegspunkte) prüfen.

### Was erhalten bleiben soll

* Die räumliche Monitoransicht, Profile und Favoriten, Eingänge, Gruppen, Helligkeitsabgleich, Taskleistensymbole, Bildschirmanzeige, Zeitpläne und Programmregeln sind vorhanden. Gleiches gilt für die lokale API, den API-Test, das Stream-Deck-Modul, Setup und Deinstallation. Die Übernahme vorhandener Einstellungen und Profile ist abgeschlossen. Keine erneute Übernahme oder Änderung der Originaldaten ohne Auftrag.
* Beim visuellen Vergleich das native Design mit dünnem blauem Aktivrahmen, dunkler Titelleiste im dunklen Design, eigenen Menüs und Dialogen sowie den Symbolen beibehalten. Die Farbauswahl darf im Dropdown bleiben. Uhrzeitauswahl, lokale Ortssuche, Zielgruppen, Zeitplanvorschau, Monatskalender im Urlaubsmodus und Suche nach laufenden Programmen erhalten.
* Die Diagnose bietet eine Sammelaktion **Werte auslesen** und weiterhin **Code lesen** für einzelne Werte. Die früheren zwei Sammelaktionen entfallen auf Wunsch. Eingabegrenzen und sichtbare Gründe für gesperrtes Speichern beibehalten.
* Die Freigabe der Automatik bleibt von manueller Bedienung getrennt und gilt nur für die Sitzung. Die Möglichkeit zur Direktsteuerung in der App erteilt keine Erlaubnis für physische Schreibtests. Für Tests am Gerät ausschließlich `--check-ddc` oder `--read-only` verwenden. Für alle Bedien- und Schreibtests die isolierte Simulation verwenden.

### Offene Funktionen und Entscheidungen

- [ ] **Fensterzustand zuerst.** Position, normale Größe und Maximierung lokal sichern und beim Neustart wiederherstellen. Schließen in den Infobereich, Beenden über das Traymenü und Neustart aus maximierter Ansicht prüfen. Bei anderer Skalierung oder fehlendem Bildschirm das Fenster auf einer verfügbaren Arbeitsfläche sichtbar halten. Ohne gültige Daten zentriert starten.
- [ ] **Stream Deck.** Profilauswahl per Dropdown und Schaltfläche zum Aktualisieren ergänzen. Gespeicherte Zuordnung beim Aktualisieren erhalten und entfernte Profile erkennbar machen. Kurzes Drücken und Halten weiter prüfen.
- [ ] **Befehlszeile.** Die Monitorauswahl um die Seriennummer ergänzen. Nur eindeutige Treffer zulassen. Fehlende und doppelte Kennungen mit erfundenen Daten testen. Keine Kennungen in Ausgaben oder Protokolle übernehmen.
- [ ] **Portables ZIP.** Entscheiden, ob das frisch entpackte App-Archiv mit `.portable` starten soll. Erststart, vorhandene Zieldaten und schreibgeschützte Ordner getrennt prüfen. Reguläre Installation und bestehende Nutzerdaten schützen.
- [ ] **Desktopverknüpfungen.** Beim Start ohne laufende App blockiert die gesperrte Automatik den Profilaufruf. Eine verständliche Rückmeldung oder eine ausdrücklich bestätigte Einmalaktion vorsehen. Keine stillschweigende Automatikfreigabe. Die Schreibsperre muss uneingeschränkt gelten.

### Noch ausstehende Prüfungen

- [ ] Alle Seiten, Unterseiten, Dialoge, Dropdowns, Traymenüs und das Setup mit der Referenz vergleichen. Insbesondere Textpositionen bei Fokuswechsel, Mausrad, Regler, Farben, Changelog und kompakte Fenster in beiden Designs prüfen. Deutsch und Englisch durchgehen, Französisch und Spanisch auf abgeschnittene Texte prüfen.
- [ ] Die Diagnose der 0.3.10 an Windows-Monitoren nur lesend prüfen. Erste Grundwerte, anschließende Zusatzwerte, Abbruch, Einzelabfrage und Dauer bis zur ersten Anzeige und zum Abschluss getrennt beurteilen. Keine fremde Instanz beenden.
- [ ] Echte Wechsel zwischen unterschiedlich skalierten Bildschirmen, geänderte Monitoranordnung und Wiedererkennung nach dem Anstecken prüfen. Die simulierten Skalierungen von 100 bis 400 Prozent decken den physischen Wechsel nur teilweise ab.
- [ ] Anmeldung, Abmeldung, Neustart, globale Kürzel, Mausrad und Stream Deck einschließlich Mobile in einer geeigneten Testumgebung prüfen. Keine echten Anmeldeoptionen ändern oder physische Wechsel auslösen.
- [ ] Tastaturbedienung und Windows-Sprachausgabe durchgängig prüfen. Windows 10, weitere Grafiktreiber und Dockingstationen bleiben offen.

## Prüfliste für die nächste Sitzung

* Build- und Testdateien auf dem Projektlaufwerk halten. Keine Auslagerung auf das Systemlaufwerk.
* Nur synthetische Daten in Ansichten, Tests, Beispielen und Git. Seriendaten, Beschriftungen aus Nutzerprofilen und lokale Pfade dürfen auch in Commitnachrichten und Paketmetadaten nicht vorkommen.
* Für die lokale Vorschau werden die EXE, das App-Archiv, das separate Zusatzmodul und der vollständige Inhalt von Setup und Deinstaller mit dem Paketprüfer kontrolliert. Prüfsummen, lokale Bilder und Binärdateien liegen ausschließlich im ignorierten Ausgabeordner.
* Die genehmigte Geräteprüfung umfasst ausschließlich das Auslesen. Keine Kennungen oder Messwerte in Berichte, Screenshots oder Git übernehmen. Die Freigabe zum lokalen Commit umfasst weder Geräteschreibtests noch eine externe Sicherung.
* Setup-Tests ausschließlich mit getrennten Testordnern, Testverknüpfungen und einer eigenen temporären Registrierung durchführen. Keine Installation oder Änderung der echten Anmeldeoptionen auf dem Arbeitsrechner. Vor einer späteren Installation die gleichzeitige Nutzung mit anderen Programmen, Dateizuordnungen und Autostart prüfen. Vor einer Verteilung Installations- und Deinstallationswege, Sprachwahl und den vollständigen Inhalt der Pakete testen.
