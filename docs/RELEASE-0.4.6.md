Mit DDCFlow 0.4.6 findest du die Einstellungen für deine Windows-Monitore unter `%APPDATA%\DDCFlow\Settings.json`. Im portablen Modus liegt die Datei in `DDCFlow.data` neben der EXE. Die Simulation behält ihre eigene `simulator.json`.

### So aktualisierst du DDCFlow

1. Beende die bisherige Version über das Symbol im Infobereich.
2. Starte das neue Setup. Bei einer portablen Installation entpackst du die ZIP in denselben Ordner und passt deine Verknüpfungen an `DDCFlow-0.4.6.exe` an.
3. Starte DDCFlow. Die App sichert deine bisherigen Einstellungen und Profile und übernimmt sie automatisch. Den aktiven Pfad siehst du unter **Einstellungen → Speicherverwaltung**.

Du musst keine Dateien verschieben. Auch wenn du `windows.json` schon in den neuen Ordner kopiert hast, verwendet DDCFlow die aktive Datei aus dem bisherigen Ordner. Eine gültige `Settings.json` im aktuellen Format hat Vorrang. Die bisherigen Dateien bleiben erhalten. Unter **Einstellungen → Sicherungen öffnen** findest du die Sicherung im Ordner `before-migration-…`.

### Welche Datei brauche ich?

| Download | Verwendung |
| --- | --- |
| [Windows-Setup](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.6/DDCFlow-0.4.6-Setup-x64.exe) | Empfohlen für die Installation mit Startmenüeintrag und optionalem Autostart. |
| [App als ZIP](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.6/DDCFlow-0.4.6.zip) | Komplett entpacken und starten. Handbuch und Lizenzhinweise liegen bei. Einstellungen landen zunächst im Benutzerordner. |
| [Stream Deck](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.6/DDCFlow-0.4.6-StreamDeck.zip) | Optionales Modul für Stream Deck ab Version 7.1. Benötigt die laufende App mit aktiviertem lokalem Zugriff. |
| [Einzelne EXE](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.6/DDCFlow-0.4.6.exe) | Direktstart ohne Begleitdateien. |
| [SHA-256](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.6/DDCFlow-0.4.6-SHA256SUMS.txt) | Prüfsummen aller vier Downloads. |

**Teststand für 0.4.6** · Wir haben diese Version unter Windows 11 (x64) mit simulierten Monitoren getestet. Tests unter Windows 10, mit echten Monitoren bei unterschiedlicher Skalierung, mit Dockingstationen und mit einem physischen Stream Deck stehen noch aus. Auch ein vollständiger Test mit der Windows-Sprachausgabe ist noch offen.

**Vor dem Start** · App und Setup sind nicht digital signiert. Vergleiche die SHA-256-Prüfsumme deines Downloads mit der [Prüfsummenliste](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.6/DDCFlow-0.4.6-SHA256SUMS.txt). Bei einer Abweichung starte die Datei nicht.

[Quellcode als ZIP · v0.4.6](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.4.6.zip) · [Abhängigkeiten und Build-Anleitung](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.6/docs/SOURCES-0.4.6.md) · [Lizenzen der Laufzeitbibliotheken](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.6/licenses/Runtime-0.4.6.txt)

Beim direkten Wechsel von 0.3.15 mit dem Setup erstelle deine Profilverknüpfungen neu. Die installierte Datei heißt seit 0.4.0 `DDCFlow.exe`.

> [!IMPORTANT]
> **DDCFlow wurde mit KI-Unterstützung entwickelt.** Ein unabhängiges Sicherheitsaudit liegt nicht vor. Wir empfehlen, die Funktionen zunächst in der Simulation auszuprobieren. Prüfe vor dem ersten Eingangswechsel, wie du den bisherigen Anschluss am Monitor manuell wieder auswählst. Bei einem Eingang ohne Signal kann der Bildschirm dunkel bleiben.

[Alle Änderungen](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.6/CHANGELOG.md) · [Erste Schritte](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.6/README.de.md#erste-schritte) · [Handbuch](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.6/GUIDE.md) · [English](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.6/README.md)
