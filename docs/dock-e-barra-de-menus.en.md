# Dock and menu bar (Sequoia) — specification

[Français](dock-e-barra-de-menus.fr.md) · English · [Русский](dock-e-barra-de-menus.ru.md) · [Português — original](dock-e-barra-de-menus.md)

*Documentation translation from upstream WacOS, original Git blob `1e075051bcd8f74b79d97cb2a189f356f82cbd68`. This specification describes the historical C++ phase mentioned in the source, not a qualification of the current build. Original attribution and licence unchanged.*

Program: `bin\Shell.exe` (`src\shell\`). Runs on top of Explorer at this stage: hides the Windows taskbar while open and restores everything on exit (logo menu → “Quit Shell”).

Measurements in points (pt = px at 100%). Where no official number exists, use the measured system value and keep it configurable in `%APPDATA%\Shell\ajustes.txt`.

## Menu bar (top)

| | Sequoia | Here |
|---|---|---|
| Height | 24 pt (screens without a notch) | 24 pt |
| Background | translucent, wallpaper-tinted | Windows acrylic, dark/light tint according to theme |
| Font | SF Pro 13 pt; application name bold | SF Pro Text (if installed) / Inter / Segoe UI, 13 pt |
| Open item highlight | translucent rounded rectangle | same (4 pt radius) |

Left to right: **logo** (project's own, not Apple's) · **active application name** (bold) · **application menus**.
Right to left: **clock** (“Sat 7 Nov 10:45”) · **Control Center** · **Spotlight** · **status icons** (application tray, see `estudo-bandeja.md`).

Logo menu (equivalent to the Apple menu):

| Mac | Windows |
|---|---|
| About This Mac | About This Computer → `ms-settings:about` |
| System Settings… | `ms-settings:` |
| App Store… | Microsoft Store |
| Recent Items ▸ | latest items from `shell:Recent` |
| Force Quit… | Task Manager |
| Sleep / Restart… / Shut Down… | sleep / restart / shut down (with confirmation) |
| Lock Screen | `LockWorkStation` |
| Log Out *user*… | logoff (with confirmation) |

Active application menus: if the window has a Win32 menu (`GetMenu`), the application's **real menus** appear in the bar with the project's visual styling and the chosen item is sent to the program (`WM_COMMAND`). Programs without menus (most modern ones) receive the application menu (About, Hide, Hide Others, Show All, Quit) and the **Window** menu (Minimize, Zoom, Bring All to Front, list of windows), as on Mac.

## Dock

| | Sequoia | Here |
|---|---|---|
| Icon size | 48 pt (default) | 48 pt |
| Magnification | off by default; up to 128 pt | same (`ampliacao=1` enables it) |
| Background | rounded translucent glass, thin light border | acrylic + drawn border |
| Open app indicator | small dot below the icon | 4 pt dot |
| Name | label above icon on hover | same |
| Open app | icon bounces until app opens | same (stops when window appears) |

Sections: **Files** (Finder, always first) · pinned apps · (separator) · open unpinned apps and recent apps · (separator) · **Downloads** · user folders · minimized windows · **Trash**.

- Click: opens the app; if already open, brings all its windows forward (restores minimized windows).
- Right-click (open app): list of windows · Options ▸ (Keep in Dock, Open at Login, Show in Finder) · Show All Windows · Hide · Quit. Closed app: Options ▸ · Open.
- Drag to reorder; drag outside and release to remove.
- Downloads: clicking shows the most recent items; “Open in Finder”.
- User folders: one per line in `%APPDATA%\Shell\dock-pastas.txt` (environment variables supported; `#` denotes a comment). They are placed between Downloads and minimized windows, as on Mac. Click opens the folder in Finder; right-click → “Open in Finder” / “Remove from Dock”; dragging files to the icon moves them to the folder (with undo). Known folders (Desktop, Documents, Downloads, Music, Pictures and Videos) have their own glyph; others use the standard blue folder.
- Trash: empty/full icon; click opens; right-click → Empty Trash.
- First time: apps pinned to the Windows taskbar become Dock's pinned apps.

## Known exceptions (at this stage)

- Minimized windows are restored by the application icon (Mac “Minimize windows into application icon” option); no thumbnails at the right of the Dock or “genie” effect yet.
- Main monitor only.
- Trash opens in Explorer until Files gains the Trash view.
- Control Center Wi-Fi/sound/battery open Windows pages; sliders come later.
