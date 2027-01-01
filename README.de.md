<p align="center">
  <a href="README.md">English</a> · <strong>Deutsch</strong>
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
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-Setup-x64.exe"><img src="docs/setup-de.svg" height="48" alt="Windows-Setup für x64 herunterladen"></a><br>
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2.zip">ZIP ohne Installation</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-StreamDeck.zip">Stream Deck</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/latest">Release v0.5.2</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-SHA256SUMS.txt">SHA-256</a>
</p>
<p align="center">
  <a href="#erste-schritte">Erste Schritte</a> ·
  <a href="#profile-und-verlauf">Profile und Verlauf</a> ·
  <a href="#schnellmenü-und-mausrad">Schnellmenü</a> ·
  <a href="#automatisierung">Automatisierung</a> ·
  <a href="#von-clickmonitorddc-wechseln">XML-Import</a> ·
  <a href="#stream-deck-und-lokale-api">Stream Deck</a> ·
  <a href="#fehler-beheben">Fehler beheben</a><br>
  <a href="GUIDE.md">Handbuch</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="#datenschutz">Datenschutz</a> ·
  <a href="LICENSE">Lizenz</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/home-de-dark.png">
    <img src="docs/screens/home-de-light.png" width="100%" alt="Vier simulierte Monitore in ihrer Windows-Anordnung. Der mittlere Bildschirm ist ausgewählt und auf 56 % Helligkeit eingestellt.">
  </picture>
  <br><sub>Simulation mit vier Bildschirmen. Wähle einen Monitor, um Eingang, Helligkeit, Kontrast oder Lautstärke zu ändern.</sub>
</p>

> [!IMPORTANT]
> **DDCFlow wurde mit KI-Unterstützung entwickelt.** Ein unabhängiges Sicherheitsaudit liegt nicht vor. Wir empfehlen, die Funktionen zunächst in der Simulation auszuprobieren. Prüfe vor dem ersten Eingangswechsel, wie du den bisherigen Anschluss am Monitor manuell wieder auswählst. Bei einem Eingang ohne Signal kann der Bildschirm dunkel bleiben.

## Erste Schritte

DDCFlow ist für Windows 10 und 11 (x64) ausgelegt. Um echte Monitore zu steuern, muss **DDC/CI** im Bildschirmmenü aktiviert sein. Welche Funktionen verfügbar sind, hängt vom Monitor und der Verbindung ab. Jeder Rechner braucht eine eigene Bildverbindung zu den Monitoren, die er nutzen soll.

| Variante | So startest du |
| --- | --- |
| [Windows-Setup](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-Setup-x64.exe) | Installiere DDCFlow für dein Windows-Konto. Startmenüeintrag, optionales Desktopsymbol und Autostart im Infobereich sind im Setup enthalten. |
| [ZIP ohne Installation](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2.zip) | Entpacke das gesamte Archiv. Starte `DDCFlow-0.5.2.exe`. Die Einstellungen liegen zunächst im Benutzerordner. Den portablen Modus kannst du später einschalten. |

**Teststand für 0.5.2** · Wir haben diese Version unter Windows 11 (x64) mit simulierten Monitoren getestet. Tests unter Windows 10, mit echten Monitoren bei unterschiedlicher Skalierung, mit Dockingstationen und mit einem physischen Stream Deck stehen noch aus. Auch ein vollständiger Test mit der Windows-Sprachausgabe ist noch offen. Den Autostart haben wir in einer getrennten Windows-Registrierung geprüft. Ein Test mit einer echten Windows-Anmeldung steht noch aus.

**Vor dem Start** · App und Setup sind nicht digital signiert. Vergleiche die SHA-256-Prüfsumme deines Downloads mit der [Prüfsummenliste](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-SHA256SUMS.txt). Bei einer Abweichung starte die Datei nicht.

[Quellcode als ZIP · v0.5.2](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.5.2.zip) · [Abhängigkeiten und Build-Anleitung](docs/SOURCES-0.5.2.md) · [Lizenzen der Laufzeitbibliotheken](licenses/Runtime-0.5.2.txt)

### Anzeigesprache

Beim ersten Start übernimmt DDCFlow deine Windows-Anzeigesprache, wenn sie Deutsch, Englisch, Französisch oder Spanisch ist. Sonst startet die App auf Englisch. Unter **Einstellungen → Sprache** kannst du die Sprache ändern. Die Simulation und der Modus **Windows-Monitore** merken sich deine Wahl getrennt, auch wenn du später die Sprache in Windows änderst.

### Scrollen und Speichern

Lange Seiten scrollen mit Mausrad oder Touchpad in kurzen Zwischenschritten. Hast du Animationen in Windows deaktiviert, wechselt die Ansicht sofort zur neuen Position. Über dem Kalender blätterst du durch Monate oder Jahre, ohne ein Datum auszuwählen. Über einem Regler kann das Mausrad den Wert ändern.

Viele Schalter speichern im Hintergrund. Warte bei neuen Freigaben auf **Gespeichert**. Kann DDCFlow die Änderungen beim Beenden nicht sichern, bleibt das Fenster offen. Prüfe die Schreibrechte im Speicherordner und beende DDCFlow erneut.

### In einer Minute ausprobieren

1. **Simulation starten.** Ohne gespeicherte Auswahl öffnet DDCFlow die Demo. Du erkennst sie am Zusatz **Demo** unter **Changelog**. Deine Einstellungen für Windows-Monitore bleiben getrennt.
2. **Profil wechseln.** Klicke im Schnellwechsel auf **Notebook** und dann auf **Konsole**. Beobachte, wie nur der rechte Monitor zu HDMI 1 wechselt.
3. **Einen Wert zurückholen.** Wähle **Mitte**, ändere die Helligkeit mit dem Mausrad und warte nach dem Scrollen 1,5 Sekunden. Öffne das Uhrsymbol neben **Mitte** und klicke den vorherigen Prozentwert an. Bestätige die Wiederherstellung.

### Windows-Monitore einrichten

Für einen ersten Lesetest beende DDCFlow im Infobereich und starte die installierte `DDCFlow.exe` mit `--read-only`. Wähle **Einstellungen → Betriebsart → Windows-Monitore verwenden**. Über **Identifizieren** ordnest du die Bildschirme zu. Unter **Diagnose → Werte auslesen** siehst du, welche Funktionen über die aktuelle Verbindung antworten.

| Betriebsart | Was du damit tun kannst |
| --- | --- |
| **Nur lesen** | Monitore abfragen und Profile bearbeiten. Mit `--read-only` bleibt die Gerätesteuerung bis zum Beenden gesperrt. |
| **Direktsteuerung** | Eingänge und Werte im Fenster oder im Schnellmenü ändern. Wenn du zuletzt Windows-Monitore ausgewählt hast, ist dieser Modus beim normalen Start aktiv. |
| **Automatik freigeben** | Zusätzlich Zeitpläne, Programmregeln, Helligkeitsabgleich und externe Steuerung für die laufende Sitzung zulassen. Prüfe vorher alle Ziele. |

Starte DDCFlow nach dem Lesetest ohne `--read-only` neu, um die Monitore zu steuern. **Automatik sperren** lässt die Direktsteuerung aktiv. Wähle **Nur lesen**, um auch manuelle Änderungen zu sperren. Solange DDCFlow im Infobereich weiterläuft, bleibt die Sitzung bestehen.

<details>
<summary>DDCFlow aktualisieren und vorhandene Einstellungen übernehmen</summary>

**Update auf 0.5.2** · Beende DDCFlow über das Symbol im Infobereich und starte das neue Setup. Verwendest du die ZIP-Version mit portabler Speicherung, entpacke sie in denselben Ordner und passe deine Verknüpfungen an den neuen Dateinamen an.

Hast du den Autostart im Task-Manager deaktiviert, bleibt er nach dem Update aus. Um DDCFlow bei der nächsten Anmeldung zu starten, aktiviere **Einstellungen → Windows-Integration → Mit Windows starten**.

**Bei einem direkten Wechsel von 0.3.15** erstelle eigene Profilverknüpfungen neu, da die installierte Datei nun `DDCFlow.exe` heißt. Für den Umstieg von einer separat installierten Ausgabe siehe [Installation und Datenübernahme](GUIDE.md#start).

Bei einer separaten älteren Installation kannst du die [Einstellungen übernehmen](GUIDE.md#vorhandene-einstellungen-übernehmen). Prüfe anschließend die Zuordnung aller Monitore und die aktiven Regeln.

</details>

### Einen Monitor ein- oder ausschalten

1. Öffne **Einstellungen → Energiesteuerung**. Schalte **Energiesteuerung erlauben** nur für den gewünschten Monitor ein. Die Freigabe ist anfangs für alle Monitore aus.
2. Wähle unter **Monitore** die passende Kachel. Öffne **⏻** neben der Uhr und wähle **Einschalten**, **Standby**, **Ausschalten** oder **Status abfragen**. Die Statusabfrage liest nur. Das Menü führt auch direkt zu den Energieeinstellungen.
3. Prüfe vor Standby und Ausschalten Nummer, Name und Modell in der Rückfrage. Mit **Esc** brichst du ab.

**Wichtig** · Standby und Ausschalten können die DDC/CI-Verbindung trennen. Halte die Taste am Monitor erreichbar, besonders beim letzten aktiven Bildschirm. Ein gesendeter Befehl bestätigt den Zustand erst, wenn der Monitor ihn zurückmeldet. Die Tür mit Pfeil im Schnellmenü beendet nur DDCFlow.

Für die Befehlszeile brauchst du eine eindeutige Nummer, einen Namen oder ein Modell. Verwende pro Aufruf genau ein Ziel und einen Befehl. **DDCFlow zeigt das Ergebnis im Fenster an.** Bei Windows-Monitoren musst du für Änderungen die Automatik in der laufenden Sitzung freigeben. Standby und Ausschalten erfordern außerdem den zweiten Schalter beim jeweiligen Monitor. Bestätige jede externe Änderung in DDCFlow. Ein Kaltstart erteilt keine Freigabe.

| Befehl für die installierte App | Wirkung |
| --- | --- |
| `DDCFlow.exe 1 power status` | Den aktuellen Energiezustand auslesen. |
| `DDCFlow.exe 1 power on` | Einschalten anfordern, falls der Monitor noch antwortet. |
| `DDCFlow.exe 1 power standby` | Standby anfordern. |
| `DDCFlow.exe 1 power off` | Ausschalten anfordern. |

## Profile und Verlauf

### Ein Profil für den Abend

1. Wähle **Profile → Neues Profil** und gib dem Profil den Namen „Abend“.
2. Lass den Eingang auf **Unverändert**. Öffne rechts neben dem gewünschten Monitor **Werte**. Aktiviere **Helligkeit** und stelle mit dem Regler oder im Zahlenfeld 25 % ein. Für einen stummen Monitor aktiviere zusätzlich **Lautstärke** und gib 0 ein.
3. Klicke auf **Speichern**. Erst **Anwenden** ändert die ausgewählten Werte. Graue Prozentwerte ohne Häkchen dienen nur zur Vorschau.

Unter **Monitore → Schnellwechsel → Neues Profil** kannst du die bestätigten Eingänge und die zuletzt bekannten Werte nach Kategorie übernehmen. **Aktuelle Werte übernehmen** im aufgeklappten Bereich kopiert die verfügbaren Werte eines einzelnen Monitors in den Entwurf.

### Eingänge und Werte kombinieren

Auf der Profilkarte stehen die Monitore untereinander. Lies den Eingang am Pfeil ab und vergleiche Helligkeit, Kontrast und Lautstärke in den Spalten daneben. Bei wenig Platz stehen die Werte direkt unter dem jeweiligen Monitor. Vor einem Eingangswechsel wendet DDCFlow die ausgewählten Werte an. Fehlt ein benötigter Monitor oder Wert, bleibt die Zuordnung gespeichert. Prüfe bei einer teilweisen Ausführung die Monitore und den Werteverlauf, bevor du das Profil erneut aufrufst. Bereits gespeicherte Eingangsprofile funktionieren ohne Anpassung weiter.

Die drei Profile aus der Simulation zeigen, wie du auch nur einen Teil deines Schreibtischs umschaltest.

| Profil | Mitte, oben und links | Rechts |
| --- | --- | --- |
| **Notebook** | DisplayPort 1 | DisplayPort 1 |
| **Desktop** | HDMI 1 | HDMI 1 |
| **Konsole** | Unverändert | HDMI 1 |

Wähle für deine eigenen Profile die tatsächlich verkabelten Anschlüsse. Unter **Eingänge** kannst du Monitore umbenennen und einem Anschluss einen verständlichen Namen geben. Markiere häufig verwendete Profile mit dem Stern, damit sie im Schnellmenü erscheinen.

<details>
<summary>Beispiel mit vier Monitoren und zwei unterschiedlichen Eingängen ansehen</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/cards-de-dark.png">
    <img src="docs/screens/cards-de-light.png" width="100%" alt="Profilkarte mit je einer Zeile pro Monitor. Oben und Mitte nutzen DisplayPort 1, links und rechts HDMI 1.">
  </picture>
</p>

</details>

<details>
<summary>Profil „Konsole“ im Editor ansehen</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/editor-de-dark.png">
    <img src="docs/screens/editor-de-light.png" width="100%" alt="Erweitertes Profil Konsole mit HDMI 1, 35 % Helligkeit und 0 % Lautstärke rechts. Der Kontrast bleibt unverändert.">
  </picture>
</p>

</details>

### Einen früheren Wert wiederherstellen

**Verlauf → Werteänderungen** zeigt die letzten 100 erfolgreichen Änderungen an Helligkeit, Kontrast und Lautstärke. Mit dem **Uhrsymbol am Monitor** öffnest du direkt dessen Verlauf. Über **Alle Werte** filterst du nach einer bestimmten Einstellung.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/history-de-dark.png">
    <img src="docs/screens/history-de-light.png" width="100%" alt="Der Verlauf zeigt die Änderung der Helligkeit von 50 auf 56 Prozent durch das Mausrad sowie zwei weitere Wertänderungen.">
  </picture>
</p>

Im ersten Eintrag ist die Helligkeit von **50 % auf 56 %** gestiegen. Klicke links vom Pfeil auf **50 %**, prüfe Monitor und Zielwert und wähle **Bestätigen**. Die erfolgreiche Wiederherstellung wird als neuer Eintrag gespeichert. Bei aktivem Helligkeitsabgleich können weitere Bildschirme dem Wert folgen.

Mausradschritte wirken sofort. DDCFlow fasst sie pro Monitor und Regler nach **1,5 Sekunden Pause** zusammen. Kommst du innerhalb derselben Bewegung zum Ausgangswert zurück, entsteht kein Eintrag. Unter **Automatisierungen** findest du getrennt davon die letzten 100 automatischen Vorgänge und ihre Ergebnisse.

## Schnellmenü und Mausrad

Ein **Rechtsklick** auf das DDCFlow-Symbol im Infobereich öffnet die Schnellsteuerung. Wähle oben den Monitor, passe einen Wert an oder rufe einen Favoriten auf. Die Stecknadel hält das Menü beim Wechsel in eine andere App offen. Ein **Linksklick** auf das DDCFlow-Symbol bringt dich zurück ins Hauptfenster.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/tray-de-dark.png">
    <img src="docs/screens/tray-de-light.png" width="430" alt="Schnellsteuerung für den mittleren Monitor mit drei Reglern, Eingang und den Favoriten Notebook und Desktop.">
  </picture>
</p>

Unter **Steuerung** kannst du Mausrad und Mittelklick für einen Monitor oder eine Gruppe belegen. Möchtest du beim Lesen die Helligkeit ändern, kannst du dafür zum Beispiel **Strg + Alt + Mausrad** einrichten. Die Bildschirmanzeige blendet den Wert kurz ein. Über **Taskleistensymbole** lässt sich ein Wert dauerhaft neben der Uhr anzeigen.

## Automatisierung

### Helligkeit mehrerer Monitore abgleichen

Lege unter **Steuerung → Monitorgruppen** eine Gruppe an. Wähle in **Automatisierung** die Funktion **Helligkeit synchronisieren**, den Quellmonitor und die Zielgruppe. Im Beispiel gibt **Mitte** die Helligkeit vor. **Links** und **Rechts** folgen, während **Oben** unabhängig bleibt.

<details>
<summary>Quelle und Zielmonitore im Helligkeitsabgleich ansehen</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/sync-de-dark.png">
    <img src="docs/screens/sync-de-light.png" width="100%" alt="Die türkise Quelle Mitte steuert die blauen Zielmonitore Links und Rechts. Der obere Bildschirm ist nicht verknüpft.">
  </picture>
</p>

</details>

### Zeitpläne und Programmregeln

- **Abends dimmen.** Lege unter **Neuer Zeitplan** einen Termin zum Sonnenuntergang an. Wähle einen Ort über die Offline-Suche, die gewünschten Wochentage, die Zielgruppe und einen Helligkeitswert. Mit einem Übergang ändert sich der Wert schrittweise.
- **Beim Programmstart wechseln.** Unter **Automatisierung → Regeln** kannst du eine Anwendung auswählen und beim Start oder Maximieren ein Profil aufrufen. Ein Folgeprofil legt fest, was danach passieren soll.
- **Eine Pause einlegen.** Mit **Einmal überspringen** setzt du einen einzelnen Termin aus. Der **Urlaubsmodus** pausiert die Automatisierung für einen Zeitraum.

Zeitpläne benötigen eine laufende App. Der Infobereich genügt. Verpasste Termine werden nicht nachgeholt.

## Von ClickMonitorDDC wechseln

Öffne **Profile → ClickMonitorDDC XML Konfig importieren** und wähle deine `ClickMonitorDDC.xml`. Prüfe vor dem Import die Zuordnung der Monitore und die vorgeschlagenen Profilnamen. DDCFlow übernimmt reine Eingangswechsel. Gemischte Befehle und einzelne Helligkeitsbefehle werden übersprungen. Der Import legt Profile an und lässt die aktiven Eingänge unverändert.

<details>
<summary>Import mit zwei passenden Einträgen und einem übersprungenen Befehl ansehen</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/import-de-dark.png">
    <img src="docs/screens/import-de-light.png" width="100%" alt="Zwei Eingangswechsel sind zum Import ausgewählt. Ein Helligkeitsbefehl wird mit Begründung übersprungen.">
  </picture>
</p>

</details>

## Stream Deck und lokale API

1. Entpacke das [Stream-Deck-Modul](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-StreamDeck.zip) für Stream Deck ab Version 7.1. Lass DDCFlow während der Verwendung laufen.
2. Aktiviere **Einstellungen → Stream Deck und lokale API → Lokalen Zugriff erlauben**. Über **API-Test öffnen** kannst du die Verbindung prüfen und Profile auslesen, ohne etwas umzuschalten.
3. Der erste Tastendruck wählt das erste Profil. Halte die Taste mindestens **0,75 Sekunden** gedrückt, um weiterzublättern. Ein kurzer Druck fordert das ausgewählte Profil an. Eine Rückfrage in DDCFlow kann noch ausstehen.

Für externe Profilwechsel an Windows-Monitoren muss die Automatik freigegeben sein. Die lokale API erlaubt Programmen unter deinem Windows-Konto, Profilnamen und Monitorwerte abzufragen. Schalte sie nur ein, wenn du sie nutzt.

<details>
<summary>Desktopverknüpfungen und PowerShell-Befehle</summary>

Wähle beim gewünschten Profil **Desktopverknüpfung erstellen**. Im Profileditor kannst du auch eine eigene Tastenkombination hinterlegen. Öffne DDCFlow zuerst. Bei Windows-Monitoren bestätigst du das Profil aus einer Verknüpfung oder einem weitergeleiteten Profilbefehl einmal mit allen Zielen. Das gilt auch im API-Test. Für externe Profilaufrufe und globale Tastenkürzel an Windows-Monitoren muss die Automatik für die Sitzung freigegeben sein.

Diese Beispiele kannst du im Installationsordner einzeln ausführen.

| Befehl | Wirkung |
| --- | --- |
| `.\DDCFlow.exe --sandbox` | Öffnet eine isolierte Simulation ohne gespeicherte Einstellungen. |
| `.\DDCFlow.exe --sandbox --api-test` | Öffnet den API-Test mit erfundenen Antworten. |
| `.\DDCFlow.exe --read-only` | Startet bei geschlossener App mit gesperrter Gerätesteuerung. |
| `.\DDCFlow.exe --profile "Notebook"` | Fordert das gleichnamige Profil an. Das Profil kann bei freigegebener Steuerung Eingänge und Werte ändern. |

</details>

## Fehler beheben

| Beobachtung | Nächster Schritt |
| --- | --- |
| Im Task-Manager steht DDCFlow unter **Autostart von Apps** auf **Deaktiviert**. | Schalte in DDCFlow **Einstellungen → Windows-Integration → Mit Windows starten** ein. Der Schalter zeigt auch Änderungen aus dem Task-Manager an. |
| Der Bildschirm bleibt nach dem Wechsel dunkel. | Stelle den vorherigen Eingang am Bildschirm selbst wieder ein. Prüfe, ob der andere Rechner ein Signal liefert. |
| DDCFlow zeigt **Gesendet**. | Klicke auf **Neu einlesen**. Erst die Rückmeldung des Monitors zeigt, welchen Eingang er meldet. |
| Ein Eingang fehlt. | Wähle **Eingänge → Eingänge neu erkennen**. Prüfe DDC/CI am Gerät und teste eine direkte Verbindung ohne Dock oder Adapter. |
| Ein einzelner Regler reagiert nicht. | Öffne **Diagnose → Werte auslesen**. Im VCP-Explorer kannst du einzelne Funktionen über **Code lesen** abfragen, etwa `0x10` für die Helligkeit. |
| Der alte Prozentwert ist ausgegraut. | Prüfe, ob der Monitor erreichbar ist, der Regler unterstützt wird und Änderungen erlaubt sind. Ist der Zielwert bereits eingestellt, bleibt die Schaltfläche ebenfalls gesperrt. |

## Datenschutz

**Update-Suche** · Unter **Einstellungen → Updates** prüfst du mit **Nach Updates suchen** einmalig die neueste reguläre Version. Nach erfolgreicher Suche kannst du die gefundene Version direkt unter dem Ergebnis auf GitHub öffnen, auch wenn sie schon installiert ist. **Änderungen anzeigen** zeigt bei einer neuen Version einen kurzen Auszug mit den wichtigsten Änderungen. Die automatische Suche ist anfangs ausgeschaltet. Ein Klick auf **Bestätigen** im Hauptfenster schaltet sie ein. Mit **Abbrechen** oder der Esc-Taste bleibt sie aus. Wähle zwischen täglich, wöchentlich und alle 30 Tage. Eine Glocke beim Changelog und im Infobereich führt zu den Änderungen. [So funktionieren die Hinweise](GUIDE.md#nach-updates-suchen).

Bei einer Prüfung sieht GitHub deine IP-Adresse. DDCFlow fragt ohne Anmeldung und Cookies an und sendet weder Geräte- noch Nutzungsdaten oder eine Installationskennung. Der Versionsvergleich erfolgt lokal. Erst ein Klick auf den Versionslink oder auf **Release auf GitHub öffnen** startet deinen Browser mit dessen eigenen Datenschutzeinstellungen. Der Hinweis ist keine unabhängige Bestätigung der Freigabe. DDCFlow lädt und installiert keine Updates.

DDCFlow speichert die Einstellungen für Simulation und Windows-Monitore getrennt. Sicherungen können eigene Namen, Gerätezuordnungen, Verlauf und einen gewählten Ort enthalten. Prüfe auch Diagnoseberichte vor der Weitergabe. Die Screenshots auf dieser Seite verwenden ausschließlich simulierte Monitore und Beispieldaten.

<details>
<summary>Speicherort wechseln und Einstellungen sichern</summary>

**Seit Version 0.4.6** findest du die Einstellungen für Windows-Monitore unter `%APPDATA%\DDCFlow\Settings.json`. Im portablen Modus liegt die Datei in `DDCFlow.data` neben der EXE. Die Simulation verwendet weiterhin `simulator.json`. Den aktiven Pfad siehst du unter **Einstellungen → Speicherverwaltung**.

Beende die bisherige Version im Infobereich. Beim ersten Start übernimmt DDCFlow deine Einstellungen und Profile automatisch und legt unter `backups\before-migration-…` eine Sicherung an. Du musst keine Dateien verschieben. Auch wenn du `windows.json` schon in den neuen Ordner kopiert hast, verwendet DDCFlow die zuletzt aktive Datei im alten Ordner. Eine gültige `Settings.json` im aktuellen Format hat Vorrang. [Details zur Übernahme](GUIDE.md#vorhandene-einstellungen-übernehmen)

Wähle **Einstellungen → Konfiguration sichern → JSON exportieren**. Über **Sicherungen öffnen** findest du die gespeicherten Dateien. Bei **JSON importieren** kannst du die Monitorzuordnung vor der Wiederherstellung prüfen. Dein lokaler Verlauf bleibt erhalten.

Mit **Portablen Modus verwenden** speicherst du deine Daten neben der Programmdatei. Prüfe vor dem Wechsel, ob am Ziel bereits Einstellungen liegen. Vor dem Überschreiben legt DDCFlow eine Sicherung an. Wenn du DDCFlow weitergeben möchtest, verwende das unveränderte ZIP aus dem Release. So bleiben deine Einstellungen und Sicherungen bei dir.

</details>

<details>
<summary>Wie beende ich DDCFlow vollständig?</summary>

Öffne das Schnellmenü mit einem Rechtsklick auf das DDCFlow-Symbol und wähle unten rechts **Beenden**. Wenn du das Fenster nur in den Infobereich schließt, laufen freigegebene Zeitpläne und Regeln weiter.

</details>

[Handbuch](GUIDE.md) · [Daten und Sicherungen](GUIDE.md#daten-und-sicherungen) · [Quellcode zu v0.5.2](https://github.com/DokuKaefer/DDCFlow/tree/v0.5.2) · [Lizenz](LICENSE) · [Drittsoftware und Ortsdaten](licenses/Dependencies.md) · [Symbole](licenses/Lucide.txt)
