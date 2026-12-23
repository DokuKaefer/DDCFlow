# Beiträge zur DDCFlow-Vorschau

## Grenzen

Dieses Projekt hat eine eigene lokale Historie. Arbeite im geprüften Projektordner. Andere Projekte sind nur mögliche Lesereferenzen. Kopiere weder Git-Objekte noch lokale Daten, Einstellungen oder Entwicklungsberichte. Keine automatische Veröffentlichung, kein Remote und kein Push ohne gesonderten Auftrag.

## Produkt und Quelltext

* Im aktuellen Stand ist nur der Simulator zulässig. Keine echten Geräte ansprechen, keine fremden Instanzen beenden und keine globalen Tastenkürzel oder Autostarts einrichten.
* Halte den Kern in Rust unabhängig von der Fensterbibliothek und frei von unsicherem Code. Die Oberfläche sendet Änderungen nur nach einer bewussten Bedienhandlung. Navigation, Anzeige und Sprachwechsel bleiben ohne Schreibzugriff. Langsame Arbeit gehört in die Warteschlange.
* Neue Texte samt Beschriftungen für Hilfstechniken in allen Dateien unter `language/` ergänzen. Platzhalter und Schlüssel synchron halten. Bedienelemente per Tastatur und in beiden Sprachen kontrollieren.
* Jede sichtbare Änderung unter Unreleased in `CHANGELOG.md` erklären. Pflege Bedienhinweise in `README.md`. Technik, Messungen und Teststand gehören in `docs/INTERNAL.md`. Für Bildschirmfotos ausschließlich erfundene Daten verwenden.

## Lokale Prüfung

* In einer Windows-x64-Umgebung mit Rust und Python 3 `./scripts/build.ps1` ausführen. Kern separat mit `cargo test --locked --release --lib` prüfen. Änderungen an Abhängigkeiten anhand des Lockfiles auf Lizenz und nötige Hinweise prüfen.
* Vor dem ersten Commit die Noreply-Adresse anhand einer bestätigten GitHub-Zuordnung für DokuKaefer verifizieren. Sie nur lokal setzen und den SHA-256-Wert der bestätigten Adresse unter `privacy.confirmedEmailHash` lokal hinterlegen. Beide Git-Signaturoptionen lokal deaktivieren. Bei unklarer Zuordnung ohne Commit weiterarbeiten.
* Lokale Hooks für dieses Projekt unter `.githooks` aktivieren. Vorher vorhandene Hooks prüfen. Den vollständigen Index vor jedem Commit mit `py -3 scripts/privacy.py --staged` sowie inhaltlich prüfen. Keine Prüfsperre umgehen. Treffer nur maskiert melden. Keine privaten Daten an Prüfdienste senden.
* Vor einer späteren Freigabe zusätzlich `--history` und `--package` mit sämtlichen fertigen Dateien ausführen. Auch entpackte Installationsinhalte, Tags, Lizenztexte und Bilder separat prüfen. Bei Auffälligkeiten anhalten und korrigieren. Prüfdaten, Rechnerpfade, lokale Profile, Protokolle, EXE, ZIP und Debug-Dateien gehören nicht in Git.
