# DDCFlow · Rust-Vorschau

## Unreleased

### Added

* Mit `--import-settings` übernimmst du vorhandene DDCFlow-Einstellungen, Profile, Favoriten und Monitorgruppen. Vorher sichert die Vorschau ihre eigenen Konfigurationsdateien. Die Quelle bleibt unverändert.
* Über **Windows-Monitore** in der Seitenleiste kannst du direkt aus der Simulation zum Einlesen wechseln. **Nur lesen** bringt dich zur Betriebsart.
* Während der Diagnose siehst du den Fortschritt und anschließend die Anzahl der Antworten. `--check-ddc` prüft deine Monitore ohne Änderungen.
* In den Einstellungen kannst du den Sprachordner und die Sicherungen direkt öffnen.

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

* Auf Windows 11 passt sich die Titelleiste dem Farbschema an. Der schmale Windows-Rand bleibt erhalten.
* Löschbestätigungen erscheinen im Editor. Mit **Zurück** bleiben deine Eingaben erhalten. Zugehörige Zeitpläne werden beim Löschen deaktiviert. Auch andere Rückfragen verwenden das Farbschema der App.
* Profilkarten zeigen den Desktoplink direkt unter den Eingängen und das Tastenkürzel am Namen. Der nächste Termin lässt sich direkt in der Übersicht überspringen.

* Ein Linksklick auf das Hauptsymbol öffnet das Fenster. Ein Rechtsklick öffnet die Schnellsteuerung.
* Auswahllisten, Menüsymbole und die Monitorübersicht folgen dem gewählten Farbschema. Die Listen unterstützen Tastatur und Mausrad.

### Fixed

* Die Vorschau merkt sich deine Betriebsart. Im Windows-Modus erscheinen nach dem Neustart echte Geräte und Profile. Die Steuerung startet gesperrt. Schlägt die Abfrage fehl, kannst du sie erneut versuchen.
* Bekannte Monitore starten schneller. DDCFlow fragt die aktuellen Werte beim Start und die vollständige Anschlussliste bei **Neu einlesen** ab.
* Der Lesemodus erlaubt die Diagnose auch bei einer bereits laufenden Instanz. Erfolgreich gelesene Eingänge und Reglerwerte erscheinen auch in der Übersicht.
* Das angeheftete Traymenü behält seine Einstellung nach einem Neustart.

* Die Schieberegler sind glatter gezeichnet. Die abgerundeten Ecken von Schaltflächen und Auswahlfeldern zeigen den umgebenden Hintergrund.
* Bei einem Monitorfehler kannst du den betroffenen Bildschirm, die Funktion und gegebenenfalls die Leseversuche und den Windows-Fehlercode sehen. Ein Erfolg am selben Bildschirm entfernt die Meldung.
* Ungültige Frequenz- und Versionsangaben erscheinen als Strich. Die Diagnose berücksichtigt die Einheiten und das Zahlenformat der gewählten Sprache.
