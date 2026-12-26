**Ein Profil wechselt alle Bildschirme vom PC zum Notebook.** Mit DDCFlow für Windows 10 und 11 (x64) kannst du außerdem Helligkeit, Kontrast und Lautstärke direkt am Rechner regeln, soweit deine Monitore DDC/CI unterstützen.

### Neu in DDCFlow 0.4.0

- **Profile und Schnellwechsel** · Lege pro Monitor einen Eingang fest und wechsle über das Hauptfenster oder das Symbol im Infobereich.
- **Verlauf mit Wiederherstellung** · Das Uhrsymbol öffnet die letzten Änderungen am gewählten Monitor. Klicke einen früheren Wert an und bestätige einmal, um ihn wiederherzustellen. DDCFlow speichert bis zu 100 Änderungen und bündelt Mausradschritte nach 1,5 Sekunden Pause.
- **Fenster und Skalierung** · Größe, Position und Maximierung bleiben erhalten. Fehlt der bisherige Bildschirm, öffnet sich die App im verfügbaren Arbeitsbereich.
- **Diagnose und Zeitpläne** · Lies unterstützte Werte aus oder plane Änderungen für eine Uhrzeit, Sonnenaufgang oder Sonnenuntergang.

### Welche Datei brauche ich?

| Download | Verwendung |
| --- | --- |
| [Windows-Setup](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0-Setup-x64.exe) | Empfohlen für die Installation mit Startmenüeintrag und optionalem Autostart. |
| [App als ZIP](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0.zip) | Komplett entpacken und starten. Handbuch und Lizenzhinweise liegen bei. Einstellungen landen zunächst im Benutzerordner. |
| [Stream Deck](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0-StreamDeck.zip) | Optionales Modul für Stream Deck ab Version 7.1. Benötigt die laufende App mit aktiviertem lokalem Zugriff. |
| [Einzelne EXE](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0.exe) | Direktstart ohne Begleitdateien. |
| [SHA-256](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0-SHA256SUMS.txt) | Prüfsummen aller vier Downloads. |

**Teststand für 0.4.0** · Wir haben diese Version unter Windows 11 (x64) mit simulierten Monitoren getestet. Tests unter Windows 10, mit echten Monitoren bei unterschiedlicher Skalierung, mit Dockingstationen und mit einem physischen Stream Deck stehen noch aus. Auch ein vollständiger Test mit der Windows-Sprachausgabe ist noch offen.

**Vor dem Start** · App und Setup sind nicht digital signiert. Vergleiche die SHA-256-Prüfsumme deines Downloads mit der [Prüfsummenliste](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0-SHA256SUMS.txt). Bei einer Abweichung starte die Datei nicht.

[Quellcode als ZIP · v0.4.0](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.4.0.zip) · [Abhängigkeiten und Build-Anleitung](https://github.com/DokuKaefer/DDCFlow/blob/main/docs/SOURCES-0.4.0.md) · [Lizenzen der Laufzeitbibliotheken](https://github.com/DokuKaefer/DDCFlow/blob/main/licenses/Runtime-0.4.0.txt)

### Umstieg von 0.3.15

Beende DDCFlow über den Infobereich. Das Setup erkennt deine bisherige Installation. Die Einstellungen bleiben erhalten. App und Setup heißen jetzt **DDCFlow**. Erstelle eigene Profilverknüpfungen nach der Aktualisierung neu, weil die installierte Datei nun `DDCFlow.exe` heißt.

> [!IMPORTANT]
> **DDCFlow wurde mit KI-Unterstützung entwickelt.** Ein unabhängiges Sicherheitsaudit liegt nicht vor. Wir empfehlen, die Funktionen zunächst in der Simulation auszuprobieren. Prüfe vor dem ersten Eingangswechsel, wie du den bisherigen Anschluss am Monitor manuell wieder auswählst. Bei einem Eingang ohne Signal kann der Bildschirm dunkel bleiben.

[Alle Änderungen](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.0/CHANGELOG.md) · [Erste Schritte](https://github.com/DokuKaefer/DDCFlow/blob/main/README.md#erste-schritte) · [Handbuch](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.0/GUIDE.md) · [English](https://github.com/DokuKaefer/DDCFlow/blob/main/README.en.md)
