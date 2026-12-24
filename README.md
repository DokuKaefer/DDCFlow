# DDCFlow · Rust-Vorschau

Mit DDCFlow wählst du Monitore in ihrer Windows-Anordnung aus, wechselst Eingänge und regelst Helligkeit, Kontrast und Lautstärke. Die Vorschau läuft auf Windows 10 und 11 x64. Die Titelleiste trägt den Zusatz „Rust-Vorschau“.

## Start

**Setup für Windows x64** · Öffne **DDCFlow-Rust-0.3.4-Setup-x64.exe**. Der Assistent richtet DDCFlow Rust für dein Windows-Konto mit einem eigenen Eintrag im Startmenü ein. Für den vorgeschlagenen Ordner brauchst du keine Administratorrechte. Desktopverknüpfung und Start im Infobereich bei der Anmeldung sind optional. Im Startmenü heißt das Programm **DDCFlow Rust**, im Installationsordner **DDCFlow-Rust.exe**.

Beende eine laufende Rust-Vorschau vor dem Update über den Infobereich. Mit demselben Setup kannst du die Installation reparieren oder in einen leeren Ordner verschieben. Bei portabler Speicherung aktualisierst du im bisherigen Ordner. Eigene Profilverknüpfungen nach einem Umzug neu erstellen. Die Deinstallation über die Windows-Einstellungen lässt deine Konfiguration und Sicherungen bestehen.

**Direkt starten** · Starte **DDCFlow-Rust-0.3.4.exe**. Bei einer ZIP-Datei entpackst du zuerst den gesamten Inhalt in einen eigenen Ordner. Wenn schon eine Rust-Vorschau geöffnet ist, beende sie über das Symbol im Infobereich, bevor du diese Datei startest. Eine laufende Vorschau kann sonst den zweiten Start übernehmen.

DDCFlow merkt sich, ob du **Windows-Monitore** oder die **Simulation** gewählt hast. Im Windows-Modus beginnt der normale Start mit der **Direktsteuerung**. Ein Klick auf den Modus in der Seitenleiste führt zu **Einstellungen → Betriebsart**. Dort schaltest du auf **Nur lesen** oder gibst die Automatik für die Sitzung frei.

Ohne gespeicherte Auswahl startet die Simulation. Du erkennst sie an „Demo“ unter Changelog. Die Eingänge und Regler ändern dort nur Testwerte. Auch die Diagnose liefert in diesem Modus sofort Beispieldaten.

### Vorhandene Einstellungen übernehmen

Beende die Rust-Vorschau vor der direkten Übernahme. Führe im entpackten Ordner in PowerShell einmal `.\DDCFlow-Rust-0.3.4.exe --import-settings` aus. DDCFlow liest die vorhandene lokale DDCFlow-Konfiguration im Windows-Benutzerordner und ersetzt die Windows-Einstellungen der Vorschau. Die Quelldatei bleibt unverändert. Starte die EXE anschließend normal.

* Vor dem Ersetzen sichert DDCFlow die vorhandenen Rust-Konfigurationen im eigenen Unterordner `backups`. Du erreichst ihn unter **Einstellungen → Sicherungen öffnen**. Die Simulation bleibt separat nutzbar. Wiederhole die Übernahme nur, wenn du die Windows-Einstellungen erneut ersetzen möchtest. Bei einer Installation lautet der Befehl im Installationsordner `.\DDCFlow-Rust.exe --import-settings`.
* Die Übernahme umfasst Monitor- und Eingangsnamen, Profile, Favoriten, gespeicherte Tastenkombinationen, Gruppen, Mausrad, Bildschirmanzeige, Zeitpläne und Regeln. Prüfe vor dem Freigeben der Steuerung alle Ziele und aktiven Regeln. Die lokale API, die Registrierung globaler Profilkürzel und der Windows-Autostart werden durch die Übernahme nicht eingeschaltet.
* Für eine andere Datei verwende in der gewünschten Betriebsart **Einstellungen → JSON importieren**. Du kannst die Zuordnungen vor dem Speichern prüfen.

### Windows-Monitore einlesen

1. Wähle in der Simulation **Windows-Monitore** in der Seitenleiste oder gehe zu **Einstellungen → Betriebsart → Windows-Monitore verwenden**. Die Erkennung fragt die angeschlossenen Geräte über Windows und DDC/CI ab. Bei bekannten Monitoren fragt DDCFlow beim Start die aktuellen Werte ab und verwendet die gespeicherte Anschlussliste. Mit **Neu einlesen** kannst du auch die Anschlüsse erneut abfragen. Das kann je nach Monitor und Adapter dauern.
2. Unter **Diagnose** wählst du einen Monitor. **Schnellprüfung** fragt die Funktionsliste und die vier Grundwerte ab. **Alle auslesen** ergänzt unterstützte, lesbare Einzelwerte aus der gemeldeten Liste. Abbrechen beendet weitere Abfragen nach dem laufenden Geräteaufruf. Ein Strich steht für einen fehlenden oder ungültigen Wert. Die Vorschau zum eingegebenen Code zeigt die Funktion. Mit **Auslesen** oder der Eingabetaste startest du eine Einzelabfrage. Die vier Grundwerte kannst du direkt über die Zeilen der Tabelle abrufen. Beim Wechsel zwischen Monitoren in der Diagnose bleiben ihre Ergebnisse getrennt erhalten. Bei gesperrten Codes bleibt die Schaltfläche deaktiviert. Einzelabfragen akzeptieren zum Beispiel `0x60` oder die Dezimalzahl `96`.
3. Wenn sich die Windows-Anordnung ändert, aktualisiert DDCFlow die Übersicht. Speichere oder verwirf ausstehende Änderungen zuerst und prüfe anschließend die Zuordnung. Nach einer erkannten Änderung ist die Steuerung wieder gesperrt.
4. Mit der **Direktsteuerung** kannst du Eingänge und Profile umschalten und Werte per Klick, Ziehen oder Mausrad ändern. Ein Eingang ohne Signal kann den Bildschirm dunkel lassen. Zum erneuten Freigeben nach einem Wechsel der Anordnung wähle **Direktsteuerung aktivieren**.
5. Prüfe Zuordnungen, Regeln und Zeitpläne, bevor du **Automatik freigeben** wählst. Die Freigabe gilt für die Sitzung und ermöglicht auch globale Aktionen, Desktoplinks, externe Befehle und Profilwechsel über die aktivierte lokale API. Mit **Automatik sperren** bleibt die Direktsteuerung verfügbar. **Nur lesen** sperrt beide Arten von Änderungen.
6. Für eine reine Leseprüfung beende die laufende Vorschau und starte `.\DDCFlow-Rust-0.3.4.exe --read-only`. Die Steuerung der Windows-Monitore bleibt bis zum Beenden gesperrt.

### Fenster und Skalierung

Verschiebe das Fenster zwischen Bildschirmen mit unterschiedlicher Windows-Skalierung. Schrift, Symbole, Menüs und Dialoge passen sich an. Bei wenig Platz wechseln die Regler unter die Eingangsauswahl. Scrolle für die unteren Einstellungen oder wechsle mit Tab zum nächsten Feld. Reicht die Arbeitsfläche selbst für das kleinste Fenster nicht aus, verkleinert DDCFlow den Inhalt vorübergehend. Deine Windows-Skalierung bleibt dabei unverändert.

### Bedienung

* Unter **Changelog** suchst du mit **Strg+F** in Versionsnamen und einzelnen Änderungen. **Esc** löscht die Suche und stellt die aufgeklappten Abschnitte wieder her.
* Unter **Monitore** zeigen die Kacheln den aktiven Eingang. Eine Auswahl in der Liste bereitet den Wechsel vor. **Umschalten** führt ihn aus. In der Übersicht wählen die Zifferntasten einen Monitor. Mit Tab und Umschalt+Tab wechselst du den Fokus. In der Simulation und bei freigegebener Steuerung kannst du auf die gewünschte Reglerposition klicken oder den Griff ziehen. Beim Loslassen wird der angezeigte Wert übernommen. Pfeiltasten bewegen Regler und die Auswahl in geöffneten Listen. Eingabe bestätigt, Escape schließt die Liste.
* Unter **Profile** kannst du Eingänge je Monitor festlegen, einzelne Bildschirme auslassen, Favoriten setzen und Kürzel vergeben. Gibt es noch keine Profile, lassen sich Vorlagen aus gemeinsamen Eingängen oder die aktuelle Belegung übernehmen. Speichern löst keinen Wechsel aus. Nicht verbundene Monitore bleiben im Profil, bis du ihre Zuordnung ausdrücklich entfernst und das Profil speicherst. Beim Löschen kannst du über **Zurück** die Bearbeitung fortsetzen. Zugehörige Zeitpläne werden beim Löschen deaktiviert. Ein Desktoplink ruft das Profil über seine Kennung auf.
* Unter **Eingänge** vergibst du Bildschirmnamen und eigene Bezeichnungen für Anschlüsse. Jede Monitorkarte hat eigene Änderungen. Öffne **Eingang ergänzen**, trage den Wert ein und füge ihn hinzu. Mit **Speichern** übernimmst du alle Änderungen der Karte. **Abbrechen** verwirft nur diese Karte. Manuelle Eingänge kannst du entfernen, solange sie kein Profil verwendet und der Monitor sie weder meldet noch gerade nutzt.
* Ein Linksklick auf das Hauptsymbol im Infobereich öffnet das Fenster. Ein Rechtsklick öffnet die Schnellsteuerung. Dort findest du Regler, Eingänge, Favoriten und gegebenenfalls den nächsten Termin. Mit der Nadel bleibt das Menü offen.
* Unter **Steuerung** konfigurierst du Mausrad, Mittelklick, Monitorgruppen, Zahlensymbole und Bildschirmanzeige. Globale Belegungen wirken auch in anderen Anwendungen. Die Farbwahl an einem Taskleistensymbol zeigt die markierte Farbe. Über das Reglersymbol kannst du auch einen eigenen Farbcode eingeben.
* Unter **Automatisierung** findest du Zeitpläne, Regeln für Programme und den Helligkeitsabgleich. Unter **Neuer Zeitplan** kannst du die Uhrzeit direkt eingeben oder Stunden und Minuten auswählen. Wähle die Wochentage oder einen einmaligen Termin. Die Vorschau zeigt dir, wann welche Monitore betroffen sind. Am Zeitplanregler änderst du nur den Entwurf. Die Vorschau weist auf fehlende Funktionen hin. Eine im Abgleich neu angelegte Gruppe wird erst mit der Regel gespeichert. Zeitpläne benötigen eine laufende App. Bei der Anmeldung startet DDCFlow in der gespeicherten Betriebsart. Für reale Monitore bleibt die gesonderte Freigabe erforderlich.
* **Changelog** enthält die durchsuchbare Änderungsliste. Unter **Einstellungen** kannst du das Farbschema und die Sprache ändern. „Sprachordner öffnen“ und „Neu laden“ erzeugen im Unterordner `language` des Konfigurationsordners eine Vorlage. Kopiere `en.json` unter einem neuen Sprachkürzel, etwa `it.json`. Behalte Schlüssel und Platzhalter bei und lade die Sprachen neu.

### Sonnenzeiten

Wähle **Sonnenaufgang** oder **Sonnenuntergang** und dann **Ort auswählen**. Die Suche läuft offline mit einer Auswahl von [GeoNames](https://www.geonames.org/export/) unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Sie enthält gerundete Ortsmittelpunkte für Deutschland, Österreich, die Schweiz, Luxemburg und Liechtenstein sowie größere Städte und Hauptstädte weltweit. Fehlt dein Ort, kannst du ungefähre Koordinaten selbst eintragen. Für Westen und Süden gelten negative Werte.

Der gespeicherte Standort gilt für alle Sonnenzeiten. Die Berechnung verwendet die Ortszeit von Windows. Ein negativer Versatz zieht den Termin vor. Suchbegriffe werden weder übertragen noch in der Konfiguration gespeichert. Der gewählte Breiten- und Längengrad kann in einer Sicherung enthalten sein.

## Daten und Sicherungen

Die Vorschau speichert Einstellungen für Simulation und Windows-Geräte getrennt. Der Konfigurationsordner lässt sich in den Einstellungen öffnen. Beim Wechsel des Speicherorts kannst du bereits vorhandene Einstellungen der aktuellen Betriebsart laden oder deine aktuellen Einstellungen übertragen. Vor dem Ersetzen sichert DDCFlow die bisherigen Dateien am Ziel unter `backups`. Im portablen Modus heißt der eigene Ordner neben der EXE `DDCFlow-Rust.data`. Behandle die Dateien und alle Sicherungen vertraulich. Sie können Namen, Zuordnungen, lokale Kennungen, Kürzel, Regeln, Standort und Verlauf enthalten.

Beim Wiederherstellen einer kompatiblen DDCFlow-JSON-Sicherung kannst du Geräte neu zuordnen. DDCFlow sichert die aktuelle Konfiguration und erhält den lokalen Verlauf. Die Übernahme der Automatisierungen ist in der Vorschau standardmäßig ausgeschaltet. Lokale API, globale Tastenkürzel und globale Mausradsteuerung bleiben deaktiviert. Der XML-Import unter **Profile** unterstützt reine Eingangswechsel aus ClickMonitorDDC. Prüfe die Zielmonitore und Namen, bevor du ausgewählte Einträge speicherst.

Seriennummern sind unter **Eingänge** und **Diagnose** verdeckt. Das Augensymbol zeigt sie auf Wunsch bis zum Wechsel der Ansicht. Der kopierbare Diagnosebericht enthält keine Seriennummern, Gerätekennungen oder eigenen Eingangsnamen. Die Antwort des API-Tests kann eigene Namen enthalten.

## Lokale Anbindung

* `--check-ddc` führt bei geschlossener Vorschau eine reine Leseprüfung der Windows-Monitore aus. Bei umgeleiteter Ausgabe erhältst du nur Summen und Zeiten. Keine Monitorwerte werden in Dateien geschrieben.
* `--sandbox` öffnet eine isolierte Simulation ohne gespeicherte Einstellungen. `--tray` startet im Infobereich. `--diagnose` öffnet die Diagnose. `--profile "Notebook"` ruft das gleichnamige Beispielprofil auf. Die Argumente `1 b 50` setzen die Helligkeit von Monitor 1 auf 50 Prozent. Befehle an eine laufende Instanz betreffen deren aktuelle Betriebsart.
* Aktiviere **Lokalen Zugriff erlauben** nur, wenn du diese Funktion brauchst. Programme unter deinem Windows-Konto können dann Namen und Monitorwerte abfragen sowie gespeicherte Profile anfordern. **API-Test öffnen** startet ein separates Testfenster. `--sandbox --api-test` verwendet ausschließlich erfundene Antworten.
* Das separate ZIP für Stream Deck enthält ein natives Zusatzmodul. Die Vorschau muss laufen und die lokale API muss aktiviert sein. Die erste Betätigung wählt das erste Profil. Halte die Taste mindestens 0,75 Sekunden, um zum nächsten Profil zu gelangen. Ein kurzer Druck fordert das gewählte Profil an. Die Bestätigung in DDCFlow bleibt wirksam. Die Anzeige am Gerät bestätigt höchstens die Annahme der Anfrage.

[Änderungen](CHANGELOG.md) · [Lizenz](LICENSE) · [Drittsoftware](licenses/Dependencies.md) · [Symbole](licenses/Lucide.txt)
