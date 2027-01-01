DDCFlow 0.5.2 übernimmt beim ersten Start die Windows-Anzeigesprache deines Benutzerkontos. Wenn du bereits eine Sprache gewählt hast, bleibt sie nach dem Update erhalten.

### Was hat sich geändert?

* DDCFlow erkennt Deutsch, Englisch, Französisch und Spanisch einschließlich regionaler Varianten. Mit Französisch (Kanada) startet die App zum Beispiel auf Französisch.
* Ist die Windows-Anzeigesprache unbekannt oder wird sie nicht unterstützt, startet DDCFlow auf Englisch.
* Unter **Einstellungen → Sprache** kannst du für die Simulation und für Windows-Monitore jeweils eine eigene Sprache festlegen. Diese Wahl bleibt erhalten, auch wenn du später die Sprache in Windows änderst.

### So aktualisierst du DDCFlow

1. Beende DDCFlow über das Symbol im Infobereich.
2. Starte das neue Setup. Verwendest du die ZIP-Version mit portabler Speicherung, entpacke sie in denselben Ordner und passe deine Verknüpfungen an `DDCFlow-0.5.2.exe` an.

### Welche Datei brauche ich?

| Download | Verwendung |
| --- | --- |
| [Windows-Setup](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-Setup-x64.exe) | Empfohlen für die Installation mit Startmenüeintrag und optionalem Autostart. |
| [App als ZIP](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2.zip) | Komplett entpacken und starten. Handbuch und Lizenzhinweise liegen bei. Einstellungen landen zunächst im Benutzerordner. |
| [Stream Deck](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-StreamDeck.zip) | Optionales Modul für Stream Deck ab Version 7.1. Benötigt die laufende App mit aktiviertem lokalem Zugriff. |
| [Einzelne EXE](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2.exe) | Direktstart ohne Begleitdateien. |
| [SHA-256](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-SHA256SUMS.txt) | Prüfsummen aller vier Downloads. |

**Teststand für 0.5.2** · Wir haben diese Version unter Windows 11 (x64) mit simulierten Monitoren getestet. Tests unter Windows 10, mit echten Monitoren bei unterschiedlicher Skalierung, mit Dockingstationen und mit einem physischen Stream Deck stehen noch aus. Auch ein vollständiger Test mit der Windows-Sprachausgabe ist noch offen. Den Autostart haben wir in einer getrennten Windows-Registrierung geprüft. Ein Test mit einer echten Windows-Anmeldung steht noch aus.

**Vor dem Start** · App und Setup sind nicht digital signiert. Vergleiche die SHA-256-Prüfsumme deines Downloads mit der [Prüfsummenliste](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-SHA256SUMS.txt). Bei einer Abweichung starte die Datei nicht.

[Quellcode als ZIP · v0.5.2](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.5.2.zip) · [Abhängigkeiten und Build-Anleitung](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.2/docs/SOURCES-0.5.2.md) · [Lizenzen der Laufzeitbibliotheken](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.2/licenses/Runtime-0.5.2.txt)

Beim direkten Wechsel von 0.3.15 mit dem Setup erstelle deine Profilverknüpfungen neu. Die installierte Datei heißt seit 0.4.0 `DDCFlow.exe`.

> [!IMPORTANT]
> **DDCFlow wurde mit KI-Unterstützung entwickelt.** Ein unabhängiges Sicherheitsaudit liegt nicht vor. Wir empfehlen, die Funktionen zunächst in der Simulation auszuprobieren. Prüfe vor dem ersten Eingangswechsel, wie du den bisherigen Anschluss am Monitor manuell wieder auswählst. Bei einem Eingang ohne Signal kann der Bildschirm dunkel bleiben.

[Alle Änderungen](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.2/CHANGELOG.md) · [Erste Schritte](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.2/README.de.md#erste-schritte) · [Handbuch](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.2/GUIDE.md) · [English](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.2/README.md)
