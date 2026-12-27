**DDCFlow 0.4.2 behebt ein Problem beim Einschalten der automatischen Update-Suche.**

- Unter **Einstellungen → Updates** genügt ein Klick auf **Bestätigen**. Die Rückfrage erscheint direkt im Hauptfenster.
- Klickst du daneben, bleibt das Fenster bedienbar und die Rückfrage offen. Mit **Abbrechen** oder der Esc-Taste schließt du sie, ohne die automatische Suche einzuschalten.

Deine bisherige Auswahl bleibt beim Update erhalten. Bei einer Neuinstallation ist die automatische Suche ausgeschaltet. Bei jeder Prüfung sieht GitHub deine IP-Adresse. DDCFlow lädt keine Update-Dateien herunter und installiert sie nicht.

### Welche Datei brauche ich?

| Download | Verwendung |
| --- | --- |
| [Windows-Setup](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.2/DDCFlow-0.4.2-Setup-x64.exe) | Empfohlen für die Installation mit Startmenüeintrag und optionalem Autostart. |
| [App als ZIP](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.2/DDCFlow-0.4.2.zip) | Komplett entpacken und starten. Handbuch und Lizenzhinweise liegen bei. Einstellungen landen zunächst im Benutzerordner. |
| [Stream Deck](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.2/DDCFlow-0.4.2-StreamDeck.zip) | Optionales Modul für Stream Deck ab Version 7.1. Benötigt die laufende App mit aktiviertem lokalem Zugriff. |
| [Einzelne EXE](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.2/DDCFlow-0.4.2.exe) | Direktstart ohne Begleitdateien. |
| [SHA-256](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.2/DDCFlow-0.4.2-SHA256SUMS.txt) | Prüfsummen aller vier Downloads. |

**Teststand für 0.4.2** · Wir haben diese Version unter Windows 11 (x64) mit simulierten Monitoren getestet. Tests unter Windows 10, mit echten Monitoren bei unterschiedlicher Skalierung, mit Dockingstationen und mit einem physischen Stream Deck stehen noch aus. Auch ein vollständiger Test mit der Windows-Sprachausgabe ist noch offen.

**Vor dem Start** · App und Setup sind nicht digital signiert. Vergleiche die SHA-256-Prüfsumme deines Downloads mit der [Prüfsummenliste](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.2/DDCFlow-0.4.2-SHA256SUMS.txt). Bei einer Abweichung starte die Datei nicht.

[Quellcode als ZIP · v0.4.2](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.4.2.zip) · [Abhängigkeiten und Build-Anleitung](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.2/docs/SOURCES-0.4.2.md) · [Lizenzen der Laufzeitbibliotheken](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.2/licenses/Runtime-0.4.2.txt)

### Von 0.4.1 aktualisieren

Beende DDCFlow über den Infobereich und starte das neue Setup. Einstellungen und Profile bleiben erhalten. Wenn du die ZIP-Version mit portabler Speicherung nutzt, entpacke sie in denselben Ordner und passe Verknüpfungen an `DDCFlow-0.4.2.exe` an.

Beim direkten Wechsel von 0.3.15 mit dem Setup erstelle deine Profilverknüpfungen neu. Die installierte Datei heißt seit 0.4.0 `DDCFlow.exe`.

> [!IMPORTANT]
> **DDCFlow wurde mit KI-Unterstützung entwickelt.** Ein unabhängiges Sicherheitsaudit liegt nicht vor. Wir empfehlen, die Funktionen zunächst in der Simulation auszuprobieren. Prüfe vor dem ersten Eingangswechsel, wie du den bisherigen Anschluss am Monitor manuell wieder auswählst. Bei einem Eingang ohne Signal kann der Bildschirm dunkel bleiben.

[Alle Änderungen](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.2/CHANGELOG.md) · [Erste Schritte](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.2/README.md#erste-schritte) · [Handbuch](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.2/GUIDE.md) · [English](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.2/README.en.md)
