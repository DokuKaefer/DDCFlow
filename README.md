# DDCFlow · Rust-Vorschau

Mit DDCFlow wählst du Monitore in ihrer Windows-Anordnung aus, wechselst Eingänge und regelst Helligkeit, Kontrast und Lautstärke. Die Vorschau läuft auf Windows 10 und 11 x64. Die Titelleiste trägt den Zusatz „Rust-Vorschau“.

## Start

Starte **DDCFlow-Rust-0.3.1.exe**. Bei einer ZIP-Datei entpackst du zuerst den gesamten Inhalt in einen eigenen Ordner. Wenn schon eine Rust-Vorschau geöffnet ist, beende sie über das Symbol im Infobereich, bevor du diese Datei startest. Eine laufende Vorschau kann sonst den zweiten Start übernehmen.

DDCFlow merkt sich, ob du **Windows-Monitore** oder die **Simulation** gewählt hast. Nach einer direkten Übernahme deiner Einstellungen startet DDCFlow mit deinen Windows-Monitoren im Lesemodus. „Nur lesen“ in der Seitenleiste führt direkt zur Betriebsart.

Ohne gespeicherte Auswahl startet die Simulation. Du erkennst sie an „Demo“ unter Changelog. Die Eingänge und Regler ändern dort nur Testwerte. Auch die Diagnose liefert in diesem Modus sofort Beispieldaten.

### Vorhandene Einstellungen übernehmen

Beende die Rust-Vorschau vor der direkten Übernahme. Führe im entpackten Ordner in PowerShell einmal `.\DDCFlow-Rust-0.3.1.exe --import-settings` aus. DDCFlow liest die vorhandene lokale DDCFlow-Konfiguration im Windows-Benutzerordner und ersetzt die Windows-Einstellungen der Vorschau. Die Quelldatei bleibt unverändert. Starte die EXE anschließend normal.

* Vor dem Ersetzen sichert DDCFlow die vorhandenen Rust-Konfigurationen im eigenen Unterordner `backups`. Du erreichst ihn unter **Einstellungen → Sicherungen öffnen**. Die Simulation bleibt separat nutzbar. Wiederhole die Übernahme nur, wenn du die Windows-Einstellungen erneut ersetzen möchtest.
* Die Übernahme umfasst Monitor- und Eingangsnamen, Profile, Favoriten, gespeicherte Tastenkombinationen, Gruppen, Mausrad, Bildschirmanzeige, Zeitpläne und Regeln. Prüfe vor dem Freigeben der Steuerung alle Ziele und aktiven Regeln. Die lokale API, die Registrierung globaler Profilkürzel und der Windows-Autostart werden durch die Übernahme nicht eingeschaltet.
* Für eine andere Datei verwende in der gewünschten Betriebsart **Einstellungen → JSON importieren**. Du kannst die Zuordnungen vor dem Speichern prüfen.

### Windows-Monitore einlesen

1. Wähle in der Simulation **Windows-Monitore** in der Seitenleiste oder gehe zu **Einstellungen → Betriebsart → Windows-Monitore nur einlesen**. Die Erkennung fragt die angeschlossenen Geräte über Windows und DDC/CI ab. Bei bekannten Monitoren fragt DDCFlow beim Start die aktuellen Werte ab und verwendet die gespeicherte Anschlussliste. Mit **Neu einlesen** kannst du auch die Anschlüsse erneut abfragen. Das kann je nach Monitor und Adapter dauern.
2. Unter **Diagnose** wählst du einen Monitor. **Schnellprüfung** fragt die Funktionsliste und die vier Grundwerte ab. **Alle auslesen** ergänzt unterstützte, lesbare Einzelwerte aus der gemeldeten Liste. Abbrechen beendet weitere Abfragen nach dem laufenden Geräteaufruf. Ein Strich steht für einen fehlenden oder ungültigen Wert. Einzelabfragen akzeptieren zum Beispiel `0x60` oder die Dezimalzahl `96`.
3. Erst **Steuerung freigeben** erlaubt echte Änderungen. Prüfe vorher Zuordnungen, laufende Regeln und Zeitpläne. Ein Eingang ohne Signal kann den Bildschirm dunkel lassen. Mit dem Lesemodus oder dem Beenden endet die Freigabe. Nach einem Neustart im Windows-Modus ist die Steuerung wieder gesperrt.

### Bedienung

* Unter **Monitore** zeigen die Kacheln den aktiven Eingang. Eine Auswahl in der Liste bereitet den Wechsel vor. **Umschalten** führt ihn aus. In der Übersicht wählen die Zifferntasten einen Monitor. Mit Tab und Umschalt+Tab wechselst du den Fokus. Pfeiltasten bewegen Regler und die Auswahl in geöffneten Listen. Eingabe bestätigt, Escape schließt die Liste.
* Unter **Profile** kannst du Eingänge je Monitor festlegen, einzelne Bildschirme auslassen, Favoriten setzen und Kürzel vergeben. Gibt es noch keine Profile, lassen sich Vorlagen aus gemeinsamen Eingängen oder die aktuelle Belegung übernehmen. Speichern löst keinen Wechsel aus. Beim Löschen kannst du über **Zurück** die Bearbeitung fortsetzen. Zugehörige Zeitpläne werden beim Löschen deaktiviert. Ein Desktoplink ruft das Profil über seine Kennung auf.
* Unter **Eingänge** vergibst du Bildschirmnamen und eigene Bezeichnungen für Anschlüsse. Manuelle Eingänge kannst du entfernen, solange sie kein Profil verwendet und der Monitor sie weder meldet noch gerade nutzt.
* Ein Linksklick auf das Hauptsymbol im Infobereich öffnet das Fenster. Ein Rechtsklick öffnet die Schnellsteuerung. Dort findest du Regler, Eingänge, Favoriten und gegebenenfalls den nächsten Termin. Mit der Nadel bleibt das Menü offen.
* Unter **Steuerung** konfigurierst du Mausrad, Mittelklick, Monitorgruppen, Zahlensymbole und Bildschirmanzeige. Globale Belegungen wirken auch in anderen Anwendungen.
* Unter **Automatisierung** findest du Zeitpläne, Regeln für Programme und den Helligkeitsabgleich. Für Sonnenzeiten kannst du ungefähre Koordinaten eintragen. Die Berechnung erfolgt lokal. Eine im Abgleich neu angelegte Gruppe wird erst mit der Regel gespeichert. Zeitpläne benötigen eine laufende App. Bei der Anmeldung startet DDCFlow in der gespeicherten Betriebsart. Für reale Monitore bleibt die gesonderte Freigabe erforderlich.
* **Changelog** enthält die durchsuchbare Änderungsliste. Unter **Einstellungen** kannst du das Farbschema und die Sprache ändern. „Sprachordner öffnen“ und „Neu laden“ erzeugen im Unterordner `language` des Konfigurationsordners eine Vorlage. Kopiere `en.json` unter einem neuen Sprachkürzel, etwa `it.json`. Behalte Schlüssel und Platzhalter bei und lade die Sprachen neu.

## Daten und Sicherungen

Die Vorschau speichert Einstellungen für Simulation und Windows-Geräte getrennt. Der Konfigurationsordner lässt sich in den Einstellungen öffnen. Im portablen Modus heißt der eigene Ordner neben der EXE `DDCFlow-Rust.data`. Behandle die Dateien und alle Sicherungen vertraulich. Sie können Namen, Zuordnungen, lokale Kennungen, Kürzel, Regeln, Standort und Verlauf enthalten.

Beim Wiederherstellen einer kompatiblen DDCFlow-JSON-Sicherung kannst du Geräte neu zuordnen. DDCFlow sichert die aktuelle Konfiguration und erhält den lokalen Verlauf. Die Übernahme der Automatisierungen ist in der Vorschau standardmäßig ausgeschaltet. Lokale API, globale Tastenkürzel und globale Mausradsteuerung bleiben deaktiviert. Der XML-Import unter **Profile** unterstützt reine Eingangswechsel aus ClickMonitorDDC. Prüfe die Zielmonitore und Namen, bevor du ausgewählte Einträge speicherst.

Seriennummern sind in der Diagnose verdeckt. Das Augensymbol zeigt sie auf Wunsch bis zum Wechsel der Ansicht. Der kopierbare Diagnosebericht enthält keine Seriennummern, Gerätekennungen oder eigenen Eingangsnamen. Die Antwort des API-Tests kann eigene Namen enthalten.

## Lokale Anbindung

* `--check-ddc` führt bei geschlossener Vorschau eine reine Leseprüfung der Windows-Monitore aus. Bei umgeleiteter Ausgabe erhältst du nur Summen und Zeiten. Keine Monitorwerte werden in Dateien geschrieben.
* `--sandbox` öffnet eine isolierte Simulation ohne gespeicherte Einstellungen. `--tray` startet im Infobereich. `--diagnose` öffnet die Diagnose. `--profile "Notebook"` ruft das gleichnamige Beispielprofil auf. Die Argumente `1 b 50` setzen die Helligkeit von Monitor 1 auf 50 Prozent. Befehle an eine laufende Instanz betreffen deren aktuelle Betriebsart.
* Aktiviere **Lokalen Zugriff erlauben** nur, wenn du diese Funktion brauchst. Programme unter deinem Windows-Konto können dann Namen und Monitorwerte abfragen sowie gespeicherte Profile anfordern. **API-Test öffnen** startet ein separates Testfenster. `--sandbox --api-test` verwendet ausschließlich erfundene Antworten.
* Das separate ZIP für Stream Deck enthält ein natives Zusatzmodul. Die Vorschau muss laufen und die lokale API muss aktiviert sein. Die erste Betätigung wählt das erste Profil. Halte die Taste mindestens 0,75 Sekunden, um zum nächsten Profil zu gelangen. Ein kurzer Druck fordert das gewählte Profil an. Die Bestätigung in DDCFlow bleibt wirksam. Die Anzeige am Gerät bestätigt höchstens die Annahme der Anfrage.

[Änderungen](CHANGELOG.md) · [Lizenz](LICENSE) · [Drittsoftware](licenses/Dependencies.md) · [Symbole](licenses/Lucide.txt)
