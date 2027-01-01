<p align="center">
  <strong>English</strong> · <a href="README.de.md">Deutsch</a>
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
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-Setup-x64.exe"><img src="docs/setup-en.svg" height="48" alt="Download Windows setup for x64"></a><br>
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2.zip">App ZIP</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-StreamDeck.zip">Stream Deck</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/latest">Release v0.5.2</a> &nbsp; · &nbsp;
  <a href="https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-SHA256SUMS.txt">SHA-256</a>
</p>
<p align="center">
  <a href="#getting-started">Getting started</a> ·
  <a href="#profiles-and-history">Profiles and history</a> ·
  <a href="#tray-and-mouse-controls">Tray</a> ·
  <a href="#automation">Automation</a> ·
  <a href="#import-from-clickmonitorddc">XML import</a> ·
  <a href="#stream-deck-and-local-api">Stream Deck</a> ·
  <a href="#troubleshooting">Troubleshooting</a><br>
  <a href="GUIDE.md">Manual (DE)</a> ·
  <a href="CHANGELOG.md">Changelog (DE)</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="LICENSE">License</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/home-en-dark.png">
    <img src="docs/screens/home-en-light.png" width="100%" alt="Four simulated monitors in their Windows layout. The center display is selected and its brightness is set to 56%.">
  </picture>
  <br><sub>Demo with four displays. Select one to change its input, brightness, contrast or volume.</sub>
</p>

> [!IMPORTANT]
> **DDCFlow was developed with AI assistance.** It has not undergone an independent security audit. We recommend trying the features in Simulation first. Before switching inputs for the first time, make sure you know how to select the original input using the monitor’s controls. The screen may stay blank if the selected input has no signal.

<a name="erste-schritte"></a>

## Getting started

DDCFlow targets Windows 10 and 11 (x64). To control real displays, enable **DDC/CI** in each monitor’s menu. Available controls depend on the monitor and the connection. Each computer needs a video connection to every display it will use.

| Download | How to start |
| --- | --- |
| [Windows setup](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-Setup-x64.exe) | Install DDCFlow for your Windows account. Setup adds a Start menu entry and offers a desktop shortcut and the option to start in the tray at sign-in. |
| [App ZIP](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2.zip) | Extract the entire archive and run `DDCFlow-0.5.2.exe`. Settings go to your user folder by default. You can enable portable mode later. |

**Testing for 0.5.2** · We tested this version on Windows 11 (x64) with simulated monitors. We haven’t yet tested it on Windows 10, with physical displays at different scaling settings, with docking stations or with a physical Stream Deck. A full walkthrough with Windows Narrator is also pending. We tested startup with an isolated Windows registry. We have yet to test a full Windows sign-in.

**Before you start** · The app and installer are unsigned. Compare the SHA-256 hash of your download with the [published checksums](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-SHA256SUMS.txt). If the values differ, do not run the file.

[Source ZIP · v0.5.2](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.5.2.zip) · [Dependency sources and build instructions](docs/SOURCES-0.5.2.md) · [Runtime licences](licenses/Runtime-0.5.2.txt)

### Display language

On first launch, DDCFlow uses your Windows display language if it’s German, English, French or Spanish. Otherwise it starts in English. You can change it under **Settings → Language**. Simulation and Windows monitors each remember your choice, even if you later change the language in Windows.

### Scrolling and saving

The wheel and touchpad scroll long pages smoothly. If you turn off animations in Windows, the page moves immediately. Use the wheel over the calendar to browse months or years without selecting a date. Over a slider, the wheel can change its value.

Many switches save in the background. Wait for **Saved** before using a new permission. If saving fails when you quit, DDCFlow stays open. Check write access to the settings folder and try quitting again.

### Try it in a minute

1. **Start in Simulation.** With no saved mode, DDCFlow opens the demo. Look for **Demo** below **Changelog**. Your settings for Windows monitors stay separate.
2. **Switch profiles.** Under **Quick switch**, select **Laptop**, then **Console**. Watch just the right display switch to HDMI 1.
3. **Restore a value.** Select **Center**, adjust brightness with the mouse wheel and pause for 1.5 seconds. Open the clock next to **Center**, select the previous percentage and confirm.

### Set up Windows monitors

For a read-only check, quit DDCFlow from the tray and start the installed `DDCFlow.exe` with `--read-only`. Choose **Settings → Operating mode → Use Windows monitors**. Select **Identify** to match the tiles to your displays. **Diagnostics → Read values** shows which controls respond over your current connection.

| Mode | What you can do |
| --- | --- |
| **Read only** | Read monitor values and edit profiles. Starting with `--read-only` keeps monitor changes locked until you quit. |
| **Manual control** | Change inputs and values in the main window or tray. This is the normal startup mode when you previously selected Windows monitors. |
| **Enable automation** | Also allow schedules, application rules, brightness sync and external control for the current session. Review your targets first. |

To control real displays after a read-only check, restart DDCFlow without `--read-only`. **Lock automation** leaves manual control available. Choose **Read only** to block manual changes too. Your session continues while DDCFlow runs in the tray.

<details>
<summary>Updating DDCFlow and transferring existing settings</summary>

**Updating to 0.5.2** · Quit DDCFlow from the system tray and run the new installer. If you use the ZIP with portable storage, extract it into the same folder and update your shortcuts to point to the new executable.

If you disabled DDCFlow in Task Manager, startup stays off after the update. To launch the app at your next sign-in, turn on **Settings → Windows integration → Start with Windows**.

**If you are upgrading directly from 0.3.15**, recreate your profile shortcuts because the installed program is now called `DDCFlow.exe`. If a separate edition already uses the same Start menu shortcut, rename that shortcut and choose an empty folder for this installation.

To copy settings from a separate older installation, see the [migration guide in German](GUIDE.md#vorhandene-einstellungen-übernehmen). Review the display mappings and active rules afterwards.

</details>

### Turn one monitor on or off

1. Go to **Settings → Monitor power**. Enable **Allow power control** for the intended monitor. This is off by default for each display.
2. Under **Monitors**, select its tile. Open **⏻** next to the clock and choose **Turn on**, **Standby**, **Turn off** or **Check status**. Checking status only reads the display. The menu also links directly to the power settings.
3. Before standby or power off, check the number, name and model in the prompt. Press **Esc** to cancel.

**Important** · Standby or power off can break the DDC/CI connection. Keep the physical power button within reach, especially on your last active screen. A sent command remains unconfirmed until the monitor reports the requested state. The door and arrow in the tray menu only quit DDCFlow.

Specify one unambiguous display number, name or model per command. **Results appear in the DDCFlow window.** For Windows monitors, enable automation in the running session before requesting changes. Standby and power off also need the second permission for that display. Confirm each external change in DDCFlow. Starting the app with a command leaves automation locked.

| Command for the installed app | Effect |
| --- | --- |
| `DDCFlow.exe 1 power status` | Read the power state. |
| `DDCFlow.exe 1 power on` | Request power on if the monitor still responds. |
| `DDCFlow.exe 1 power standby` | Request standby. |
| `DDCFlow.exe 1 power off` | Request power off. |

## Profiles and history

### Create an evening profile

1. Choose **Profiles → New profile** and name it “Evening”.
2. Leave the input set to **Unchanged**. Open **Values** next to a monitor, select **Brightness** and set it to 25% with the slider or number field. To mute the monitor, select **Volume** and enter 0.
3. Choose **Save**. The settings take effect when you choose **Apply**. Grey percentages next to unchecked controls are for preview only.

Under **Monitors → Quick switch → New profile**, choose which confirmed inputs and last known values to copy by category. To copy the available values for a single monitor into the draft, expand its row and choose **Use current values**.

### Combine inputs and values

Each monitor has its own row on the profile card. The arrow points to the selected input. Compare brightness, contrast and volume in the columns alongside it. In narrow windows the values appear just below each monitor. DDCFlow applies selected values before switching inputs. If a required monitor or value is unavailable, the assignment stays saved. After a partial change, check your monitors and value history before applying the profile again. Existing input profiles keep working without any edits.

The three demo profiles show how to switch all your displays or just one.

| Profile | Center, top and left | Right |
| --- | --- | --- |
| **Laptop** | DisplayPort 1 | DisplayPort 1 |
| **Desktop** | HDMI 1 | HDMI 1 |
| **Console** | Unchanged | HDMI 1 |

Choose the actual connections for your own profiles. Under **Inputs**, you can rename displays and give each port a descriptive label. Use the star to add your favorite profiles to the tray menu.

<details>
<summary>See an example with four monitors and two different inputs</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/cards-en-dark.png">
    <img src="docs/screens/cards-en-light.png" width="100%" alt="Profile card with one row per monitor. The top and centre displays use DisplayPort 1, the left and right displays use HDMI 1.">
  </picture>
</p>

</details>

<details>
<summary>See the Console profile in the editor</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/editor-en-dark.png">
    <img src="docs/screens/editor-en-light.png" width="100%" alt="Edited Console profile with HDMI 1, 35% brightness and 0% volume on the right display. Contrast stays unchanged.">
  </picture>
</p>

</details>

### Restore an earlier value

**History → Value changes** lists the last 100 successful changes to brightness, contrast and volume. The **clock next to the monitor name** opens that display’s history. Use **All values** to filter by control.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/history-en-dark.png">
    <img src="docs/screens/history-en-light.png" width="100%" alt="The first entry shows the mouse wheel changing brightness from 50 to 56 percent. Contrast and volume changes follow.">
  </picture>
</p>

In the first entry, brightness went from **50% to 56%**. Select **50%** to the left of the arrow, check the monitor and value, then select **Confirm**. A successful restore adds a new entry. If you restore brightness on a sync source, other displays in the group may follow.

Mouse wheel changes take effect immediately. After a **1.5-second pause**, DDCFlow groups the steps for each display and control into one entry. Returning to the original value in the same gesture leaves no entry. **Automations** keeps a separate list of the last 100 runs and their outcomes.

## Tray and mouse controls

**Right-click** the DDCFlow icon in the Windows notification area to open quick controls. Choose a monitor at the top, adjust a value or activate a favorite profile. Pin the menu to keep it open when you switch apps. **Left-click** the DDCFlow icon to return to the main window.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/tray-en-dark.png">
    <img src="docs/screens/tray-en-light.png" width="430" alt="Quick controls for the center display with three sliders, an input selector and two favorite profiles, Laptop and Desktop.">
  </picture>
</p>

Under **Controls**, assign the mouse wheel and middle button to one monitor or a group. For example, set up **Ctrl + Alt + wheel** to adjust brightness while reading. The on-screen display briefly shows the new value. Under **Tray icons**, you can keep a value visible next to the clock.

## Automation

### Match brightness across displays

Create a group in **Controls → Monitor groups**. Under **Automation**, choose **Sync brightness**, a source display and a target group. In this example, **Left** and **Right** follow the brightness of **Center**. **Top** stays independent.

<details>
<summary>See the source and targets in the brightness sync dialog</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/sync-en-dark.png">
    <img src="docs/screens/sync-en-light.png" width="100%" alt="The teal center monitor is the source. The blue left and right displays follow it. The top display is unlinked.">
  </picture>
</p>

</details>

### Schedules and application rules

- **Dim your displays in the evening.** Choose **New schedule** and select sunset. Use the offline city search, choose the days, target group and brightness level, then set a gradual transition.
- **Switch when an app opens.** Under **Automation → Rules**, choose an app and a profile to activate when the app starts or its window is maximized. Choose a follow-up profile for when the condition ends.
- **Take a break.** Select **Skip once** to miss a single occurrence. **Vacation mode** pauses automation for a date range.

Schedules require DDCFlow to be running. Keeping it in the tray is enough. Missed events are skipped.

## Import from ClickMonitorDDC

Select **Profiles → Import ClickMonitorDDC XML settings** and choose your `ClickMonitorDDC.xml`. Review the display mappings and suggested profile names. DDCFlow imports entries that only switch inputs. It skips mixed commands and brightness changes. Importing creates profiles and leaves the active inputs unchanged.

<details>
<summary>See two valid entries and one skipped command</summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screens/import-en-dark.png">
    <img src="docs/screens/import-en-light.png" width="100%" alt="Two input switches are selected for import. A brightness command is skipped with an explanation.">
  </picture>
</p>

</details>

## Stream Deck and local API

1. Extract the [Stream Deck module](https://github.com/DokuKaefer/DDCFlow/releases/download/v0.5.2/DDCFlow-0.5.2-StreamDeck.zip) for Stream Deck 7.1 or later. Keep DDCFlow running while you use it.
2. Enable **Settings → Stream Deck and local API → Allow local access**. Choose **Open API tester** to check the connection and read the profile list without switching inputs.
3. The first press selects the first profile. Hold the key for at least **0.75 seconds** to cycle through profiles. Tap to request the selected profile. You may still need to confirm the switch in DDCFlow.

External profile requests for Windows monitors require automation to be enabled. The local API lets programs running under your Windows account read profile names and monitor values. Enable it only when needed.

<details>
<summary>Desktop shortcuts and PowerShell commands</summary>

Choose **Create desktop shortcut** for the profile you want. You can also assign a keyboard shortcut in the profile editor. Open DDCFlow first. For Windows monitors, a desktop shortcut or forwarded profile command opens one confirmation with all targets. The API tester uses the same confirmation. External profile requests and global shortcuts for Windows monitors require automation to be enabled for the session.

Run the following examples individually from the installation folder.

| Command | Effect |
| --- | --- |
| `.\DDCFlow.exe --sandbox` | Opens an isolated simulation without saved settings. |
| `.\DDCFlow.exe --sandbox --api-test` | Opens the API tester with simulated responses. |
| `.\DDCFlow.exe --read-only` | Starts with monitor changes locked. Quit any running instance first. |
| `.\DDCFlow.exe --profile "Laptop"` | Requests the named profile. When control is enabled, this can change inputs and monitor values. |

</details>

## Troubleshooting

| What you see | What to try |
| --- | --- |
| DDCFlow is disabled in Task Manager’s **Startup apps** list. | Turn on **Settings → Windows integration → Start with Windows** in DDCFlow. The switch also reflects changes you make in Task Manager. |
| The screen stays blank after switching. | Select the previous input using the monitor buttons. Check whether the other computer is sending a video signal. |
| DDCFlow shows **Sent**. | Select **Refresh** to see which input the monitor reports. |
| An input is missing. | Choose **Inputs → Detect inputs again**. Check DDC/CI on the display and try a direct connection without a dock or adapter. |
| A slider has no effect. | Open **Diagnostics → Read values**. In the VCP explorer, use **Read code** to query one function, such as `0x10` for brightness. |
| A previous percentage is unavailable. | Check that the monitor is connected, the control is supported and changes are allowed. The button is also disabled if the display is already at the target value. |

## Privacy

**Update checks** · Choose **Settings → Updates → Check for updates** to check the latest stable release once. After a successful check, use the link below the result to open that release on GitHub, even if it is already installed. When an update is available, **View changes** shows a short summary with the main changes. Automatic checks are off by default. Click **Confirm** once in the main window to turn them on. Choose **Cancel** or press Esc to leave them off. You can choose once a day, once a week or every 30 days. A bell by the changelog and in the tray menu leads to the changes. Choose **Later** to hide the reminder until the next successful check or **Skip this version** to dismiss it for that release.

GitHub sees your IP address during each check. DDCFlow uses no sign-in or cookies and sends no device data, usage data or installation ID. It compares versions locally. Your browser opens only when you click the version link or **Open release on GitHub**. Your browser’s own privacy settings apply. The notice does not independently verify the release. DDCFlow never downloads or installs updates.

DDCFlow stores separate settings for Simulation and Windows monitors. Backups can contain your labels, display mappings, history and chosen location. Review diagnostic reports before sharing them. All screenshots on this page use simulated displays and example data.

<details>
<summary>Change storage location and back up settings</summary>

**Starting with 0.4.6**, Windows monitor settings live in `%APPDATA%\DDCFlow\Settings.json`. In portable mode, look in `DDCFlow.data` beside the executable. Simulation continues to use `simulator.json`. **Settings → Storage** shows the active path.

Quit the old version from the system tray. On first launch, DDCFlow backs up your settings and profiles in `backups\before-migration-…` and transfers them automatically. You can leave the files in place. If you already copied `windows.json` into the new folder, DDCFlow still uses the active file from the old folder. An existing valid `Settings.json` in the current format takes priority.

Choose **Settings → Configuration backups → Export JSON**. Use **Open backups** to find the saved files. When you select **Import JSON**, you can check display mappings before restoring settings. Your local history is preserved.

Choose **Use portable mode** to store data alongside the executable. Check for existing settings at the destination before switching. DDCFlow creates a backup before replacing them. If you want to share DDCFlow, use the original ZIP from the release so your settings and backups stay private.

</details>

<details>
<summary>How do I quit DDCFlow completely?</summary>

Right-click the DDCFlow icon in the tray and choose **Quit** in the lower right. Closing the window to the tray keeps enabled schedules and rules running.

</details>

[Manual in German](GUIDE.md) · [Source code for v0.5.2](https://github.com/DokuKaefer/DDCFlow/tree/v0.5.2) · [License](LICENSE) · [Dependencies and city data](licenses/Dependencies.md) · [Icons](licenses/Lucide.txt)
