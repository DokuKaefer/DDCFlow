Mit DDCFlow 0.5.0 kannst du ein Nachtprofil anlegen, das deine Monitore dimmt und den Ton auf 0 % setzt. Die Eingänge können dabei unverändert bleiben.

### Was ist neu?

* Öffne im Profileditor **Werte** neben einem Monitor. Aktiviere Helligkeit, Kontrast und Lautstärke einzeln. Nutze den Regler oder gib 0 bis 100 ein. Ohne Häkchen ändert sich der Wert nicht.
* Übernimm die letzten bekannten Werte eines einzelnen Monitors oder wähle beim Erstellen aus der aktuellen Belegung die gewünschten Kategorien. Beim Bearbeiten und Speichern ändern sich die Monitore nicht.
* Bei Desktopverknüpfungen, weitergeleiteten Profilbefehlen und im API-Test bestätigst du alle Ziele in einer einzigen Rückfrage.
* Profilkarten und Rückfragen zeigen die ausgewählten Ziele. DDCFlow setzt die Werte vor dem Eingangswechsel. Bei einer teilweisen Ausführung prüfe den Werteverlauf und die Eingänge vor einem neuen Versuch.

### So aktualisierst du DDCFlow

1. Beende die bisherige Version über das Symbol im Infobereich.
2. Starte das neue Setup. Verwendest du die ZIP-Version mit portabler Speicherung, entpacke sie in denselben Ordner und passe deine Verknüpfungen an `DDCFlow-0.5.0.exe` an.
3. Deine bisherigen Profile wechseln weiterhin nur die zugewiesenen Eingänge. Wenn du Werte ergänzt, gelten sie bei jedem Aufruf des Profils, auch über Regeln und Zeitpläne.

### Welche Datei brauche ich?

| Download | Verwendung |
| --- | --- |
| [Windows-Setup](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.0/DDCFlow-0.5.0-Setup-x64.exe) | Empfohlen für die Installation mit Startmenüeintrag und optionalem Autostart. |
| [App als ZIP](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.0/DDCFlow-0.5.0.zip) | Komplett entpacken und starten. Handbuch und Lizenzhinweise liegen bei. Einstellungen landen zunächst im Benutzerordner. |
| [Stream Deck](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.0/DDCFlow-0.5.0-StreamDeck.zip) | Optionales Modul für Stream Deck ab Version 7.1. Benötigt die laufende App mit aktiviertem lokalem Zugriff. |
| [Einzelne EXE](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.0/DDCFlow-0.5.0.exe) | Direktstart ohne Begleitdateien. |
| [SHA-256](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.0/DDCFlow-0.5.0-SHA256SUMS.txt) | Prüfsummen aller vier Downloads. |

**Teststand für 0.5.0** · Wir haben diese Version unter Windows 11 (x64) mit simulierten Monitoren getestet. Tests unter Windows 10, mit echten Monitoren bei unterschiedlicher Skalierung, mit Dockingstationen und mit einem physischen Stream Deck stehen noch aus. Auch ein vollständiger Test mit der Windows-Sprachausgabe ist noch offen. Den Autostart haben wir in einer getrennten Windows-Registrierung geprüft. Ein Test mit einer echten Windows-Anmeldung steht noch aus.

**Vor dem Start** · App und Setup sind nicht digital signiert. Vergleiche die SHA-256-Prüfsumme deines Downloads mit der [Prüfsummenliste](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.0/DDCFlow-0.5.0-SHA256SUMS.txt). Bei einer Abweichung starte die Datei nicht.

[Quellcode als ZIP · v0.5.0](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.5.0.zip) · [Abhängigkeiten und Build-Anleitung](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.0/docs/SOURCES-0.5.0.md) · [Lizenzen der Laufzeitbibliotheken](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.0/licenses/Runtime-0.5.0.txt)

Beim direkten Wechsel von 0.3.15 mit dem Setup erstelle deine Profilverknüpfungen neu. Die installierte Datei heißt seit 0.4.0 `DDCFlow.exe`.

> [!IMPORTANT]
> **DDCFlow wurde mit KI-Unterstützung entwickelt.** Ein unabhängiges Sicherheitsaudit liegt nicht vor. Wir empfehlen, die Funktionen zunächst in der Simulation auszuprobieren. Prüfe vor dem ersten Eingangswechsel, wie du den bisherigen Anschluss am Monitor manuell wieder auswählst. Bei einem Eingang ohne Signal kann der Bildschirm dunkel bleiben.

[Alle Änderungen](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.0/CHANGELOG.md) · [Erste Schritte](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.0/README.de.md#erste-schritte) · [Handbuch](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.0/GUIDE.md) · [English](https://github.com/DokuKaefer/DDCFlow/blob/v0.5.0/README.md)
