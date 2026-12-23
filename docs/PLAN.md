# Funktionsumfang und nächste Schritte

„Funktionsfähig“ bezeichnet eine direkt nutzbare Funktion der Vorschau. „Nur simuliert“ bedeutet, dass die Bedienung mit erfundenen Geräten und flüchtigen Daten funktioniert. „Offen“ bezeichnet Arbeit für spätere Etappen.

| Bereich | Stand | Umfang der Vorschau |
| --- | --- | --- |
| Verschiebbares Fenster und Skalierung | funktionsfähig | Bleibt bei Fokusverlust offen, mit Mindestgröße |
| Auswahl und Anordnung | funktionsfähig | Aus Rechtecken der virtuellen Arbeitsfläche berechnet, auch mit negativem Ursprung und Einzelansicht |
| Sprache und lokale Tastaturbedienung | funktionsfähig | Deutsch und Englisch, Tab, Ziffern, Pfeiltasten und sichtbarer Fokus |
| Tray-Grundfunktionen | funktionsfähig | Ein Symbol, Ausblenden, Öffnen und Beenden |
| Monitorliste, Modell, Auflösung und DDC/CI | nur simuliert | Vier Geräte mit festen Testkennungen |
| Eingangswechsel, Helligkeit, Kontrast und Lautstärke | nur simuliert | Pro Gerät, ohne Zugriff auf Hardware |
| Schnellwechsel und Ausnahmen | nur simuliert | Zwei feste Profile und Ausnahme für Monitor 4 |
| Lesefehler, Wiederholungen und Eingangslisten | nur simuliert | Drei Tests, Detailtexte und zuletzt bekannte Werte |
| Gerätesuche, stabile Zuordnung und Hotplug unter Windows | offen | Keine EDID- oder DDC-Abfragen |
| Benutzerprofile, Gruppen, Sicherungen und Migration | offen | Keine dauerhafte Speicherung |
| Zusätzliche Tray-Symbole, Mausrad, OSD und globale Tastenkürzel | offen | Keine Registrierung im Betriebssystem |
| Automatisierungen, Zeitpläne und Sperren | offen | Keine Hintergrundaktionen auf Geräte |
| Diagnose, VCP-Explorer und ClickMonitorDDC-Import | offen | Keine echten Diagnosedaten |
| Desktopverknüpfungen, CLI, lokale API und Stream Deck | offen | Keine externen Steuerzugänge |
| Portable ZIP, Setup und Aktualisierung | offen | Lokale EXE ohne Installation |

## Reihenfolge

1. **Nur lesen.** Ein Windows-Modul ermittelt zunächst die Topologie. Physische Ausgänge und Modellmerkmale dienen der Zuordnung, wechselnde Bildschirmnummern allein reichen dafür nicht. Mehrdeutige Zuordnungen sperren. Nur explizit angeforderte Lesevorgänge über die Warteschlange ausführen. Beim Umstecken veraltete Antworten verwerfen. Ein Testbackend soll jeden Schreibversuch in dieser Phase als Fehler melden.
2. **Gezielte Hardwaretests.** Erst nach Freigabe ein eindeutig zugeordnetes Gerät und einen einzelnen Wert prüfen. Vorher Rückweg, aktiven Eingang und einen erreichbaren Alternativzugang klären. Nur Lesevorgänge wiederholen. Teilerfolge pro Gerät anzeigen.
3. **Profile und Übernahme.** Eigene Speicherung mit Versionsschema. Bestehende Daten erst nach ausdrücklicher Auswahl als Kopie prüfen, Zuordnungen zeigen und Änderungen getrennt bestätigen. Die bisherige Konfiguration intakt lassen.
4. **Alltag und Diagnose.** Tray und Mausrad erweitern, danach Tastenkürzel, Automatisierungen, Zeitpläne, VCP-Diagnose und ClickMonitorDDC-Import einzeln absichern.
5. **Anbindungen und Verteilung.** CLI, lokale API und Stream Deck getrennt planen. Danach portable ZIP und Setup mit vollständigen Lizenzhinweisen und reproduzierbarer Paketprüfung vorbereiten.

Eine öffentliche Freigabe ist eine separate Entscheidung. Zuvor bleiben Kontosichtbarkeit, abschließende Lizenzprüfung, Impressum, Produktname und ein erneuter Datenschutzcheck einschließlich Historie, Tags und Paketen zu klären.
