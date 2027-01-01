# Beiträge zu DDCFlow

## Grenzen

Dieses Projekt hat eine eigene lokale Historie. Arbeite im geprüften Projektordner. Andere Projekte sind nur mögliche Lesereferenzen. Kopiere weder Git-Objekte noch lokale Daten, Einstellungen oder Entwicklungsberichte in das Repository. Für eine ausdrücklich beauftragte lokale Übernahme die Quelle nur lesen und die getrennten Zieldaten vorab sichern. Das GitHub-Repository ist öffentlich. Für freigegebene Versionen gilt der Release-Ablauf in [docs/PLAN.md](docs/PLAN.md#releases). Lokale Zwischenstände bleiben lokal, sofern kein Upload beauftragt ist.

## Produkt und Quelltext

* DDCFlow startet ohne Auswahl in der Simulation. Nach der Wahl von Windows-Monitoren ist die direkte Bedienung im normalen Start verfügbar. Bei Hardware-Lesetests ausschließlich mit `--read-only` oder `--check-ddc` starten. Schreibtests an Geräten brauchen einen gesonderten Auftrag. Tests ausschließlich mit erfundenen Geräten durchführen, solange keine Hardwaretests ausdrücklich beauftragt sind. Gerätezugriff, globale Kürzel, Autostart und lokale Schnittstelle nur nach bewusster Auswahl im Programm. Keine fremden Instanzen beenden.
* Halte den Kern in Rust unabhängig von der Fensterbibliothek und frei von unsicherem Code. Die Oberfläche sendet Änderungen nur nach einer bewussten Bedienhandlung. Navigation, Anzeige und Sprachwechsel bleiben ohne Schreibzugriff. Langsame Arbeit gehört in die Warteschlange.
* Neue Texte samt Beschriftungen für Hilfstechniken in allen Dateien unter `language/` ergänzen. Platzhalter und Schlüssel synchron halten. Bedienelemente per Tastatur und in beiden Sprachen kontrollieren.
* Jede sichtbare Änderung unter Unreleased in `CHANGELOG.md` erklären. Pflege Bedienhinweise in `README.md`. Technik, Messungen und Teststand gehören in `docs/INTERNAL.md`. Für Bildschirmfotos ausschließlich erfundene Daten verwenden.

## Commit-Nachrichten

Schreibe den Titel und die optionale Beschreibung jedes neuen Commits auf Englisch. Bestehende Commit-Nachrichten bleiben unverändert.

## Lokale Prüfung

* In einer Windows-x64-Umgebung mit Rust und Python 3 `./scripts/build.ps1` ausführen. Kern separat mit `cargo test --locked --release --lib` prüfen. Änderungen an Abhängigkeiten anhand des Lockfiles auf Lizenz und nötige Hinweise prüfen. Mit dem Python-3-Launcher und scripts/package.py die zwei lokalen ZIP-Dateien bauen. Für das optionale Stream-Deck-Modul zusätzlich das entpackte Verzeichnis validieren.
* Vor dem ersten Commit die Noreply-Adresse anhand einer bestätigten GitHub-Zuordnung für DokuKaefer verifizieren. Sie nur lokal setzen und den SHA-256-Wert der bestätigten Adresse unter `privacy.confirmedEmailHash` lokal hinterlegen. Beide Git-Signaturoptionen lokal deaktivieren. Bei unklarer Zuordnung ohne Commit weiterarbeiten.
* Lokale Hooks für dieses Projekt unter `.githooks` aktivieren. Vorher vorhandene Hooks prüfen. Den vollständigen Index vor jedem Commit mit `py -3 scripts/privacy.py --staged` sowie inhaltlich prüfen. Keine Prüfsperre umgehen. Treffer nur maskiert melden. Keine privaten Daten an Prüfdienste senden.
* Vor einer späteren Freigabe zusätzlich `--history` und `--package` mit sämtlichen fertigen Dateien ausführen. Auch entpackte Installationsinhalte, Tags, Lizenztexte und Bilder separat prüfen. Bei Auffälligkeiten anhalten und korrigieren. Prüfdaten, Rechnerpfade, lokale Profile, Protokolle, EXE, ZIP und Debug-Dateien gehören nicht in Git.

## Releases

* Zu jeder neuen freigegebenen Version gehören ein annotierter Tag `v<Version>`, ein regulärer GitHub-Release mit Changelog und geprüften Downloads sowie der Status **Latest** für die neueste Version. Vorabversionen nur auf ausdrücklichen Wunsch erstellen.
* In beiden READMEs die Versionsnummer, die direkten Downloads und den Link [Release](https://github.com/DokuKaefer/DDCFlow/releases/latest) aktuell halten. In den Release-Notizen und beiden READMEs die Testgrenzen, den Signaturstatus und die Quellen samt Lizenzhinweisen bei den Downloads angeben. Die Datenschutzprüfungen vor dem Push und die Kontrolle des Releases auf GitHub gehören zum Versionsauftrag.
