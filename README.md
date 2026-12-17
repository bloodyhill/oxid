<p align="center"><img src="assets/logo.png" alt="Oxid" width="132"></p>

<h1 align="center">Oxid</h1>

<p align="center"><b>A Liquid Glass dock for Windows.</b><br>Slim, dark, real refracting glass, drawn on the GPU. Built on <a href="https://github.com/Lemxy/WinRust">WinRust</a>.</p>

<p align="center">
  <a href="https://github.com/bloodyhill/oxid/releases/latest"><b>Download</b></a> ·
  <a href="#install">Install</a> ·
  <a href="#settings">Settings</a> ·
  <a href="#build-it-yourself">Build</a> ·
  <a href="https://mayounis.com/oxid/">Website</a>
</p>

<p align="center"><img src="assets/screenshots/dock.png" alt="The Oxid dock: Start, search, Task View, apps, tray, notifications and the clock on one strip of glass"></p>

Oxid replaces the look and the feel of the WinRust bar with a dock: one slim strip of glass close to the bottom
edge, your apps in the middle, the things you reach for all day on both ends. Start, the Control Center, the calendar
and every menu are drawn on the same glass.

Oxid needs [WinRust](https://github.com/Lemxy/WinRust): it is a new look for WinRust's bar, with a settings app of its
own. Everything WinRust's bar does still works.

> [!NOTE]
> Oxid is an independent project. It is not part of WinRust and is not affiliated with its author. Download it only
> from this repository's [Releases](https://github.com/bloodyhill/oxid/releases).

## What you get

- **Liquid Glass.** The dock and its panels refract and blur what is behind them, with a rim of light, rendered by
  [rust-glass](https://github.com/MasterKPG/rust-glass). Light, dark or following Windows. Tint and clarity are yours.
  When something moves behind the dock the glass blends into the new view over a second instead of jumping; how
  often it looks is a setting.
- **A slim dock.** Start, search (a pill, just an icon, or nothing), Task View, your apps with a line under the
  running ones, the tray, a notification bell and the clock on one line.
  Its height and the size of its icons are set apart, each from XS to XL (Oxid settings, Dock).
  The clock, the typing language (EN, AR) and the status symbols follow the dock's height.
  Rest the pointer on a running app to see its windows, then move up and pick one.
- **Full screen your way.** Maximized apps either stop above the dock or take the whole screen, and you choose the
  opposite for single apps. Over a full-screen app the dock gets out of the way and comes back the moment the pointer
  touches the bottom edge, or stays.
- **A notch where the dock was.** Over a full-screen app the dock folds into a miniature of itself on the bottom
  edge, in the same glass: the icons of the apps that run, a dot under the one in front, the typing language, the
  battery and the time. Clicks pass through it. Point at it and the dock stands up. Or have the dock hide
  completely, as before (Oxid settings, Dock).
- **Start with quick access.** Pinned apps as tiles over the list, six a row: two rows unless you set one to four,
  and more pins than the rows hold add a row. The apps you open most fill up the rest, unless you switch that off.
  Right-click a tile or a row to open it as administrator, find its file, or pin or unpin it.
- **Recent apps first.** Under the tiles the list opens with the apps you just installed (marked New until you open
  them), then the ones you used last, then everything from A to Z.
- **Places and tools beside the list.** A slim column on the right: File Explorer, Downloads, Documents, Settings,
  Microsoft Store, Installed apps, Terminal and Task Manager, or your own pick of 22, among them Control Panel,
  Device Manager, Disk Management, Run and the Recycle Bin.
- **Your account and the power buttons at the foot.** Your picture and name (a click opens your account), then lock,
  sleep, hibernate, restart and shut down. When a Windows update waits for a restart the last two get a dot and
  become Update and restart and Update and shut down.
- **A Control Center of the same glass.** Wi-Fi, Bluetooth, the hotspot and airplane mode with what they are set to,
  five round switches under them, brightness and volume, the sound output with a list to switch it (a right-click
  on the dock's speaker opens that list directly), the player, the battery. Drag any switch to any place.
- **An island that keeps out of the way** (off until you switch it on: right click the dock, Settings, Island).
  At rest it is a tiny dim line at the top of the screen, or nothing at all, and clicks go through it. It shows
  itself for a moment when something changes: the volume, the brightness, Caps Lock, the sound output, the
  charger, a new track, a reminder. Rest the pointer on the top edge and it opens: the track with its position
  and controls, or the time and date, and buttons for mute, the next sound output, a screenshot and a timer.
  It closes when the pointer leaves or lies still for five seconds, and it stays away over a full-screen app.
- **Print Screen starts with the area.** Draw the part of the screen to copy; the whole screen at once is a
  switch in Bar settings. A notice follows the picture: click it to mark the picture up in Snipping Tool
  before you paste or send it.
- **Show the desktop** with a click in the empty bottom right corner. Click again and your windows are back.
  Not while a film or a game has the whole screen: that corner is theirs.
- **Real names and icons.** Store apps show their own logo and the name they have in the Start menu.
- **Shortcuts** (the "Oxid shortcuts" mod): `Win+Alt+N` next window of the app in front, `Win+Alt+H` hide the
  others, `Ctrl+Alt+Q` quit the app with all its windows.

<p align="center"><img src="assets/screenshots/settings.png" alt="Oxid's settings window" width="720"></p>

## Install

You need Windows 10 or 11 (x64) and [WinRust](https://github.com/Lemxy/WinRust) installed with its bar. Oxid is built
from WinRust 0.8.4.

1. Download `oxid-…-windows-x64.zip` from [Releases](https://github.com/bloodyhill/oxid/releases/latest) and extract it.
2. Double-click `install.cmd` and approve the administrator prompt.

The installer swaps WinRust's `topbar.exe` for Oxid's (the stock one is kept next to it as `topbar.stock.exe`), adds
the settings app, the Inter font and the shortcuts mod, and switches the bar's style to Oxid. Your previous style and
colors are kept.

After a first install a welcome page opens with the five choices that shape the dock most: light, dark or following
Windows, the accent, the size, search, and whether maximized windows stop above the dock. It starts out the way
that suits most people, so **Done** is enough. It is one click away later too (Oxid settings, Welcome page).

**Uninstall:** double-click `uninstall.cmd`. The stock bar, your previous style and your colors come back.

> [!WARNING]
> The programs are not code-signed, so SmartScreen may warn before running them. A WinRust update puts the stock bar
> back: run `install.cmd` again after one.

## Settings

Right-click the dock and choose **Oxid settings**, or open **Oxid** from the Start menu. Changes apply at once.

| Page | What you can set |
| --- | --- |
| Appearance | Liquid Glass on or off, light / dark / auto, tint, clarity, how often the glass refreshes (off, 1, 2, 5 or 10 s), accent color, font (Inter, Segoe UI Variable, Segoe UI) |
| Dock | Icon size, roundness, maximized apps (with the dock below or full screen, and the apps that do the opposite), what the dock does over a full-screen app, search (off / icon / pill), Task View, notifications, the line under running apps |
| Start & Clock | Quick access, its rows and whether the apps you open most fill it up, recent apps first (off, 4, 6 or 8), the mod store row, the side list and which places and tools are in it, seconds in the clock |

The settings are plain text files in `%ProgramData%\WinRust` (`glass.txt`, `dock-apps.txt`), read again every second.

## Good to know

- The Windows key still opens Windows' own Start menu. Click the dock's Start button for Oxid's.
- The number on the notification bell appears only when Windows lets the bar read your notifications.
- With any app set to full screen, the dock keeps no strip of the screen, so snapped windows also reach under it.
- Liquid Glass needs a GPU. Switched off, the dock is a plain dark surface that costs almost nothing.
- The bar uses about 230 MB of memory with Liquid Glass on, and next to no CPU while idle.
- The bar keeps a short diary in `%ProgramData%\WinRust\oxid-diary.txt`: when it started and ended, what stopped it
  if it stopped by itself, and which windows came up while a full-screen app was in front. It is there to look into
  a fault afterwards, stays under 100 KB and never leaves your computer.

## Build it yourself

With git and [Rust](https://rustup.rs) (stable, MSVC toolchain) on Windows:

```powershell
git clone https://github.com/bloodyhill/oxid
cd oxid
.\build.ps1
```

That writes `dist\oxid-<version>-windows-x64.zip`.

This repository holds only Oxid's own code. WinRust is a dependency, and it has no way yet to load a look from outside,
so the build fetches the WinRust commit named in `winrust.lock` into `build\winrust`, applies Oxid to it and builds the
bar from the result. Moving to a newer WinRust means changing that commit and making the patch apply again.

| Path | What |
| --- | --- |
| `winrust.lock` | The WinRust version and commit Oxid is built on |
| `patches/winrust.patch` | What Oxid changes in WinRust's own files: the style, its settings, the hooks in the bar and its menus |
| `overlay/plugins/topbar/src/mac.rs` | The dock: layout, painting, the desktop corner, full screen per app |
| `overlay/plugins/topbar/src/liquid.rs` | The glass: what is behind a window is copied once, rendered by rust-glass off screen, cached |
| `overlay/plugins/oxid-settings` | The settings app |
| `overlay/vendor/rust-glass` | rust-glass 0.4.0 with two small changes (`patches/rust-glass-0.4.0.patch`) |
| `installer/` | What ships next to the programs: installer, uninstaller, the font, the shortcuts mod, licences |
| `site/` | The page at mayounis.com/oxid |

To work on Oxid, edit in `build\winrust` after a first build, build again with `.\build.ps1 -KeepTree`, then run
`.\capture.ps1`: it writes your changes back into `patches/` and `overlay/`.

## Credits and licences

- [WinRust](https://github.com/Lemxy/WinRust) by Lemxy: the bar Oxid is built on. MIT or Apache-2.0.
- [rust-glass](https://github.com/MasterKPG/rust-glass) by MasterKPG: the Liquid Glass renderer and the settings
  app's interface. MIT or Apache-2.0.
- [Inter](https://rsms.me/inter/) by Rasmus Andersson: the typeface. SIL Open Font License 1.1.
- [PixelPerch](https://github.com/Rover1218/PixelPerch) by Rover1218: where the island's notices, timer and
  quick buttons come from as ideas. None of its code is used.

Oxid is under the same terms as WinRust: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice.
`patches/winrust.patch` quotes lines of WinRust's source, which stay under WinRust's licence. The licence texts of everything above ship in the release's `licenses` folder.
