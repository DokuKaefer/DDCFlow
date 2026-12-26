<p align="center">
  <a href="README.md">Deutsch</a>
</p>

<p align="center"><img src="docs/mark.svg" width="82" height="82" alt=""></p>
<h1 align="center">DDCFlow</h1>
<p align="center">
  <strong>Switch every monitor from your desktop to your laptop with one profile.</strong><br>
  Choose the input for each display and adjust brightness, contrast and volume from Windows.
</p>

<p align="center">
  Windows 10 &amp; 11 · x64 · DDC/CI · <a href="LICENSE">GPL-3.0-only</a>
</p>

<p align="center">
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0-Setup-x64.exe"><img src="docs/setup-en.svg" height="48" alt="Download Windows setup for x64"></a><br>
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0.zip">App ZIP</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0-StreamDeck.zip">Stream Deck</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.0">Preview 0.4.0</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.4.0/DDCFlow-0.4.0-SHA256SUMS.txt">SHA-256</a>
</p>
<p align="center">
  <a href="#getting-started">Getting started</a> ·
  <a href="#profiles-and-history">Profiles and history</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="GUIDE.md">Manual (DE)</a> ·
  <a href="CHANGELOG.md">Changelog (DE)</a>
</p>

<p align="center">
  <img src="docs/switch.svg" width="900" alt="Example profile. The desktop uses DisplayPort on both monitors. The laptop uses HDMI 1 on one monitor and HDMI 2 on the other.">
</p>

> [!IMPORTANT]
> **Before switching inputs**
> DDCFlow is a preview developed with AI assistance. It has not undergone an independent security audit. Try your profiles in **Simulation** first. Make sure you know how to select the original input using the monitor buttons. Switching inputs can leave the display blank or prevent the first computer from reaching it.

## Getting started

1. **Install or extract.** Run the Windows installer for your account or extract the entire ZIP and run `DDCFlow-0.4.0.exe`. The ZIP also stores settings in your user folder by default.
2. **Try the demo.** With no saved mode, DDCFlow starts in Simulation. Select a display, adjust its brightness and open the clock next to the monitor name.
3. **Check your hardware.** Enable DDC/CI in your monitor menu. Quit DDCFlow from the tray and start the installed `DDCFlow.exe` with `--read-only`. Select **Windows monitors** in **Settings → Operating mode**. Open **Diagnostics** to see which controls respond over your connection.
4. **Take control.** On a normal start, select **Windows monitors** in **Settings → Operating mode**. Direct control can now change real monitor settings. Review targets and rules before enabling automation. This permission lasts for the current session.

**Updating from 0.3.15** · Quit the preview from the tray first. Setup detects the previous installation and keeps your settings. Recreate your own profile shortcuts because the installed program is now called `DDCFlow.exe`. If a separate edition already uses the same Start menu shortcut, rename that shortcut and choose an empty folder for this installation.

## Profiles and history

A profile assigns one input to each display you want to switch. In the example above, **Notebook** selects HDMI 1 on the left monitor and HDMI 2 on the right. **Desktop** switches both back to DisplayPort. You can also leave a display out of the profile.

| To … | Try this |
| --- | --- |
| Switch several monitors | Choose **Profiles → New profile** and select inputs. Saving leaves your monitors unchanged. Use quick switch or the tray to apply the profile. |
| Restore a value | Open **History** or the clock next to a monitor. Select a previous percentage and confirm. Restoring a value creates a new entry. |
| Dim displays in the evening | Schedule a change at a fixed time or at sunset. City lookup works offline. Review the preview before enabling automation. |
| Use Stream Deck | Extract the separate module for Stream Deck 7.1 or later and allow local access in DDCFlow. The first press selects a profile. Hold to cycle and tap to request a switch. |

History keeps the latest 100 brightness, contrast and volume changes, including the time, display and trigger. Wheel movements on the same display and control form one entry after a 1.5-second pause.

## If a monitor does not respond

Check DDC/CI on the display and try a direct cable connection. Docks and adapters can limit support. A sent command does not guarantee the input changed. Refresh the monitor to check its reported input. Use the physical monitor buttons if your screen goes blank.

## Privacy

Simulation and Windows monitors use separate local settings. Backups can include your labels, display mappings, history and chosen location. Review diagnostic reports before sharing them. Enable the local API only if other programs running under your Windows account should have access to profiles and monitor values.

[Manual in German](GUIDE.md) · [Source for this preview](https://github.com/DokuKaefer/DDCFlow/tree/v0.4.0) · [License](LICENSE) · [Dependencies and city data](licenses/Dependencies.md) · [Icons](licenses/Lucide.txt)
