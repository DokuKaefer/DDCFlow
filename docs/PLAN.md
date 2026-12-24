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

## Prüfliste für die nächste Sitzung

* Nur synthetische Daten in Ansichten, Tests, Beispielen und Git. Seriendaten, Beschriftungen aus Nutzerprofilen und lokale Pfade dürfen auch in Commitnachrichten und Paketmetadaten nicht vorkommen.
* Für die lokale Vorschau werden die EXE, das App-Archiv, das separate Zusatzmodul und der vollständige Inhalt von Setup und Deinstaller mit dem Paketprüfer kontrolliert. Prüfsummen, lokale Bilder und Binärdateien liegen ausschließlich im ignorierten Ausgabeordner.
* Die genehmigte Geräteprüfung umfasst ausschließlich das Auslesen. Keine Kennungen oder Messwerte in Berichte, Screenshots oder Git übernehmen. Die Freigabe zum lokalen Commit umfasst weder Geräteschreibtests noch eine externe Sicherung.
* Setup-Tests ausschließlich mit getrennten Testordnern, Testverknüpfungen und einer eigenen temporären Registrierung durchführen. Keine Installation oder Änderung der echten Anmeldeoptionen auf dem Arbeitsrechner. Vor einer späteren Installation die gleichzeitige Nutzung mit anderen Programmen, Dateizuordnungen und Autostart prüfen. Vor einer Verteilung Installations- und Deinstallationswege, Sprachwahl und den vollständigen Inhalt der Pakete testen.
