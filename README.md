<p align="center">
  <a href="README.en.md">English</a>
</p>

<p align="center"><img src="docs/mark.svg" width="82" height="82" alt=""></p>
<h1 align="center">DDCFlow</h1>
<p align="center">
  <strong>Mit einem Profil vom Desktop-PC zum Notebook wechseln.</strong><br>
  Wähle für jeden Bildschirm den passenden Eingang und regle Helligkeit, Kontrast und Lautstärke direkt in Windows.
</p>

<p align="center">
  Windows 10 &amp; 11 · x64 · DDC/CI · <a href="LICENSE">GPL-3.0-only</a>
</p>

<p align="center">
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0-Setup-x64.exe"><img src="docs/setup-de.svg" height="48" alt="Windows-Setup für x64 herunterladen"></a><br>
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0.zip">ZIP ohne Installation</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0-StreamDeck.zip">Stream Deck</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.0">Vorschau 0.4.0</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0-SHA256SUMS.txt">SHA-256</a>
</p>
<p align="center">
  <a href="#erste-schritte">Erste Schritte</a> ·
  <a href="#profile-und-verlauf">Profile und Verlauf</a> ·
  <a href="#datenschutz">Datenschutz</a> ·
  <a href="GUIDE.md">Handbuch</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <img src="docs/switch.svg" width="900" alt="Beispielprofil. Der Desktop-PC nutzt zweimal DisplayPort. Das Notebook verwendet am ersten Monitor HDMI 1, am zweiten HDMI 2.">
</p>

> [!IMPORTANT]
> **Vor dem ersten Wechsel**
> DDCFlow ist eine mit KI-Unterstützung entwickelte Vorschau. Ein unabhängiges Sicherheitsaudit liegt nicht vor. Teste deine Profile zuerst in der **Simulation**. Prüfe, wie du den Eingang am Monitor von Hand zurückstellst. Nach einem Wechsel kann das Bild ausbleiben oder der bisherige Rechner den Monitor nicht mehr erreichen.

## Erste Schritte

1. **Installieren oder entpacken.** Das Setup richtet DDCFlow für dein Windows-Konto ein. Alternativ entpackst du das komplette ZIP und startest `DDCFlow-0.4.0.exe`. Auch das ZIP speichert Einstellungen zunächst im Benutzerordner.
2. **Ausprobieren.** Ohne gespeicherte Auswahl startet die Simulation. Wähle einen Bildschirm in der Übersicht, ändere die Helligkeit und öffne das Uhrsymbol neben dem Monitornamen.
3. **Geräte prüfen.** Aktiviere DDC/CI im Bildschirmmenü. Beende die App über den Infobereich und starte die installierte `DDCFlow.exe` mit `--read-only`. Wähle unter **Einstellungen → Betriebsart** die Windows-Monitore. Unter **Diagnose → Werte auslesen** siehst du, was der Monitor über die aktuelle Verbindung meldet.
4. **Selbst steuern.** Wähle beim normalen Start unter **Einstellungen → Betriebsart** die Windows-Monitore. Die Direktsteuerung kann jetzt echte Werte ändern. Aktiviere die Automatik erst, wenn du alle Ziele geprüft hast. Die Freigabe gilt für diese Sitzung.

**Update von 0.3.15** · Beende die Vorschau über den Infobereich. Das Setup erkennt deine Installation und behält die Einstellungen. Erstelle eigene Profilverknüpfungen neu, da die installierte Datei nun `DDCFlow.exe` heißt. Für den Umstieg von einer separat installierten Ausgabe siehe [Installation und Datenübernahme](GUIDE.md#start).

## Profile und Verlauf

Ein Profil speichert pro Monitor einen Eingang. Im Beispiel oben wechselt **Notebook** den linken Bildschirm auf HDMI 1 und den rechten auf HDMI 2. Der Rückweg führt über das Profil **Desktop**. Du kannst einen Bildschirm auch auslassen.

| Du möchtest … | So geht’s |
| --- | --- |
| Mehrere Eingänge umschalten | Lege unter **Profile → Neues Profil** die Ziele fest. Speichern ändert noch keinen Eingang. Rufe das Profil über den Schnellwechsel oder im Infobereich auf. |
| Einen früheren Wert wiederherstellen | Öffne **Verlauf** oder das Uhrsymbol am Monitor. Klicke den vorherigen Prozentwert an und bestätige. Die Wiederherstellung erzeugt einen neuen Eintrag. |
| Abends die Helligkeit senken | Lege einen Zeitplan mit Uhrzeit oder Sonnenuntergang an. Die Ortssuche arbeitet offline. Prüfe die Vorschau, bevor du die Automatik freigibst. |
| Stream Deck verwenden | Entpacke das separate Modul für Stream Deck 7.1 oder neuer und aktiviere den lokalen Zugriff in DDCFlow. Der erste Druck wählt ein Profil, Halten blättert weiter und kurzes Drücken fordert den Wechsel an. |

Der **Werteverlauf** zeigt die letzten 100 Änderungen mit Zeitpunkt, Monitor und Auslöser. Mausradschritte für denselben Monitor und Regler werden nach 1,5 Sekunden Pause zusammengefasst.

## Wenn ein Monitor nicht reagiert

Die unterstützten Funktionen hängen auch von Kabel, Dock und Adapter ab. Prüfe DDC/CI am Gerät und teste eine direkte Verbindung. **Gesendet** bestätigt die Übermittlung. Mit **Neu einlesen** kontrollierst du, welchen Eingang der Monitor tatsächlich meldet. Bei fehlendem Bild wähle den vorherigen Anschluss über die Monitortasten.

## Datenschutz

Simulation und Windows-Monitore haben getrennte lokale Einstellungen. Sicherungen können eigene Namen, Gerätezuordnungen, Verlauf und einen gewählten Ort enthalten. Prüfe Diagnoseberichte vor der Weitergabe. Schalte die lokale Schnittstelle nur ein, wenn andere Programme deines Windows-Kontos auf Profile und Monitorwerte zugreifen sollen.

[Handbuch](GUIDE.md) · [Daten und Sicherungen](GUIDE.md#daten-und-sicherungen) · [Quellcode der Vorschau](https://github.com/DokuKaefer/DDCFlow/tree/v0.4.0) · [Lizenz](LICENSE) · [Drittsoftware und Ortsdaten](licenses/Dependencies.md) · [Symbole](licenses/Lucide.txt)
