# DDCFlow · Changelog

## Unreleased

## [0.5.2](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.5.2) · 2. Januar 2027

### Changed

* Beim ersten Start übernimmt DDCFlow deine Windows-Anzeigesprache, wenn sie Deutsch, Englisch, Französisch oder Spanisch ist. Andernfalls startet DDCFlow auf Englisch. Eine gespeicherte Sprachwahl bleibt auch nach einem Sprachwechsel in Windows erhalten.

## [0.5.1](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.5.1) · 29. Dezember 2026

### Changed

* Auf Profilkarten stehen die Monitore untereinander. Eingänge und Werte sind spaltenweise ausgerichtet. In schmalen Fenstern stehen die Werte unter dem jeweiligen Monitor.
* Im Profileditor ist der Tastaturfokus direkt am Kontrollkästchen sichtbar. Die Beschriftung bleibt ohne Rahmen.

### Fixed

* Inaktive Prozentwerte erscheinen auch im dunklen Design ohne weißen Hintergrund. Bei der Eingabe stehen Zahl und Prozentzeichen im selben Feld.

## [0.5.0](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.5.0) · 29. Dezember 2026

### Added

* Profile können pro Monitor Helligkeit, Kontrast und Lautstärke speichern. Ein Nachtprofil kann zum Beispiel nur die Helligkeit reduzieren. Auch 0 % lässt sich ausdrücklich festlegen.
* Beim Erstellen aus der aktuellen Belegung wählst du die gewünschten Eingänge und Werte aus. Im Editor kannst du die letzten bekannten Werte eines einzelnen Monitors übernehmen.

### Changed

* Bei Desktopverknüpfungen, weitergeleiteten Profilbefehlen und im API-Test bestätigst du alle Ziele in einer einzigen Rückfrage.
* Profilkarten und Rückfragen zeigen die ausgewählten Änderungen je Monitor. DDCFlow setzt die Werte vor dem Eingangswechsel und meldet teilweise ausgeführte Änderungen. Bestehende Profile wechseln weiterhin nur die gespeicherten Eingänge.

## [0.4.7](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.7) · 28. Dezember 2026

### Fixed

* **Mit Windows starten** zeigt jetzt auch Änderungen aus dem Task-Manager an. Hast du den Autostart dort deaktiviert, kannst du ihn direkt in DDCFlow wieder einschalten.

## [0.4.6](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.6) · 28. Dezember 2026

### Changed

* Deine Einstellungen für Windows-Monitore liegen jetzt unter `%APPDATA%\DDCFlow\Settings.json`. Im portablen Modus findest du `Settings.json` in `DDCFlow.data` neben der EXE. Die Simulation behält ihre eigene Datei.
* Beim ersten Start nach dem Update sichert DDCFlow deine bisherigen Einstellungen und Profile und übernimmt sie automatisch. Eine bereits vorhandene gültige `Settings.json` im aktuellen Format hat Vorrang. Die Sicherung findest du unter **Einstellungen → Sicherungen öffnen**.

## [0.4.5](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.5) · 27. Dezember 2026

### Changed

* Lange Seiten wie **Einstellungen** scrollen mit Mausrad und Touchpad flüssiger. Wenn du Animationen in Windows ausgeschaltet hast, springt die Seite direkt zur neuen Position.
* Über dem geöffneten Kalender blätterst du mit dem Mausrad durch Monate oder Jahre. Die Datumsauswahl bleibt erhalten.
* Viele Schalter speichern im Hintergrund. Kann DDCFlow die letzten Änderungen beim Beenden nicht speichern, bleibt das Fenster offen. Prüfe die Schreibrechte und versuche es erneut.

### Fixed

* Auch kleine Touchpad-Bewegungen zählen beim Scrollen. Am Seitenanfang und am Ende stoppt die Ansicht sofort.

## [0.4.4](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.4) · 27. Dezember 2026

### Added

* Unter **Einstellungen → Energiesteuerung** kannst du einzelne Monitore freigeben. Über **⏻** neben der Uhr schaltest du den ausgewählten Monitor ein, versetzt ihn in Standby, schaltest ihn aus oder fragst seinen Zustand ab. Vor Standby und Ausschalten erscheint eine Rückfrage.
* Die Befehlszeile kennt `power on`, `power standby`, `power off` und `power status` für genau einen Monitor. Standby und Ausschalten per Befehlszeile brauchen eine zusätzliche Freigabe. Bei unterbrochener DDC/CI-Verbindung musst du den Monitor eventuell am Gerät einschalten.

### Changed

* Eine Tür mit Pfeil kennzeichnet im Schnellmenü **DDCFlow beenden**. Die Monitore bleiben dabei unverändert.

## [0.4.3](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.3) · 27. Dezember 2026

### Added

* Nach der Update-Suche kannst du unter **Einstellungen → Updates** die gefundene Version direkt auf GitHub öffnen, auch wenn sie bereits installiert ist.

### Changed

* Im Changelog sind die wichtigsten Änderungen einer neuen Version als kurze Absätze und Stichpunkte zu lesen. Downloadtabellen und lange Linkadressen bleiben auf GitHub.

## [0.4.2](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.2) · 27. Dezember 2026

### Fixed

* Die automatische Update-Suche lässt sich mit einem Klick auf „Bestätigen“ aktivieren. Auch bei einem Klick neben die Rückfrage reagiert das Hauptfenster weiter.

## [0.4.1](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.1) · 27. Dezember 2026

### Added

* Unter **Einstellungen → Updates** kannst du bei GitHub nach neuen Versionen suchen. Auf Wunsch prüft DDCFlow täglich, wöchentlich oder alle 30 Tage. Die automatische Suche ist anfangs ausgeschaltet. Bei jeder Prüfung sieht GitHub deine IP-Adresse.
* Eine Glocke am Changelog und im Infobereich weist auf neue Versionen hin. Du kannst die Änderungen lesen, den Hinweis auf später verschieben, diese Version überspringen oder die Release-Seite im Browser öffnen. Download und Installation bleiben bei dir.

## [0.4.0](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.0) · 26. Dezember 2026

**Erste private Vorschau im neuen Repository.** Wechsle die Eingänge mehrerer Monitore mit einem Profil und stelle frühere Werte direkt im Verlauf wieder her. Ohne gespeicherte Auswahl startet DDCFlow in der Simulation.

**Beim Update von 0.3.15** bleiben deine Einstellungen erhalten. Beende die App über den Infobereich und erstelle eigene Profilverknüpfungen nach dem Update neu. Die folgenden Änderungen fassen die bisherigen Vorschauversionen zusammen.

### Added

* Unter **Verlauf** kannst du den vorherigen Prozentwert anklicken. Nach deiner Bestätigung stellt DDCFlow diesen Wert am betreffenden Monitor wieder her und legt dafür einen neuen Eintrag an.
* Unter **Verlauf** siehst du die letzten 100 Änderungen an Helligkeit, Kontrast und Lautstärke mit Zeitpunkt, Monitor, Auslöser und Werten vor und nach der Änderung. Mausradschritte fasst DDCFlow nach 1,5 Sekunden Pause pro Monitor und Einstellung zusammen.
* Das Uhrsymbol neben dem Monitornamen öffnet direkt dessen Werteverlauf. Du kannst nach Monitor und Wert filtern und den Werteverlauf nach Bestätigung löschen.

* DDCFlow merkt sich die Position und Größe des Hauptfensters. War es beim Beenden maximiert, öffnet es sich wieder maximiert. Fehlt der bisherige Bildschirm oder ändert sich die Skalierung, bleibt das Fenster auf einer verfügbaren Arbeitsfläche sichtbar.
* Die Diagnose zeigt die vier Grundwerte als Kacheln, zählt die abgefragten Zusatzwerte und zeigt weitere Gerätedaten, soweit verfügbar.
* Sind keine Monitore erreichbar, kannst du gespeicherte Profile bearbeiten, Regeln und Verlauf prüfen sowie Einstellungen und Changelog öffnen. Die Seite **Monitore** bietet eine erneute Suche und den Wechsel in die Simulation an.
* Die Diagnose zeigt Fehler der betroffenen Monitorfunktion mit dem VCP-Code an. In der Monitorübersicht kannst du die Meldung und ihre aufgeklappten Details per Rechtsklick kopieren.

* Mit einem Rechtsklick kopierst du einzelne Diagnosewerte, sichtbare Seriennummern, Anschlusscodes oder Changelog-Einträge. In Eingabefeldern markiert Strg+A den gesamten Text.

* Unter **Automatisierung → Regeln** findest du über **Durchsuchen** laufende Programme. Suche nach Teilen des EXE-Namens und filtere nach Programmen mit Fenster oder Hintergrundprozessen.
* Im **Urlaubsmodus** wählst du den ersten und letzten freien Tag im Kalender oder markierst einen ganzen Monat. Die Vorschau zeigt den Tag, an dem die Zeitpläne wieder starten.
* In der Automatisierung siehst du einen geplanten oder laufenden Urlaub direkt und kannst den Zeitraum bearbeiten.

* Die XML-Vorschau zeigt die Version der Quelldatei, die Anzahl der zugeordneten Monitore und den Grund für übersprungene Einträge. Gleiche Belegungen sind zunächst abgewählt und lassen sich gezielt auswählen.
* Im Gruppeneditor erkennst du zugehörige Zeitpläne und Mausrad- oder Mittelklickbelegungen. Über **Belegungen verwalten** gelangst du zu den betroffenen Einstellungen.

* Unter **Diagnose** kannst du den Bericht aufklappen und vor dem Kopieren prüfen. Die Tabelle zeigt auch fehlgeschlagene Abfragen mit dem Windows-Fehlercode und kennzeichnet Funktionen für die Einzelabfrage.
* Vor einem bestätigungspflichtigen Eingangswechsel siehst du die Zuordnung für jeden Monitor. Bei direkter Bedienung kannst du die Rückfrage im Dialog für die Zukunft abschalten.
* Das Traymenü zeigt die Ziele beim Wechsel seitenweise an. Auch bei mehr als vier beteiligten Monitoren kannst du alle Zuordnungen prüfen.

* Unter **Neuer Zeitplan** wählst du Stunden und Minuten, Wochentage oder einen einzelnen Termin. Lege ein Profil oder einzelne Monitorwerte mit Übergang fest.
* Für Sonnenzeiten kannst du eine Stadt offline suchen oder eigene Koordinaten eingeben.
* Die Vorschau zeigt den nächsten Termin, das Ziel und die Änderungen. Sie warnt bei fehlenden Werten und Überschneidungen. Die Zielliste trennt Gruppen von einzelnen Monitoren.
* Mit `--read-only` startest du die Windows-Monitore für die gesamte Sitzung im Lesemodus.

* Die vier Grundwerte der Diagnose lassen sich direkt aus der Tabelle abrufen. Mit der Eingabetaste liest du einen eingegebenen Code aus.
* Beim Wechsel des Monitors in der geöffneten Diagnose bleiben die bisherigen Ergebnisse je Bildschirm verfügbar.
* Unter **Diagnose** siehst du beim Eingeben eines VCP-Codes die zugehörige Funktion. Bei gesperrten Codes bleibt **Code lesen** deaktiviert.

* Das Setup für Windows x64 installiert DDCFlow mit eigenem Startmenüeintrag. Du kannst einen Ordner wählen, eine Desktopverknüpfung und den Autostart einrichten, die Installation reparieren oder verschieben. Bei der Deinstallation bleiben deine Daten erhalten.
* Unter **Eingänge** bearbeitest du die Monitore nebeneinander. Du kannst Änderungen je Karte speichern oder verwerfen und die Seriennummer auf Wunsch einblenden.
* Nicht verbundene Monitore kannst du im Profil erkennen und ihre Zuordnung einzeln entfernen.
* Beim Wechsel des Speicherorts kannst du eine vorhandene Konfiguration am Ziel laden oder die aktuellen Einstellungen mit vorheriger Sicherung übertragen.

* Mit `--import-settings` übernimmst du vorhandene DDCFlow-Einstellungen, Profile, Favoriten und Monitorgruppen. Vorher sichert die Vorschau ihre eigenen Konfigurationsdateien. Die Quelle bleibt unverändert.
* Über **Windows-Monitore** in der Seitenleiste kannst du direkt aus der Simulation zum Einlesen wechseln. **Nur lesen** bringt dich zur Betriebsart.
* Während der Diagnose siehst du den Fortschritt und anschließend die Anzahl der Antworten. `--check-ddc` prüft deine Monitore ohne Änderungen.
* In den Einstellungen kannst du den Sprachordner und die Sicherungen direkt öffnen.

* Die Diagnose bietet eine abbrechbare Abfrage gemeldeter Funktionen, Einzelabfragen und einen kopierbaren Bericht ohne Seriennummern und Gerätekennungen.
* Du kannst Profile aus gemeinsamen Anschlüssen vorschlagen lassen, selbst bearbeiten, als Favoriten markieren und über Tastenkürzel oder Desktoplinks aufrufen.
* Eigene Monitor- und Eingangsnamen sowie manuell ergänzte Anschlüsse lassen sich speichern. Simulation und Windows-Monitore haben getrennte Einstellungen.
* Die Schnellsteuerung im Infobereich enthält Monitorwahl, Regler, Eingänge, Favoriten und den nächsten Termin. Du kannst sie anheften und zusätzliche Zahlensymbole einrichten.
* Für Mausrad und Mittelklick kannst du Aktionen, Ziele, Tastenkombinationen und Schrittweiten wählen. Bei Änderungen erscheint auf Wunsch ein kurzer Bildschirmhinweis.
* Du kannst Monitorgruppen in der Windows-Anordnung zusammenstellen und die Helligkeit mit einem Quellmonitor abgleichen.
* Zeitpläne, Sonnenzeiten, Übergänge, Programmregeln und Pausen stehen unter **Automatisierung** bereit.
* Beim Import von ClickMonitorDDC-Eingangswechseln kannst du Einträge auswählen, umbenennen und Monitore zuordnen.
* Du kannst Einstellungen als JSON sichern, vor der Wiederherstellung die Zuordnung prüfen und auf portable Speicherung umstellen.
* Vier Sprachen, eigene Übersetzungen, helle und dunkle Darstellung sowie ein durchsuchbares Changelog stehen bereit.
* Die lokale API hat ein eigenes Testfenster. Über das optionale Stream-Deck-Modul kannst du Profile auswählen und anfordern.

### Changed

* App, Setup, Startmenü und Stream-Deck-Modul heißen jetzt **DDCFlow**. Die installierte Programmdatei heißt **DDCFlow.exe**.

* Die letzten 100 Automatisierungsvorgänge mit Zeitpunkt, Aktion und Ergebnis findest du jetzt unter **Verlauf → Automatisierungen**. Unter **Alle** erscheinen sie zusammen mit den Wertänderungen.

* Unter **Diagnose** ersetzt **Werte auslesen** die beiden Schaltflächen **Schnellprüfung** und **Alle auslesen**. Weitere geeignete Werte werden automatisch abgefragt. Für eine Einzelabfrage im VCP-Explorer wählst du **Code lesen**.
* Helligkeit, Kontrast, Eingang und Lautstärke erscheinen bereits, während DDCFlow die Funktionsliste abruft. Im VCP-Explorer erkennst du, welche Werte noch nicht abgefragt wurden.
* Namen, EXE-Dateinamen, Suchfelder, Zeiten, Datumsangaben, Zahlen und Codes haben passende Eingabegrenzen. Zu lange Zahlen und Codes werden beim Einfügen abgewiesen, damit der Wert unverändert bleibt.
* **Neu einlesen** aktualisiert die Werte und verwendet bekannte Anschlusslisten. Für eine vollständige Suche wähle **Eingänge → Eingänge neu erkennen**.
* **Werte auslesen** zeigt den Fortschritt schon bei den ersten vier Werten. Beim Abbrechen bleibt das bisherige Ergebnis erhalten. Wenn ein Monitor gesperrt ist, kannst du die Erkennung direkt in der Diagnose wiederholen.
* Im VCP-Explorer erkennst du gesperrte Funktionen am Schloss. Die weiteren Monitordaten zeigen nur beantwortete Funktionen.
* Die Leseprüfung mit `--check-ddc` meldet auch, ob ein erreichbares Gerät gar keine Antwort geliefert hat. Der Rückgabewert ist dann ungleich null.

* Klicke in der Seitenleiste auf die Betriebsart. Unter **Einstellungen** siehst du, was die Monitore ändern darf, welche Freigaben nur für diese Sitzung gelten und wann die Direktsteuerung wieder aktiv ist.
* Unter **Automatisierung → Regeln** kannst du Programmregeln direkt ein- und ausschalten, bearbeiten oder nach Rückfrage löschen.
* Der Helligkeitsabgleich merkt sich Quelle und Gruppe beim Ausschalten. Wenn ein Gerät fehlt, kannst du die Zuordnung vor dem Aktivieren überprüfen.
* Im Traymenü zeigt ein Hinweis, wenn die Steuerung gesperrt ist. Über den Zurück-Pfeil gelangst du von den Taskleistensymbolen zu den Reglern.

* Einmalige Zeitpläne haben einen Kalender. In der deutschen Oberfläche kannst du das Datum auch als TT.MM.JJJJ eingeben.

* Bei Programmregeln siehst du beide Profilaktionen und ihre Auslöser. Die Zeitplanvorschau nennt bei Überschneidungen den anderen Zeitplan.
* Der API-Test meldet eine leere Profilliste. Nach einer angenommenen Anfrage erinnert er an eine mögliche Bestätigung in DDCFlow.

* Die Diagnose unterscheidet abgebrochene Durchläufe und fehlende Antworten. Bei fehlender Funktionsliste bleiben Einzelabfragen möglich.
* Zeitpläne sind nach Uhrzeit sortiert. Bei Sonnenzeiten siehst du die berechnete Uhrzeit und bei einem Übergang die Dauer. Termine und übersprungene Tage verwenden das Datumsformat deiner Sprache.
* Die Windows-Einstellungen erklären Autostart, Schließen und Rückfragen. Bei den Regeln erkennst du, welches Profil zur Anmeldung und welches zum Herunterfahren gehört. Für Programmregeln gibt es ein Eingabebeispiel.
* Beim Anlegen einer Desktopverknüpfung siehst du den Namen der erstellten Datei.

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

* Die Rückfrage beim Wiederherstellen eines Werts erscheint direkt im Verlauf. Ein Klick auf **Bestätigen** schließt sie und startet die Änderung. Während DDCFlow auf den Monitor wartet, siehst du einen Hinweis.
* Beim Scrollen im Changelog bleiben die Zeilenumbrüche stabil, damit du den gewünschten Eintrag per Rechtsklick kopieren kannst.
* Der Profileditor zählt bis 64 Zeichen und weist auf weggelassene Zeichen hin. Wenn **Speichern** gesperrt ist, siehst du den Grund direkt im Dialog, etwa einen bereits vergebenen Namen oder einen fehlenden Eingang.
* Unter **Profile → Neues Profil** ist anfangs kein Eingang zugewiesen. Im **Schnellwechsel** übernimmt ein neues Profil die bestätigten Eingänge der verbundenen Monitore.
* Bei leicht versetzten Monitoren folgen die automatischen Namen Links und Rechts der tatsächlichen Reihenfolge. Eigene Namen bleiben erhalten. Getrennte Geräte behalten ihre zuletzt gespeicherte Beschriftung.
* Erkennt **Neu einlesen** einen geänderten Aufbau, bleibt die Monitorsteuerung bis zur erneuten Freigabe gesperrt.
* Die Diagnose zählt ungültige Grundwerte nicht mehr als verwendbar. Nach einer erfolgreichen Abfrage verschwindet der Lesefehler für genau diese Funktion. Meldungen über fehlgeschlagene Schreibbefehle bleiben sichtbar.

* Bei gesperrter Automatik ändert der Helligkeitsregler nur den ausgewählten Monitor, auch wenn du einen Helligkeitsabgleich eingerichtet hast.
* Bei aktiviertem Abgleich bleibt eine manuelle Änderung am Zielmonitor erhalten, bis sich die Helligkeit an der Quelle wieder ändert oder du den Abgleich neu startest.
* Änderst du einen Wert von Hand, laufen unabhängige Übergänge weiter. Der Verlauf meldet einen Auftrag erst nach der Rückmeldung als ausgeführt.

* Eine neue Programmregel für eine bereits laufende EXE wartet auf die nächste Zustandsänderung. Bei mehreren gleichzeitigen Wechseln hat der Programmstart Vorrang vor dem Beenden.
* Im Urlaub und während einer Tagespause ruhen auch die Profile zur Anmeldung und zum Herunterfahren sowie der automatische Helligkeitsabgleich. Nach längeren Pausen zeigt die Vorschau den nächsten passenden Termin.

* Auch bei geringer Fensterbreite bleiben die Reiter unter **Steuerung** lesbar. Wenn der Platz für alle Namen nebeneinander fehlt, rücken weitere Reiter in eine zweite Zeile.

* Nach einem Eingangswechsel steht in der Monitoransicht und im Traymenü **Gesendet**, bis der Monitor beim erneuten Auslesen seinen Eingang gemeldet hat.
* Der XML-Import ordnet reine Bildschirmnummern, mehrdeutige oder gesperrte Monitore nicht automatisch zu. Einträge mit gemischten Befehlen bleiben sichtbar und werden nicht übernommen.
* Beim bestätigten Löschen einer Monitorgruppe endet der zugehörige Helligkeitsabgleich. Auch ausgeschaltete Mausrad- und Mittelklickbelegungen schützen ihre Zielgruppe vor dem Löschen.

* Der Diagnosebericht lässt sensible Gerätecodes und herstellerspezifische Werte bei Einzel- und Sammelabfragen aus. Beim Wechsel der Ansicht überschreiben verspätete Ergebnisse keine neuere Diagnose.
* **Einmal überspringen** gilt nur für den angezeigten Tag, auch wenn DDCFlow an diesem Tag geschlossen bleibt. Nach einer Unterbrechung der laufenden App erscheinen verpasste Termine im Verlauf. Sie werden nicht nachgeholt.
* Beim Windows-Autostart kannst du ein eingerichtetes Anmeldeprofil einmalig bestätigen. Die Automatik bleibt gesperrt. Im Lesemodus findet kein Wechsel statt.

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
