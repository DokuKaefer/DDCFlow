# DDCFlow · Rust-Vorschau

Mit dieser lokalen Windows-Vorschau kannst du die Monitorbedienung ausprobieren. Alle vier Geräte sind erfunden. Die Vorschau liest keine gespeicherten Einstellungen und steuert keine echten Monitore. Beim Beenden gehen die Testwerte verloren.

## Ausprobieren

Öffne **[DDCFlow-Preview.exe](out/DDCFlow-Preview.exe)** per Doppelklick. Die Titelleiste zeigt „Rust-Vorschau“, die Kopfzeile „Simulation“. Die Datei läuft eigenständig auf Windows x64. Es ist keine Installation nötig. Die EXE und das [Fensterfoto](out/DDCFlow-Preview.jpg) liegen nur in der lokalen Ausgabe.

1. Wähle einen Bildschirm per Maus oder mit **1 bis 4**. Mit **Tab** und **Umschalt + Tab** wechselst du den Fokus. **Leertaste** oder **Eingabe** betätigt eine Schaltfläche. Die Regler reagieren auch auf Pfeiltasten.
2. Wähle **HDMI** oder **DisplayPort**. Die Monitorkachel zeigt weiter den aktiven Eingang. Erst **Umschalten** übernimmt die Auswahl für diesen Monitor.
3. Die beiden **Profile** schalten direkt mehrere simulierte Monitore um. Aktiviere **Monitor 4 auslassen**, um nur die ersten drei zu ändern.
4. Über **Einzelansicht** siehst du nur den ausgewählten Bildschirm. **Alle anzeigen** bringt die Übersicht zurück. **DE** und **EN** wechseln die Sprache und erhalten die Werte.
5. Mit **Lesetest** kannst du für den ausgewählten Bildschirm einen kurzzeitigen Ausfall, einen dauerhaften Ausfall oder eine verkürzte Eingangsliste simulieren. **Details** erklärt das Ergebnis. Wähle **Normalbetrieb wiederherstellen**, um die Störung zu beenden.
6. **In den Tray** blendet das Fenster aus. Klicke im Windows-Infobereich auf das türkise Monitorsymbol oder nutze dessen Rechtsklickmenü. Das Fensterkreuz beendet die Vorschau.

## Umfang

Die [Funktionsübersicht und nächsten Schritte](docs/PLAN.md) zeigen, welche Funktionen du ausprobieren kannst. Die [Änderungsliste](CHANGELOG.md) beschreibt neue Bedienmöglichkeiten.

Zielsysteme sind Windows 10 und 11 x64. Hinweise zum lokalen Bau und zur Prüfung stehen in den [Entwicklungsnotizen](docs/INTERNAL.md). Der Quelltext steht unter [GPL-3.0-only](LICENSE). Die [Hinweise zu Drittsoftware](licenses/) bleiben erhalten.
