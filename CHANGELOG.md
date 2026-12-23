# DDCFlow · Rust-Vorschau

## Unreleased

### Added

* Unter **Einstellungen → Betriebsart** kannst du Windows-Monitore zunächst nur einlesen und die Steuerung für die laufende Sitzung freigeben.
* Die Diagnose bietet eine Schnellprüfung, eine abbrechbare Abfrage gemeldeter Funktionen, Einzelabfragen und einen kopierbaren Bericht ohne Seriennummern und Gerätekennungen.
* Du kannst Profile aus gemeinsamen Anschlüssen vorschlagen lassen, selbst bearbeiten, als Favoriten markieren und über Tastenkürzel oder Desktoplinks aufrufen.
* Eigene Monitor- und Eingangsnamen sowie manuell ergänzte Anschlüsse lassen sich speichern. Simulation und Windows-Monitore haben getrennte Einstellungen.
* Die Schnellsteuerung im Infobereich enthält Monitorwahl, Regler, Eingänge, Favoriten und den nächsten Termin. Du kannst sie anheften und zusätzliche Zahlensymbole einrichten.
* Für Mausrad und Mittelklick kannst du Aktionen, Ziele, Tastenkombinationen und Schrittweiten wählen. Bei Änderungen erscheint auf Wunsch ein kurzer Bildschirmhinweis.
* Du kannst Monitorgruppen in der Windows-Anordnung zusammenstellen und die Helligkeit mit einem Quellmonitor abgleichen.
* Zeitpläne, Sonnenzeiten, Übergänge, Programmregeln, Pausen und ein lokaler Verlauf stehen unter **Automatisierung** bereit.
* Beim Import von ClickMonitorDDC-Eingangswechseln kannst du Einträge auswählen, umbenennen und Monitore zuordnen.
* Du kannst Einstellungen als JSON sichern, vor der Wiederherstellung die Zuordnung prüfen und auf portable Speicherung umstellen.
* Vier Sprachen, eigene Übersetzungen, helle und dunkle Darstellung sowie ein durchsuchbares Changelog stehen bereit.
* Die lokale API hat ein eigenes Testfenster. Über das optionale Stream-Deck-Modul kannst du Profile auswählen und anfordern.

### Changed

* Ein Linksklick auf das Hauptsymbol öffnet das Fenster. Ein Rechtsklick öffnet die Schnellsteuerung.
* Auswahllisten, Menüsymbole und die Monitorübersicht folgen dem gewählten Farbschema. Die Listen unterstützen Tastatur und Mausrad.

### Fixed

* Die Schieberegler sind glatter gezeichnet. Die abgerundeten Ecken von Schaltflächen und Auswahlfeldern zeigen den umgebenden Hintergrund.
* Bei einem Monitorfehler kannst du den betroffenen Bildschirm, die Funktion und gegebenenfalls die Leseversuche und den Windows-Fehlercode sehen. Ein Erfolg am selben Bildschirm entfernt die Meldung.
* Ungültige Frequenz- und Versionsangaben erscheinen als Strich. Die Diagnose berücksichtigt die Einheiten und das Zahlenformat der gewählten Sprache.
