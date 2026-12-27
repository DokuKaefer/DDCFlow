Mit DDCFlow 0.4.4 kannst du den Energiezustand eines einzelnen Monitors steuern. Die Funktion ist anfangs für jeden Monitor ausgeschaltet.

- Aktiviere unter **Einstellungen → Energiesteuerung** den gewünschten Monitor. Unter **Monitore** öffnet **⏻** neben der Uhr die Auswahl für Einschalten, Standby, Ausschalten und die reine Statusabfrage.
- Verwende für einen eindeutigen Monitor zum Beispiel `DDCFlow.exe 1 power on`, `DDCFlow.exe 1 power standby`, `DDCFlow.exe 1 power off` oder `DDCFlow.exe 1 power status`. Die App zeigt das Ergebnis an. Für Änderungen an Windows-Monitoren gib die Automatik für die laufende Sitzung frei. Standby und Ausschalten per Befehlszeile brauchen eine weitere Freigabe für diesen Monitor.
- Die Tür mit Pfeil im Schnellmenü beendet ausschließlich DDCFlow.

**Vor Standby oder Ausschalten** prüfe das Ziel in der Rückfrage, besonders beim letzten aktiven Bildschirm. Ein gesendeter Befehl kann unbestätigt bleiben. Antwortet der Monitor danach nicht mehr über DDC/CI, musst du ihn am Gerät einschalten.

Für das Update von 0.4.3 beende DDCFlow über den Infobereich und starte das neue Setup. Deine Einstellungen und Profile bleiben erhalten. Wenn du die ZIP-Version mit portabler Speicherung nutzt, entpacke sie in denselben Ordner und passe deine Verknüpfungen an DDCFlow-0.4.4.exe an.

### Welche Datei brauche ich?

| Download | Verwendung |
| --- | --- |
| [Windows-Setup](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.4/DDCFlow-0.4.4-Setup-x64.exe) | Empfohlen für die Installation mit Startmenüeintrag und optionalem Autostart. |
| [App als ZIP](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.4/DDCFlow-0.4.4.zip) | Komplett entpacken und starten. Handbuch und Lizenzhinweise liegen bei. Einstellungen landen zunächst im Benutzerordner. |
| [Stream Deck](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.4/DDCFlow-0.4.4-StreamDeck.zip) | Optionales Modul für Stream Deck ab Version 7.1. Benötigt die laufende App mit aktiviertem lokalem Zugriff. |
| [Einzelne EXE](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.4/DDCFlow-0.4.4.exe) | Direktstart ohne Begleitdateien. |
| [SHA-256](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.4/DDCFlow-0.4.4-SHA256SUMS.txt) | Prüfsummen aller vier Downloads. |

**Teststand für 0.4.4** · Wir haben diese Version unter Windows 11 (x64) mit simulierten Monitoren getestet. Tests unter Windows 10, mit echten Monitoren bei unterschiedlicher Skalierung, mit Dockingstationen und mit einem physischen Stream Deck stehen noch aus. Auch ein vollständiger Test mit der Windows-Sprachausgabe ist noch offen.

**Vor dem Start** · App und Setup sind nicht digital signiert. Vergleiche die SHA-256-Prüfsumme deines Downloads mit der [Prüfsummenliste](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.4/DDCFlow-0.4.4-SHA256SUMS.txt). Bei einer Abweichung starte die Datei nicht.

[Quellcode als ZIP · v0.4.4](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.4.4.zip) · [Abhängigkeiten und Build-Anleitung](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.4/docs/SOURCES-0.4.4.md) · [Lizenzen der Laufzeitbibliotheken](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.4/licenses/Runtime-0.4.4.txt)

Beim direkten Wechsel von 0.3.15 mit dem Setup erstelle deine Profilverknüpfungen neu. Die installierte Datei heißt seit 0.4.0 `DDCFlow.exe`.

> [!IMPORTANT]
> **DDCFlow wurde mit KI-Unterstützung entwickelt.** Ein unabhängiges Sicherheitsaudit liegt nicht vor. Wir empfehlen, die Funktionen zunächst in der Simulation auszuprobieren. Prüfe vor dem ersten Eingangswechsel, wie du den bisherigen Anschluss am Monitor manuell wieder auswählst. Bei einem Eingang ohne Signal kann der Bildschirm dunkel bleiben.

[Alle Änderungen](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.4/CHANGELOG.md) · [Erste Schritte](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.4/README.md#erste-schritte) · [Handbuch](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.4/GUIDE.md) · [English](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.4/README.en.md)
