DDCFlow 0.5.1 zeigt jeden Monitor in einer eigenen Zeile auf der Profilkarte. So kannst du auch bei mehreren Bildschirmen auf einen Blick prüfen, welcher Eingang und welche Werte zu welchem Monitor gehören.

### Was hat sich geändert?

* Eingänge, Helligkeit, Kontrast und Lautstärke stehen in festen Spalten. Leere Stellen bedeuten, dass die Einstellung unverändert bleibt. In schmalen Fenstern stehen die Werte direkt unter dem jeweiligen Monitor.
* Im Profileditor erscheinen abgewählte Werte als graue Vorschau ohne weißen Hintergrund. Sobald du das Häkchen setzt, stehen Zahl und Prozentzeichen zusammen im Eingabefeld.
* Beim Navigieren mit der Tastatur ist der Fokus direkt am Kontrollkästchen sichtbar. Die Beschriftung bleibt ohne Rahmen.

[Beispiel mit vier Monitoren](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.1/docs/screens/cards-de-dark.png) · [Prozentfelder im Editor](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.1/docs/screens/editor-de-dark.png)

### So aktualisierst du DDCFlow

1. Beende die bisherige Version über das Symbol im Infobereich.
2. Starte das neue Setup. Verwendest du die ZIP-Version mit portabler Speicherung, entpacke sie in denselben Ordner und passe deine Verknüpfungen an `DDCFlow-0.5.1.exe` an.
3. Deine Profile und Tastenkürzel kannst du wie bisher verwenden.

### Welche Datei brauche ich?

| Download | Verwendung |
| --- | --- |
| [Windows-Setup](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.1/DDCFlow-0.5.1-Setup-x64.exe) | Empfohlen für die Installation mit Startmenüeintrag und optionalem Autostart. |
| [App als ZIP](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.1/DDCFlow-0.5.1.zip) | Komplett entpacken und starten. Handbuch und Lizenzhinweise liegen bei. Einstellungen landen zunächst im Benutzerordner. |
| [Stream Deck](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.1/DDCFlow-0.5.1-StreamDeck.zip) | Optionales Modul für Stream Deck ab Version 7.1. Benötigt die laufende App mit aktiviertem lokalem Zugriff. |
| [Einzelne EXE](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.1/DDCFlow-0.5.1.exe) | Direktstart ohne Begleitdateien. |
| [SHA-256](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.1/DDCFlow-0.5.1-SHA256SUMS.txt) | Prüfsummen aller vier Downloads. |

**Teststand für 0.5.1** · Wir haben diese Version unter Windows 11 (x64) mit simulierten Monitoren getestet. Tests unter Windows 10, mit echten Monitoren bei unterschiedlicher Skalierung, mit Dockingstationen und mit einem physischen Stream Deck stehen noch aus. Auch ein vollständiger Test mit der Windows-Sprachausgabe ist noch offen. Den Autostart haben wir in einer getrennten Windows-Registrierung geprüft. Ein Test mit einer echten Windows-Anmeldung steht noch aus.

**Vor dem Start** · App und Setup sind nicht digital signiert. Vergleiche die SHA-256-Prüfsumme deines Downloads mit der [Prüfsummenliste](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.1/DDCFlow-0.5.1-SHA256SUMS.txt). Bei einer Abweichung starte die Datei nicht.

[Quellcode als ZIP · v0.5.1](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.5.1.zip) · [Abhängigkeiten und Build-Anleitung](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.1/docs/SOURCES-0.5.1.md) · [Lizenzen der Laufzeitbibliotheken](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.1/licenses/Runtime-0.5.1.txt)

Beim direkten Wechsel von 0.3.15 mit dem Setup erstelle deine Profilverknüpfungen neu. Die installierte Datei heißt seit 0.4.0 `DDCFlow.exe`.

> [!IMPORTANT]
> **DDCFlow wurde mit KI-Unterstützung entwickelt.** Ein unabhängiges Sicherheitsaudit liegt nicht vor. Wir empfehlen, die Funktionen zunächst in der Simulation auszuprobieren. Prüfe vor dem ersten Eingangswechsel, wie du den bisherigen Anschluss am Monitor manuell wieder auswählst. Bei einem Eingang ohne Signal kann der Bildschirm dunkel bleiben.

[Alle Änderungen](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.1/CHANGELOG.md) · [Erste Schritte](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.1/README.de.md#erste-schritte) · [Handbuch](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.1/GUIDE.md) · [English](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.1/README.md)
