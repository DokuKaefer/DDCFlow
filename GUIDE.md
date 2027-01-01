# DDCFlow für Windows · Handbuch

Wechsle die Eingänge mehrerer Monitore mit einem Profil und passe Helligkeit, Kontrast und Lautstärke einzeln an. DDCFlow benötigt Windows 10 oder 11 (x64) und für die Gerätesteuerung DDC/CI. Die verfügbaren Funktionen hängen von Monitor, Anschluss und Adapter ab.

> [!IMPORTANT]
> Die Vorschau wurde mit KI-Unterstützung entwickelt. Ein unabhängiges Sicherheitsaudit liegt nicht vor. Probiere zunächst die Simulation aus. Prüfe am Monitor, wie du den Eingang von Hand zurückstellst. Nach einem Wechsel kann das Bild ausbleiben oder der bisherige Rechner den Monitor nicht mehr erreichen.

## Start

**Setup** · Öffne **DDCFlow-0.5.2-Setup-x64.exe**. Der Assistent richtet **DDCFlow** im Startmenü deines Windows-Kontos ein. Die installierte Datei heißt **DDCFlow.exe**. Desktopverknüpfung und Start im Infobereich bei der Anmeldung sind optional. Für den vorgeschlagenen Ordner brauchst du keine Administratorrechte.

**Aktualisieren** · Beende DDCFlow über den Infobereich. Das Setup erkennt vorhandene Installationen ab 0.3.15 und schlägt ihren bisherigen Ordner vor. Einstellungen und Profile bleiben erhalten. Entpacke die ZIP-Version bei portabler Speicherung in denselben Ordner. Passe Verknüpfungen an, wenn sich der EXE-Name oder der Ordner ändert. Das gilt auch beim direkten Wechsel von 0.3.15 auf die installierte `DDCFlow.exe`. Die Deinstallation über die Windows-Einstellungen lässt deine Konfiguration und Sicherungen bestehen.

**Ältere, separat installierte Ausgabe** · Bewahre eine Sicherung deiner Einstellungen auf. Ist der Name im Startmenü schon durch eine andere Installation belegt, benenne deren Verknüpfung vor dem Setup um. Wähle einen leeren Installationsordner. Die Übernahme vorhandener Einstellungen beschreiben wir weiter unten.

**Ohne Installation** · Entpacke die ZIP-Datei vollständig in einen eigenen Ordner und starte **DDCFlow-0.5.2.exe**. Das ZIP verwendet zunächst den Benutzerordner. Eine laufende Vorschau kann den zweiten Start übernehmen. Beende sie vorher über das Symbol im Infobereich.

DDCFlow merkt sich, ob du **Windows-Monitore** oder die **Simulation** gewählt hast. Im Windows-Modus beginnt der normale Start mit der **Direktsteuerung**. Ein Klick auf den Modus in der Seitenleiste führt zu **Einstellungen → Betriebsart**. Dort schaltest du auf **Nur lesen** oder gibst die Automatik für die Sitzung frei.

Ohne gespeicherte Auswahl startet die Simulation. Du erkennst sie an „Demo“ unter Changelog. Die Eingänge und Regler ändern dort nur Testwerte. Auch die Diagnose liefert in diesem Modus sofort Beispieldaten.

Solange für die gewählte Betriebsart keine Sprache gespeichert ist, übernimmt DDCFlow die Windows-Anzeigesprache deines Benutzerkontos. Deutsch, Englisch, Französisch und Spanisch werden auch in regionalen Varianten erkannt. Bei einer anderen oder unbekannten Sprache startet DDCFlow auf Englisch. Unter **Einstellungen → Sprache** kannst du für die Simulation und für Windows-Monitore jeweils eine eigene Sprache festlegen. Diese Wahl bleibt bei einem Neustart und nach einem Sprachwechsel in Windows erhalten.

### Scrollen und Speichern

Lange Seiten scrollen mit Mausrad oder Touchpad in kurzen Zwischenschritten. Hast du Animationen in Windows deaktiviert, wechselt die Ansicht sofort zur neuen Position. Über dem Kalender blätterst du durch Monate oder Jahre, ohne ein Datum auszuwählen. Über einem Regler kann das Mausrad den Wert ändern.

Viele Schalter speichern im Hintergrund. Warte bei neuen Freigaben auf **Gespeichert**. Kann DDCFlow die Änderungen beim Beenden nicht sichern, bleibt das Fenster offen. Prüfe die Schreibrechte im Speicherordner und beende DDCFlow erneut.

### Welche Betriebsart passt?

| Betriebsart | Was passiert? |
| --- | --- |
| **Simulation** | Du probierst Profile, Eingänge und Regler an virtuellen Geräten aus. Testdaten und Einstellungen für Windows-Monitore bleiben getrennt. |
| **Nur lesen** | DDCFlow liest die echten Monitore aus. Du kannst Einstellungen und Profile bearbeiten. Schalten und Regeln sind für die Monitore gesperrt. |
| **Direktsteuerung** | Du steuerst Geräte in der App oder im Tray. Ein Profil kann Eingänge und Werte mehrerer Monitore ändern. Der einzelne Helligkeitsregler wirkt auf den gewählten Bildschirm. |
| **Automatik freigeben** | Zusätzlich dürfen eingerichtete Zeitpläne, Programmregeln, der Helligkeitsabgleich, globale Eingaben und externe Steuerbefehle wirken. Prüfe vorher alle aktiven Regeln und Ziele. |

Mit **Automatik sperren** kehrst du zur Direktsteuerung zurück. Für eine vollständige Schreibsperre wählst du **Nur lesen**. Wenn du das Fenster in den Infobereich schließt, läuft die Sitzung weiter. Nach dem Beenden startet DDCFlow mit Windows-Monitoren normalerweise wieder in der Direktsteuerung. Für einen festen Lesemodus beim Start verwende `--read-only`. Das gesondert bestätigte Anmeldeprofil ist unten unter **Bedienung** beschrieben.

### Nach Updates suchen

Unter **Einstellungen → Updates** siehst du die installierte Version, den Zeitpunkt der letzten Prüfung und das Ergebnis. **Nach Updates suchen** fragt einmalig die neueste reguläre Veröffentlichung bei GitHub ab. Die Prüfung vergleicht die Versionen auf deinem Rechner. Vorabversionen bleiben außen vor.

GitHub sieht bei jeder Prüfung deine IP-Adresse. Die App fragt ohne Anmeldung und Cookies an. Sie sendet weder die installierte Version noch eine Installationskennung, Geräte- oder Nutzungsdaten. Ohne manuelle Suche oder deine Zustimmung zur automatischen Prüfung stellt diese Funktion keine Verbindung her.

* Nach einer erfolgreichen Suche führt der Link unter dem Ergebnis direkt zur GitHub-Seite der gefundenen Version. Er erscheint auch dann, wenn du schon auf dem aktuellen Stand bist. Während der Suche und nach einem Fehler bleibt der Link ausgeblendet.
* **Automatisch nach Updates suchen** ist anfangs aus. Klicke im Hauptfenster einmal auf **Bestätigen**, um die Prüfung im Hintergrund einzuschalten. Mit **Abbrechen** oder der Esc-Taste bleibt sie ausgeschaltet. Sie läuft nur bei geöffneter App, auch im Infobereich. Voreingestellt ist einmal täglich. Du kannst auch einmal pro Woche oder alle 30 Tage wählen. Die Frist beginnt mit der letzten Prüfung, auch wenn sie manuell war oder fehlgeschlagen ist.
* **Änderungen anzeigen** öffnet den Changelog mit einem kurzen Auszug von GitHub. Die wichtigsten Änderungen stehen dort als Klartext mit Absätzen und Stichpunkten. Die vollständigen Hinweise und Downloads findest du auf GitHub. Eine Glocke in der Seitenleiste und im Infobereich weist auf die neue Version hin. **Später** blendet den Hinweis bis zur nächsten erfolgreichen Prüfung aus. **Version überspringen** gilt nur für die angezeigte Version. Die Änderungen bleiben über die Einstellungen erreichbar.
* **Release auf GitHub öffnen** ruft die Seite der angezeigten Version im Standardbrowser auf. Dort gelten die Anmelde- und Cookie-Einstellungen des Browsers. Die Veröffentlichung wurde nicht unabhängig geprüft. DDCFlow lädt und installiert keine Updates.

Ohne Internet funktionieren die Monitorsteuerung und der lokale Changelog weiter. Nach einem Fehler bleibt der letzte bekannte Hinweis erhalten. Eine erneute manuelle Prüfung ist jederzeit möglich, sobald die laufende Prüfung endet. Die Einstellung zur Update-Suche gilt pro Speicherort gemeinsam für Simulation und Windows-Monitore. Ein Import deiner Profile ändert die Einstellung nicht. In der isolierten Testumgebung mit `--sandbox` bleiben die Online-Funktionen gesperrt.

### Vorhandene Einstellungen übernehmen

**Beim Update** beendest du zuerst die bisherige Version über den Infobereich. Starte dann die neue Version wie gewohnt. DDCFlow übernimmt die Einstellungen aus `%APPDATA%\DDCFlow-Rust` oder bei portabler Speicherung aus `DDCFlow-Rust.data` neben der EXE. Die bisherigen Ordner und die darin enthaltenen älteren Sicherungen bleiben erhalten. Bei einem Wechsel des Speicherorts prüft DDCFlow auch den anderen Ordner.

Unter **Einstellungen → Sicherungen öffnen** findest du die Sicherung in `before-migration-…`. Der Unterordner `source` enthält die bisherigen Dateien. Waren am Ziel schon Dateien vorhanden, liegen ihre Kopien unter `destination`. DDCFlow prüft diese Kopien vor der Übernahme.

* Eine gültige `Settings.json` im aktuellen Format bleibt aktiv.
* Andernfalls übernimmt DDCFlow die `windows.json` aus dem bisherigen Ordner. Falls du die Datei schon in den neuen Ordner kopiert hast, bleiben beide Fassungen erhalten. Fehlt das Original, verwendet DDCFlow die Kopie.
* Eine Kopie allein aktiviert keine Windows-Monitore. Die bisherige Auswahl zwischen Simulation und Windows-Monitoren bleibt beim Update erhalten.

**Bei einer älteren DDCFlow-Ausgabe mit anderem Dateiformat** bewahrt DDCFlow die ursprüngliche `settings.json` unter `backups\legacy\settings.json` auf. Ist nur diese Datei vorhanden, übernimmt DDCFlow sie mit deaktivierten Automatisierungen. Prüfe nach dem Update die Zuordnungen und Regeln. Möchtest du deine Windows-Einstellungen ausdrücklich durch diese ältere Konfiguration ersetzen, beende DDCFlow und führe im Installationsordner `.\DDCFlow.exe --import-settings` aus. Bei einer ZIP verwende den Namen der entpackten EXE.

* Vor dem Ersetzen sichert DDCFlow die vorhandenen Konfigurationen im Unterordner `backups`. Die Simulation bleibt separat nutzbar. Wiederhole die Übernahme nur, wenn du die Windows-Einstellungen erneut ersetzen möchtest.
* Die Übernahme umfasst Monitor- und Eingangsnamen, Profile, Favoriten, gespeicherte Tastenkombinationen, Gruppen, Mausrad, Bildschirmanzeige, Zeitpläne und Regeln. Prüfe vor dem Freigeben der Steuerung alle Ziele und aktiven Regeln. Die lokale API, die Registrierung globaler Profilkürzel und der Windows-Autostart werden durch die Übernahme nicht eingeschaltet.
* Für eine andere Datei verwende in der gewünschten Betriebsart **Einstellungen → JSON importieren**. Du kannst die Zuordnungen vor dem Speichern prüfen.

### Windows-Monitore einlesen

1. Wähle in der Simulation **Windows-Monitore** in der Seitenleiste oder gehe zu **Einstellungen → Betriebsart → Windows-Monitore verwenden**. Die Erkennung fragt die angeschlossenen Geräte über Windows und DDC/CI ab. Bei bekannten Monitoren fragt DDCFlow beim Start die aktuellen Werte ab und verwendet die gespeicherte Anschlussliste. Mit **Neu einlesen** aktualisierst du die aktuellen Werte. Für eine vollständige Abfrage der Anschlüsse wähle **Eingänge → Eingänge neu erkennen**. Das kann je nach Monitor und Adapter dauern.
2. Unter **Diagnose** wählst du einen Monitor und klickst auf **Werte auslesen**. Die Kacheln zeigen zuerst Helligkeit, Kontrast, Eingang und Lautstärke. Danach liest DDCFlow die Funktionsliste des Monitors und fragt automatisch die geeigneten Zusatzwerte ab, etwa Betriebsstunden und Bildfrequenz. Der Fortschritt zählt die vier Grundwerte mit. **Abbrechen** beendet die Abfrage nach dem laufenden Geräteaufruf. Die bisherigen Antworten bleiben sichtbar. Warte vor dem Monitorwechsel auf das Ende der Abfrage. Für jeden Monitor bleiben die Ergebnisse getrennt erhalten, solange die Diagnose geöffnet ist.
   * Im VCP-Explorer siehst du die gemeldeten Funktionen und die zugehörigen Antworten. Bei einem Lesefehler steht dort der Windows-Fehlercode, sofern verfügbar. Ein Strich kennzeichnet einen fehlenden oder ungültigen Wert. **Nicht abgefragt** steht bei noch ausstehenden Werten.
   * Für eine Einzelabfrage gibst du einen Code ein, zum Beispiel `0x60` oder `96` für den Eingang. Prüfe die angezeigte Funktion und wähle **Code lesen** oder drücke die Eingabetaste. Alternativ klickst du in der Tabelle auf das Symbol in der gewünschten Zeile. Gesperrte Codes kannst du nicht starten.
3. Wenn sich die Windows-Anordnung ändert, aktualisiert DDCFlow die Übersicht. Speichere oder verwirf ausstehende Änderungen zuerst und prüfe anschließend die Zuordnung. Nach einer erkannten Änderung ist die Steuerung wieder gesperrt.
4. Mit der **Direktsteuerung** kannst du Eingänge und Profile umschalten und Werte per Klick, Ziehen oder Mausrad ändern. Ein Eingang ohne Signal kann den Bildschirm dunkel lassen. Zum erneuten Freigeben nach einem Wechsel der Anordnung wähle **Direktsteuerung aktivieren**.
5. Prüfe Zuordnungen, Regeln und Zeitpläne, bevor du **Automatik freigeben** wählst. Die Freigabe gilt für die Sitzung und ermöglicht auch globale Aktionen, Desktoplinks, externe Befehle und Profilwechsel über die aktivierte lokale API. Mit **Automatik sperren** bleibt die Direktsteuerung verfügbar. **Nur lesen** sperrt beide Arten von Änderungen.
6. Für eine reine Leseprüfung beende die laufende Vorschau und starte `.\DDCFlow-0.5.2.exe --read-only`. Die Steuerung der Windows-Monitore bleibt bis zum Beenden gesperrt.

### Wenn eine Abfrage fehlschlägt

Bei fehlender Verbindung kannst du unter **Monitore** oder **Diagnose** erneut nach Geräten suchen. Die Diagnose nennt die betroffene Funktion. In der Monitorübersicht kannst du die Fehlermeldung aufklappen und per Rechtsklick kopieren. Ein Lesefehler verschwindet nach einer gültigen Antwort auf dieselbe Abfrage. Kontrolliere Meldungen vor dem Weitergeben auf eigene Monitornamen.

Auch ohne verbundene Monitore bleiben gespeicherte Profile, Regeln, Verlauf, Einstellungen und Changelog zugänglich. Zugeordnete Eingänge und Werte bleiben im Profil erhalten. Sobald Windows wieder Monitore meldet, prüfe die Zuordnung vor der Freigabe.

Für eine einmalige Prüfung ohne Fenster beende die laufende Vorschau und verwende `.\DDCFlow-0.5.2.exe --check-ddc`. Bei umgeleiteter Ausgabe erhältst du Anzahlen und Laufzeiten. `responding` zählt die Geräte mit mindestens einer Antwort, `eligible` die für die Prüfung zugänglichen Geräte und `basics` die verwendbaren Grundwerte. Vergleiche `readings` mit `attempted`, um fehlende Antworten zu erkennen. Einzelne fehlende Werte bedeuten nicht zwingend einen Defekt. Bei einem vollständig ausbleibenden Ergebnis für ein geprüftes Gerät endet der Aufruf mit Fehlercode 1. Code 2 zeigt eine bereits laufende Vorschau an.

### Fenster und Skalierung

DDCFlow merkt sich beim Schließen in den Infobereich und beim Beenden die Position und Größe des Hauptfensters. War das Fenster maximiert, öffnet es sich wieder maximiert. Über **Wiederherstellen** gelangst du zur vorherigen Größe. Ein minimiertes Fenster öffnet sich beim nächsten normalen Start wieder sichtbar. Bei einem Start im Infobereich gilt die gespeicherte Ansicht, sobald du das Fenster öffnest.

Fehlt der bisherige Bildschirm oder hat sich die Skalierung geändert, passt DDCFlow das Fenster an die verfügbare Arbeitsfläche an. Ohne gültige Fensterdaten startet es zentriert. Die Fensterdaten liegen im gewählten Konfigurationsordner und sind unabhängig von deinen Profilen.

Verschiebe das Fenster zwischen Bildschirmen mit unterschiedlicher Windows-Skalierung. Schrift, Symbole, Menüs und Dialoge passen sich an. Bei wenig Platz wechseln die Regler unter die Eingangsauswahl. Scrolle für die unteren Einstellungen oder wechsle mit Tab zum nächsten Feld. Reicht die Arbeitsfläche selbst für das kleinste Fenster nicht aus, verkleinert DDCFlow den Inhalt vorübergehend. Deine Windows-Skalierung bleibt dabei unverändert.

### Profile für Eingänge und Werte

1. Öffne **Profile → Neues Profil**. Gib einen eindeutigen Namen ein. Ein neues Profil lässt zunächst alles unverändert.
2. Wähle den Eingang direkt in der Monitorzeile oder lass **Unverändert** stehen. Öffne daneben **Werte** mit einem Klick oder mit **Tab** und der **Leertaste**.
3. Aktiviere Helligkeit, Kontrast und Lautstärke einzeln nach Bedarf. Ziehe den Regler, nutze die Pfeiltasten oder gib im Prozentfeld eine ganze Zahl von 0 bis 100 ein. **0 %** setzt den Wert ausdrücklich auf null. Ohne Häkchen siehst du eine Vorschau in Grau und die Einstellung bleibt unverändert. Mit **Tab** erkennst du den Fokus am Kästchen. Mit der **Leertaste** setzt oder entfernst du das Häkchen. Nicht verfügbare Funktionen sind gekennzeichnet.
4. Ein Beispiel für ein Nachtprofil ist **Helligkeit 20 %** auf zwei Monitoren und **Lautstärke 0 %** auf einem davon. Lass beide Eingänge unverändert. Für einen Rechnerwechsel kannst du im selben Profil zusätzlich die verkabelten Eingänge auswählen.
5. Klappe die Zeilen wieder zu und prüfe die Symbole und Prozentwerte. **Speichern** ändert nur das Profil. Mit **Abbrechen** verwirfst du den Entwurf. Die Regler unter **Monitore** bedienen die Monitore direkt.

**Aktuelle Werte übernehmen** kopiert die letzten bekannten verfügbaren Werte des aufgeklappten Monitors in den Entwurf. Die Eingangsauswahl bleibt erhalten. Unter **Monitore → Schnellwechsel → Neues Profil** wählst du stattdessen für alle Monitore zwischen Eingängen, Helligkeit, Kontrast und Lautstärke. Anfangs sind nur bestätigte Eingänge ausgewählt. Ein lediglich gesendeter Eingang wird übersprungen. Die Übernahme liest die Geräte nicht erneut aus.

Auf der Profilkarte hat jeder Monitor eine eigene Zeile. Der Pfeil zeigt auf den gewählten Eingang. Fehlt er, bleibt der Eingang unverändert. Bei wenig Platz stehen die Werte direkt unter dem Monitornamen. **Anwenden** verwendet nur die Angaben auf der Karte. Kontrolliere in der Rückfrage alle Ziele, bei langen Listen auch die Folgeseiten. Die gleiche Zuordnung gilt für Schnellwechsel, Favoriten, Tastenkürzel, Desktopverknüpfungen, Befehlszeile, Zeitpläne, Regeln, Sitzungsprofile, Stream Deck und lokale API. Die Freigaben der jeweiligen Funktion gelten weiterhin. Die Energiesteuerung bleibt separat.

Fehlt ein benötigter Monitor oder ein Wert, startet das Profil nicht. Gespeicherte Zuordnungen bleiben erhalten, bis du sie ausdrücklich entfernst. DDCFlow setzt die Werte vor den Eingängen. Schlägt ein Befehl während der Ausführung fehl, können einzelne Änderungen bereits wirksam sein. Prüfe den Werteverlauf und die Eingänge. DDCFlow wiederholt Schreibbefehle nicht automatisch.

### Bedienung

Unter **Einstellungen → Windows-Integration → Mit Windows starten** siehst du, ob DDCFlow bei der Anmeldung im Infobereich startet. Deaktivierst du den Eintrag im Task-Manager, schaltet sich auch die Option in DDCFlow aus. Du kannst sie an beiden Stellen wieder einschalten. Schaltest du die Option in DDCFlow aus, entfernt die App ihren Autostarteintrag aus der Liste.

* Unter **Changelog** suchst du mit **Strg+F** in Versionsnamen und einzelnen Änderungen. **Esc** löscht die Suche und stellt die aufgeklappten Abschnitte wieder her.
* Unter **Monitore** zeigen die Kacheln den aktiven Eingang. Eine Auswahl in der Liste bereitet den Wechsel vor. **Umschalten** führt ihn aus. Bei Windows-Monitoren bedeutet **Gesendet**, dass DDCFlow die Anforderung übermittelt hat. Mit **Neu einlesen** oder einer Diagnose des Eingangs prüfst du, welchen Anschluss der Monitor tatsächlich meldet. In der Übersicht wählen die Zifferntasten einen Monitor. Mit Tab und Umschalt+Tab wechselst du den Fokus. In der Simulation und bei freigegebener Steuerung kannst du auf die gewünschte Reglerposition klicken oder den Griff ziehen. Beim Loslassen wird der angezeigte Wert übernommen. Pfeiltasten bewegen Regler und die Auswahl in geöffneten Listen. Eingabe bestätigt, Escape schließt die Liste.
* Unter **Profile** kannst du Favoriten markieren und Kürzel vergeben. Gibt es noch keine Profile, stehen Vorlagen aus gemeinsamen Eingängen und die aktuelle Belegung zur Auswahl. Beim Löschen kannst du über **Zurück** die Bearbeitung fortsetzen. Zugehörige Zeitpläne werden beim Löschen deaktiviert. Ein Desktoplink ruft das Profil über seine Kennung auf.
* Unter **Einstellungen → Windows-Integration** legst du fest, ob DDCFlow vor Eingangswechseln und Profilen nachfragt. **Eingangswechsel und Profile künftig direkt anwenden** wird erst mit **Anwenden** gespeichert. **Abbrechen** und **Esc** verwerfen auch das Häkchen.
* Unter **Eingänge** vergibst du Bildschirmnamen und eigene Bezeichnungen für Anschlüsse. Jede Monitorkarte hat eigene Änderungen. Öffne **Eingang ergänzen**, trage den Wert ein und füge ihn hinzu. Mit **Speichern** übernimmst du alle Änderungen der Karte. **Abbrechen** verwirft nur diese Karte. Manuelle Eingänge kannst du entfernen, solange sie kein Profil verwendet und der Monitor sie weder meldet noch gerade nutzt.
* Ein Linksklick auf das Hauptsymbol im Infobereich öffnet das Fenster. Ein Rechtsklick öffnet die Schnellsteuerung. Dort findest du Regler, Eingänge, Favoriten und gegebenenfalls den nächsten Termin. Mit der Nadel bleibt das Menü offen.
* Unter **Steuerung** konfigurierst du Mausrad, Mittelklick, Monitorgruppen, Zahlensymbole und Bildschirmanzeige. Globale Belegungen wirken auch in anderen Anwendungen. Die Farbwahl an einem Taskleistensymbol zeigt die markierte Farbe. Über das Reglersymbol kannst du auch einen eigenen Farbcode eingeben.
* Unter **Automatisierung** findest du Zeitpläne, Regeln für Programme und den Helligkeitsabgleich. Unter **Neuer Zeitplan** kannst du die Uhrzeit direkt eingeben oder Stunden und Minuten auswählen. Wähle die Wochentage oder einen einmaligen Termin. Die Vorschau zeigt dir, wann welche Monitore betroffen sind. Am Zeitplanregler änderst du nur den Entwurf. Die Vorschau weist auf fehlende Funktionen hin. Bei einer Überschneidung nennt die Vorschau den anderen Zeitplan. Eine im Abgleich neu angelegte Gruppe wird erst mit der Regel gespeichert. Die Liste ist nach Uhrzeiten sortiert. **Einmal überspringen** betrifft genau den nächsten Termin. Mit der Schaltfläche am Eintrag nimmst du das Überspringen für diesen Tag zurück.
* Zeitpläne benötigen eine laufende App. Nach einer Unterbrechung der laufenden App erscheinen verpasste Termine im Verlauf und werden nicht nachgeholt. Für wiederkehrende Zeitpläne berücksichtigt die Liste dabei heute und die sieben vorigen Tage.
* Unter **Automatisierung → Regeln** kannst du ein Profil für die Anmeldung hinterlegen. Aktiviere dafür den Windows-Autostart. Bei Windows-Monitoren bestätigst du das Anmeldeprofil innerhalb einer Minute. Das gilt auch bei abgeschalteter Rückfrage für direkte Wechsel. Die Automatik bleibt dabei gesperrt. Für ein Profil beim Herunterfahren muss DDCFlow noch laufen und die Automatik für die Sitzung freigegeben sein.
* **Changelog** enthält die durchsuchbare Änderungsliste. Unter **Einstellungen** kannst du das Farbschema und die Sprache ändern. „Sprachordner öffnen“ und „Neu laden“ erzeugen im Unterordner `language` des Konfigurationsordners eine Vorlage. Kopiere `en.json` unter einem neuen Sprachkürzel, etwa `it.json`. Behalte Schlüssel und Platzhalter bei und lade die Sprachen neu.

* Unter **Steuerung → Monitorgruppen** kannst du prüfen, welche Zeitpläne, Mausradaktionen und Mittelklickbelegungen eine Gruppe verwenden. Ändere oder entferne Belegungen vor dem Löschen, auch wenn sie gerade ausgeschaltet sind. Nach dem bestätigten Löschen sind betroffene Zeitpläne deaktiviert und der Helligkeitsabgleich mit dieser Gruppe endet.

### Einen Monitor ein- oder ausschalten

1. Öffne **Einstellungen → Energiesteuerung**. Schalte **Energiesteuerung erlauben** nur für den gewünschten Monitor ein. Die Freigabe ist anfangs für alle Monitore aus.
2. Wähle unter **Monitore** die passende Kachel. Öffne **⏻** neben der Uhr und wähle **Einschalten**, **Standby**, **Ausschalten** oder **Status abfragen**. Die Statusabfrage liest nur. Das Menü führt auch direkt zu den Energieeinstellungen.
3. Prüfe vor Standby und Ausschalten Nummer, Name und Modell in der Rückfrage. Mit **Esc** brichst du ab.

**Wichtig** · Standby und Ausschalten können die DDC/CI-Verbindung trennen. Halte die Taste am Monitor erreichbar, besonders beim letzten aktiven Bildschirm. Ein gesendeter Befehl bestätigt den Zustand erst, wenn der Monitor ihn zurückmeldet. Die Tür mit Pfeil im Schnellmenü beendet nur DDCFlow.

Du kannst das Symbol mit **Tab** ansteuern. Öffne das Menü mit **Enter** oder der Leertaste, wähle mit den Pfeiltasten und bestätige mit **Enter**. In der Rückfrage ist **Abbrechen** vorausgewählt. Die Rückfrage vor Standby und Ausschalten bleibt unabhängig von der Bestätigung für Eingangswechsel aktiv. Wenn du die Energiesteuerung deaktivierst, entfällt auch die Freigabe für externe Standby- und Ausschaltbefehle. Nach dem Wiederherstellen einer Sicherung prüfst du beide Freigaben neu.

Für die Befehlszeile brauchst du eine eindeutige Nummer, einen Namen oder ein Modell. Verwende pro Aufruf genau ein Ziel und einen Befehl. **DDCFlow zeigt das Ergebnis im Fenster an.** Bei Windows-Monitoren musst du für Änderungen die Automatik in der laufenden Sitzung freigeben. Standby und Ausschalten erfordern außerdem den zweiten Schalter beim jeweiligen Monitor. Bestätige jede externe Änderung in DDCFlow. Ein Kaltstart erteilt keine Freigabe.

| Befehl für die installierte App | Wirkung |
| --- | --- |
| `DDCFlow.exe 1 power status` | Den aktuellen Energiezustand auslesen. |
| `DDCFlow.exe 1 power on` | Einschalten anfordern, falls der Monitor noch antwortet. |
| `DDCFlow.exe 1 power standby` | Standby anfordern. |
| `DDCFlow.exe 1 power off` | Ausschalten anfordern. |

Bei Leerzeichen setze das Ziel in Anführungszeichen, etwa `DDCFlow.exe "Vela 24" power status` in der Simulation. Nummern können nach dem Umstecken wechseln. Prüfe das angezeigte Ziel. Befehlszeilen können im Verlauf deiner Shell stehen. Verwende für Beispiele nur erfundene Namen.

Jeder Befehl fordert einen festen Zustand an. Meldet der Monitor diesen Zustand bereits, bleibt er unverändert. Gruppen, `all`, Umschalten zwischen Zuständen, Zeitpläne und Stream Deck sind für Energieaktionen nicht verfügbar. Im Lesemodus bleibt die Statusabfrage möglich.

DDCFlow prüft vor einer Änderung die Antwort und die gemeldeten Energieoptionen des Monitors. Fehlt die Unterstützung, scheitert die Abfrage oder ändert sich die Zuordnung, bricht DDCFlow ab. Nach dem Senden wird der Zustand einmal ausgelesen. Bleibt die Bestätigung aus, prüfe den Monitor vor Ort. DDCFlow wiederholt den Schreibvorgang nicht automatisch.

**In der Simulation ausprobieren** · Die ersten drei Beispielmonitore bleiben nach dem Ausschalten erreichbar. Beim vierten Monitor fällt die Verbindung nach dem Ausschalten aus. Wähle diesen Monitor und unter **Einstellungen → Betriebsart → Lesetest** den **Normalbetrieb**, um das Einschalten am Gerät nachzustellen.

### Regeln

* Unter **Automatisierung → Regeln** pausierst du eine Programmregel mit dem Schalter. Der Stift öffnet die Bearbeitung. Der Papierkorb fragt vor dem Löschen nach.
* Beim Ausschalten des Helligkeitsabgleichs bleiben die gewählte Quelle und Gruppe erhalten. Mit freigegebener Automatik übernimmt die Zielgruppe beim Start des Abgleichs den Wert der Quelle. Eine abweichende Helligkeit am Ziel bleibt bis zur nächsten Änderung der Quelle oder einem Neustart des Abgleichs erhalten.

### Verlauf

Öffne **Verlauf** in der Seitenleiste für alle Monitore. Über das **Uhrsymbol neben dem Monitornamen** in der Übersicht siehst du direkt die Wertänderungen dieses Monitors. Oben rechts kannst du den Monitor wechseln oder wieder **Alle Monitore** auswählen.

* **Alle** zeigt Wertänderungen und Automatisierungen gemeinsam, die neuesten zuerst.
* **Werteänderungen** zeigt die letzten 100 erfolgreichen Änderungen an Helligkeit, Kontrast und Lautstärke mit Datum, Uhrzeit, Monitor, bisherigem und neuem Wert sowie Auslöser. Ein Strich steht für einen unbekannten Ausgangswert. Über **Alle Werte** kannst du nach einer Einstellung filtern.
* **Automatisierungen** enthält die bisherigen 100 Vorgänge mit ihrem Ergebnis. Ein laufender Auftrag bleibt bis zur Rückmeldung offen. Bei einem Eingangswechsel bedeutet **Ausgeführt**, dass der Befehl erfolgreich gesendet wurde. Ob am neuen Eingang ein Bildsignal anliegt, kann DDCFlow dabei nicht prüfen. Ältere Einträge ohne Monitorzuordnung findest du unter **Alle Monitore**.

Klicke unter **Alle** oder **Werteänderungen** auf den vorherigen Prozentwert links vom Pfeil. Prüfe in der Rückfrage direkt im Hauptfenster den Monitor, die Einstellung und den Zielwert. Ein Klick auf **Bestätigen** startet die Wiederherstellung. **Abbrechen** oder die Esc-Taste schließen die Rückfrage ohne Änderung. Wenn die Änderung erfolgreich war, erscheint sie als neuer Eintrag **Wiederherstellung**. Wenn du die Helligkeit einer Abgleichquelle änderst, kann deren Gruppe den Wert beim nächsten Abgleich übernehmen.

Bei fehlendem Monitor, nicht verfügbarem Regler, gesperrter Bedienung oder bereits angezeigtem Zielwert ist die Schaltfläche deaktiviert.

Das Mausrad wirkt sofort. Nach 1,5 Sekunden Pause fasst DDCFlow die Schritte je Monitor und Einstellung zusammen. Wenn du von 50 auf 65 Prozent und zurück auf 50 scrollst, entsteht kein Eintrag. Das Einlesen der Monitore und die Diagnose erzeugen ebenfalls keine Einträge.

Der Verlauf bleibt lokal für Simulation und Windows-Monitore getrennt gespeichert. **Werteverlauf löschen** entfernt nach Bestätigung die Wertänderungen aller Monitore der aktuellen Betriebsart, auch bei gesetztem Filter. Die Automatisierungen und vorhandene Sicherungen bleiben erhalten.

### Texte kopieren

Klicke mit der rechten Maustaste auf einen Diagnosewert, einen Anschlusscode, einen Eintrag im Changelog oder eine Meldung und wähle **Kopieren**. Eine Seriennummer musst du vorher über das Auge einblenden. Prüfe persönliche Daten wie Seriennummern und Speicherpfade vor dem Weitergeben. In Eingabefeldern markierst du mit Strg+A den gesamten Text.

Für Profil-, Gruppen-, Monitor-, Eingangs- und Zeitplannamen stehen jeweils 64 Zeichen zur Verfügung. Beim XML-Import sind es 48 Zeichen pro Profilname. Ein EXE-Dateiname darf einschließlich der Endung 96 Zeichen haben. Prüfe bei langen eingefügten Namen den übernommenen Text. Für ein Profil brauchst du einen eindeutigen Namen und mindestens einen zugewiesenen Eingang oder Monitorwert. Der Dialog erklärt dir direkt über **Speichern**, was noch fehlt. Zu lange Zahlen, Datumsangaben, Zeiten, Codes und EXE-Dateinamen werden beim Einfügen abgewiesen. Der vorherige Inhalt bleibt erhalten.

### Laufende Programme auswählen

Öffne **Automatisierung → Regeln → Neue Regel → Durchsuchen**. Gib einen Teil des EXE-Namens ein, beispielsweise `studio`. **Mit Fenster** zeigt Programme mit einem Fenster, **Hintergrund** die übrigen Prozesse. Auch bei mehreren Instanzen erscheint jeder EXE-Name nur einmal. Über den kreisförmigen Pfeil oder mit **F5** aktualisierst du die Liste.

Klicke auf eine Zeile oder nutze im Suchfeld die Pfeiltasten und **Eingabe**. Mit **Bild auf** und **Bild ab** blätterst du. **Esc** führt zum unveränderten Entwurf zurück. Du kannst einen EXE-Namen auch von Hand eintragen. Wähle das Profil für den Start oder das Maximieren und bei Bedarf ein weiteres Profil für das Beenden oder Wiederherstellen. Erst **Speichern** übernimmt die Regel. Die Suche läuft lokal. Die Regel enthält nur den gewählten EXE-Namen, keine Fenstertitel oder Dateipfade.

### Urlaubsmodus und Einzeltermine

Unter **Automatisierung → Urlaubsmodus** wählst du zuerst den ersten, dann den letzten freien Tag. **Bis einschließlich** zählt noch zum Urlaub. Für einen einzigen freien Tag wählst du zweimal dasselbe Datum. Mit einem Klick auf den Monatsnamen öffnest du die Jahresübersicht. Wähle den gewünschten Monat und bei Bedarf **Ganzer Monat**. Alternativ kannst du die Daten in der deutschen Oberfläche als **TT.MM.JJJJ** eingeben.

Prüfe den angezeigten Tag für die Fortsetzung und klicke auf **Speichern**. Zeitpläne, Programmregeln, Sitzungsprofile und der automatische Helligkeitsabgleich pausieren während dieses Zeitraums. **Bearbeiten** öffnet den gespeicherten Zeitraum. Mit **Entfernen** beendest du die Pause. Bei **Neuer Zeitplan → Einmalig** öffnet das Kalendersymbol die Tagesauswahl.

### Sonnenzeiten

Wähle **Sonnenaufgang** oder **Sonnenuntergang** und dann **Ort auswählen**. Die Suche läuft offline mit einer Auswahl von [GeoNames](https://www.geonames.org/export/) unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Sie enthält gerundete Ortsmittelpunkte für Deutschland, Österreich, die Schweiz, Luxemburg und Liechtenstein sowie größere Städte und Hauptstädte weltweit. Fehlt dein Ort, kannst du ungefähre Koordinaten selbst eintragen. Für Westen und Süden gelten negative Werte.

Der gespeicherte Standort gilt für alle Sonnenzeiten. Die Berechnung verwendet die Ortszeit von Windows. Ein negativer Versatz zieht den Termin vor. Suchbegriffe werden weder übertragen noch in der Konfiguration gespeichert. Der gewählte Breiten- und Längengrad kann in einer Sicherung enthalten sein.

## Daten und Sicherungen

Unter **Einstellungen → Speicherverwaltung** siehst du die aktive Datei. **Konfigurationsordner öffnen** zeigt ihren Ordner im Explorer.

| Speicherort | Windows-Monitore | Simulation |
| --- | --- | --- |
| Benutzerordner | `%APPDATA%\DDCFlow\Settings.json` | `%APPDATA%\DDCFlow\simulator.json` |
| Portabel neben der EXE | `DDCFlow.data\Settings.json` | `DDCFlow.data\simulator.json` |

Schalte **Portablen Modus verwenden** um und prüfe den Zielordner. **Aktuelle übernehmen** kopiert deine Einstellungen und Profile. **Vorhandene laden** öffnet die bereits dort gespeicherten Einstellungen der aktuellen Betriebsart. Vor dem Ersetzen sichert DDCFlow die bisherigen Dateien am Ziel unter `backups`. Behandle die Dateien und alle Sicherungen vertraulich. Sie können Namen, Zuordnungen, lokale Kennungen, Kürzel, Regeln, Standort und Verlauf enthalten.

Beim Wiederherstellen einer kompatiblen DDCFlow-JSON-Sicherung kannst du Geräte neu zuordnen. DDCFlow sichert die aktuelle Konfiguration und erhält den lokalen Verlauf. Die Übernahme der Automatisierungen ist in der Vorschau standardmäßig ausgeschaltet. Lokale API, globale Tastenkürzel und globale Mausradsteuerung bleiben deaktiviert. Der XML-Import unter **Profile** unterstützt reine Eingangswechsel aus ClickMonitorDDC. Wähle die Datei und prüfe die Zielmonitore. Nummern allein reichen für eine automatische Zuordnung nicht aus. Bereits vorhandene Belegungen sind abgewählt. Ungeeignete Befehle erscheinen mit einem Hinweis. Korrigiere doppelte Profilnamen und prüfe die Auswahl vor dem Import. Das Speichern der neuen Profile schaltet keine Eingänge um.

Seriennummern sind unter **Eingänge** und **Diagnose** verdeckt. Das Augensymbol zeigt sie auf Wunsch bis zum Wechsel der Ansicht. Klappe unter **Diagnose** am Ende der Tabelle **Bericht ohne Seriennummern und Geräte-IDs** auf. Erst **Kopieren** legt den angezeigten Text in die Zwischenablage. Prüfe vor dem Weitergeben die Auflösung, Funktionscodes, Messwerte und möglichen Fehlernummern. Der Bericht lässt Seriennummern, Gerätekennungen, eigene Namen, Zugriffsschlüssel und herstellerspezifische Codes aus. Die Antwort des API-Tests kann eigene Namen enthalten.

## Lokale Anbindung

* `--check-ddc` führt bei geschlossener Vorschau eine reine Leseprüfung der Windows-Monitore aus. Bei umgeleiteter Ausgabe erhältst du nur Summen und Zeiten. Keine Monitorwerte werden in Dateien geschrieben.
* `--sandbox` öffnet eine isolierte Simulation ohne gespeicherte Einstellungen. `--tray` startet im Infobereich. `--diagnose` öffnet die Diagnose. `--profile "Notebook"` ruft das gleichnamige Beispielprofil auf. Die Argumente `1 b 50` setzen die Helligkeit von Monitor 1 auf 50 Prozent. Befehle an eine laufende Instanz betreffen deren aktuelle Betriebsart.
* Aktiviere **Lokalen Zugriff erlauben** nur, wenn du diese Funktion brauchst. Programme unter deinem Windows-Konto können dann Namen und Monitorwerte abfragen sowie gespeicherte Profile anfordern. **API-Test öffnen** startet ein separates Testfenster. Eine angenommene Anfrage kann noch auf deine Bestätigung in DDCFlow warten. Beim API-Test und bei Profilbefehlen oder Desktopverknüpfungen an die laufende App mit Windows-Monitoren bestätigst du die Ziele einmal in DDCFlow. Das gilt auch bei abgeschalteter allgemeiner Rückfrage. `--sandbox --api-test` verwendet ausschließlich erfundene Antworten.
* Das separate ZIP für Stream Deck enthält ein natives Zusatzmodul. Die Vorschau muss laufen und die lokale API muss aktiviert sein. Die erste Betätigung wählt das erste Profil. Halte die Taste mindestens 0,75 Sekunden, um zum nächsten Profil zu gelangen. Ein kurzer Druck fordert das gewählte Profil an. Die Bestätigung in DDCFlow bleibt wirksam. Die Anzeige am Gerät bestätigt höchstens die Annahme der Anfrage.

[Änderungen](CHANGELOG.md) · [Lizenz](LICENSE) · [Drittsoftware](licenses/Dependencies.md) · [Symbole](licenses/Lucide.txt)
