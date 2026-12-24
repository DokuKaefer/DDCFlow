# DDCFlow · Rust-Vorschau

## Unreleased

### Added

* Unter **Neuer Zeitplan** wählst du Stunden und Minuten, Wochentage oder einen einzelnen Termin. Lege ein Profil oder einzelne Monitorwerte mit Übergang fest.
* Für Sonnenzeiten kannst du eine Stadt offline suchen oder eigene Koordinaten eingeben.
* Die Vorschau zeigt den nächsten Termin, das Ziel und die Änderungen. Sie warnt bei fehlenden Werten und Überschneidungen. Die Zielliste trennt Gruppen von einzelnen Monitoren.
* Mit `--read-only` startest du die Windows-Monitore für die gesamte Sitzung im Lesemodus.

* Die vier Grundwerte der Diagnose lassen sich direkt aus der Tabelle abrufen. Mit der Eingabetaste liest du einen eingegebenen Code aus.
* Beim Wechsel des Monitors in der geöffneten Diagnose bleiben die bisherigen Ergebnisse je Bildschirm verfügbar.
* Unter **Diagnose** siehst du beim Eingeben eines VCP-Codes die zugehörige Funktion. Bei gesperrten Codes bleibt **Auslesen** deaktiviert.

* Das Setup für Windows x64 installiert DDCFlow Rust mit eigenem Startmenüeintrag. Du kannst einen Ordner wählen, eine Desktopverknüpfung und den Autostart einrichten, die Installation reparieren oder verschieben. Bei der Deinstallation bleiben deine Daten erhalten.
* Unter **Eingänge** bearbeitest du die Monitore nebeneinander. Du kannst Änderungen je Karte speichern oder verwerfen und die Seriennummer auf Wunsch einblenden.
* Nicht verbundene Monitore kannst du im Profil erkennen und ihre Zuordnung einzeln entfernen.
* Beim Wechsel des Speicherorts kannst du eine vorhandene Konfiguration am Ziel laden oder die aktuellen Einstellungen mit vorheriger Sicherung übertragen.

* Mit `--import-settings` übernimmst du vorhandene DDCFlow-Einstellungen, Profile, Favoriten und Monitorgruppen. Vorher sichert die Vorschau ihre eigenen Konfigurationsdateien. Die Quelle bleibt unverändert.
* Über **Windows-Monitore** in der Seitenleiste kannst du direkt aus der Simulation zum Einlesen wechseln. **Nur lesen** bringt dich zur Betriebsart.
* Während der Diagnose siehst du den Fortschritt und anschließend die Anzahl der Antworten. `--check-ddc` prüft deine Monitore ohne Änderungen.
* In den Einstellungen kannst du den Sprachordner und die Sicherungen direkt öffnen.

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

* Direkt nach dem normalen Start im Windows-Modus kannst du Regler, Eingänge und Profile bedienen. Unter **Einstellungen → Betriebsart** kannst du auf **Nur lesen** umschalten oder die Automatik für die Sitzung freigeben.
* **Was ist neu?** hebt die installierte Version hervor und zeigt die Änderungen als Zeitleiste mit Datum und aufklappbaren Abschnitten.
* Mit **Strg+F** suchst du in den Änderungen. Die Treffer sind markiert. **Esc** stellt die vorherige Ansicht wieder her.
* Die Farbwahl für Taskleistensymbole zeigt Farbmuster und kennzeichnet die aktuelle Auswahl.

* In schmalen Fenstern stehen die Regler unter der Eingangsauswahl. Die Aktionen für Profile und Zeitpläne sowie die Einstellungen der Mausradschritte bekommen bei Bedarf mehr Platz.
* Die Diagnose erklärt vor der ersten Abfrage die Leseoptionen. Messkarten erscheinen, sobald die ausführliche Abfrage läuft oder entsprechende Messwerte vorliegen.
* Ein Klick auf den Regler wählt den Wert direkt. Beim Ziehen folgt die Zahlenanzeige dem Griff, beim Loslassen wird der Wert übernommen.
* Zahlen im Infobereich sind geglättet und erhalten passend zur gewählten Schriftfarbe einen hellen oder dunklen Hintergrund. Die Vorschau zeigt dasselbe Symbol.
* Setup und Deinstallation berücksichtigen die beim Start eingestellte Windows-Skalierung.

* Das aktive Fenster hat unter Windows 11 einen dünnen blauen Rand und eine zum Farbschema passende Titelleiste. Die EXE zeigt im Explorer das App-Symbol und die Version.
* Pfeile in Profilkarten verbinden Monitor und Eingang. Der Profileditor zeigt die Aktion zum Entfernen eines Kürzels nur bei einer Belegung.
* In den Einstellungen findest du die Sicherung direkt unter der Speicherverwaltung. Die Schnellsteuerung und die Reiter der Automatisierung haben angepasste Abstände und Symbole.
* Bei einer geänderten Monitoranordnung liest DDCFlow die Geräte nach Abschluss der Bearbeitung neu ein. Die Steuerung muss anschließend erneut freigegeben werden.

* Auf Windows 11 passt sich die Titelleiste dem Farbschema an. Der schmale Windows-Rand bleibt erhalten.
* Löschbestätigungen erscheinen im Editor. Mit **Zurück** bleiben deine Eingaben erhalten. Zugehörige Zeitpläne werden beim Löschen deaktiviert. Auch andere Rückfragen verwenden das Farbschema der App.
* Profilkarten zeigen den Desktoplink direkt unter den Eingängen und das Tastenkürzel am Namen. Der nächste Termin lässt sich direkt in der Übersicht überspringen.

* Ein Linksklick auf das Hauptsymbol öffnet das Fenster. Ein Rechtsklick öffnet die Schnellsteuerung.
* Auswahllisten, Menüsymbole und die Monitorübersicht folgen dem gewählten Farbschema. Die Listen unterstützen Tastatur und Mausrad.

### Fixed

* Das Mausrad funktioniert über der ganzen Reglerzeile, auch wenn ein anderes Feld den Fokus hat. Beim Monitorwechsel beginnen feine Scrollbewegungen wieder bei null.
* Beim Anzeigen der Seriennummer oder Öffnen einer Auswahlliste behalten die Eingabefelder ihre Textposition.
* Zeitpläne für Monitorwerte überspringen fehlende Funktionen, sodass verfügbare Werte weiter angepasst werden. Eingangsprofile erfordern weiterhin alle zugewiesenen Geräte.
* Die Vorschau und die Ausführung berücksichtigen dieselbe Windows-Ortszeit. Die Konfliktprüfung erkennt auch Übergänge über Mitternacht.

* Beim Wechsel der Anzeigeskalierung bleiben Schriften, Symbole und Fensterinhalte aufeinander abgestimmt. Auch auf kleinen Arbeitsflächen bleiben die Bedienelemente erreichbar.
* Auswahlmenüs, Rückfragen und die angeheftete Schnellsteuerung berücksichtigen die verfügbare Fläche am Bildschirmrand. Die anklickbaren Zeilen stimmen auch bei Zwischengrößen mit der Anzeige überein.

* Bei mehreren Bildschirmen wird zunächst der Windows-Hauptmonitor ausgewählt.
* Autostart-Einträge einer anderen Programmkopie bleiben beim Ändern der Einstellungen erhalten.
* Beim Start im Infobereich bleibt der Hinweis auf die neue Version bis zum Öffnen des Fensters erhalten.
* Bereits belegte Stream-Deck-Tasten zeigen beim erneuten Einblenden wieder den Profilnamen, wenn die lokale API erreichbar ist.

* Die Vorschau merkt sich deine Betriebsart. Im Windows-Modus erscheinen nach dem Neustart echte Geräte und Profile. Schlägt die Abfrage fehl, kannst du sie erneut versuchen.
* Bekannte Monitore starten schneller. DDCFlow fragt die aktuellen Werte beim Start und die vollständige Anschlussliste bei **Neu einlesen** ab.
* Der Lesemodus erlaubt die Diagnose auch bei einer bereits laufenden Instanz. Erfolgreich gelesene Eingänge und Reglerwerte erscheinen auch in der Übersicht.
* Das angeheftete Traymenü behält seine Einstellung nach einem Neustart.

* Die Schieberegler sind glatter gezeichnet. Die abgerundeten Ecken von Schaltflächen und Auswahlfeldern zeigen den umgebenden Hintergrund.
* Bei einem Monitorfehler kannst du den betroffenen Bildschirm, die Funktion und gegebenenfalls die Leseversuche und den Windows-Fehlercode sehen. Ein Erfolg am selben Bildschirm entfernt die Meldung.
* Ungültige Frequenz- und Versionsangaben erscheinen als Strich. Die Diagnose berücksichtigt die Einheiten und das Zahlenformat der gewählten Sprache.
