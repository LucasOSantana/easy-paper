# Easy Paper

A lightweight, local-first, instant wallpaper selector for Windows, inspired by Linux Wayland setups (Hyprland / Quickshell). It floats seamlessly over your desktop with a transparent background, presents your wallpapers in a 3D perspective carousel, and applies your chosen wallpaper with a single click.

![Easy Paper Preview](Preview.png)

---

## Features

- **Instant Toggle via Global Shortcut**: Summon or dismiss the selector anytime from anywhere with a customizable hotkey (default: `Win + J`).
- **Linux Rice Aesthetic (Hyprland / Quickshell Style)**: Fully transparent frameless overlay spanning 100% screen width and 70% height, centered vertically.
- **Darkroom Theme**: A photographic-darkroom look across the app: warm carbon surfaces, a single red safelight accent, film-frame numbering, easel crop marks on the focused wallpaper and a contact-sheet layout for online results.
- **3D Perspective Carousel**: Smooth 3D coverflow carousel with depth, perspective rotation, and interactive navigation (mouse wheel, keyboard arrows, or clicking).
- **Vertical 9:16 Wallpapers**: Displays vertical cards with center-cropped thumbnails so more wallpapers fit across your screen simultaneously.
- **Multi-Monitor & Per-Monitor Support**: Automatically summons on the monitor where your cursor is currently located, applying the selected wallpaper exclusively to that monitor without altering other displays.
- **High-Performance Thumbnail Caching**: Automatically creates and caches sharp 450x800 Lanczos-filtered thumbnails in a local `.cache/thumbnails` folder, keeping resource usage minimal even with large 4K/8K wallpaper collections.
- **One-Click Native Wallpaper Switching**: Seamlessly updates your desktop background using Windows Shell COM APIs (`IDesktopWallpaper`) with automatic fallback to `SystemParametersInfoW`, with a short "developing print" animation as feedback.
- **Search & Favorites**: Press `/` in the selector to filter wallpapers by name (any order, ignoring case and accents), `F` to favorite the one in focus and `Tab` to switch between all wallpapers and favorites only.
- **Keyboard-First Library**: Jump to the first/last wallpaper, focus a random one, move a wallpaper to the Recycle Bin or show it in Explorer without leaving the selector (see [Keyboard Shortcuts](#keyboard-shortcuts)).
- **Automatic Rotation**: Let the wallpaper change on its own, either every time Windows starts or on an interval (15 minutes to 24 hours, or a custom value from 5 minutes to 7 days). Choose **Shuffle** (every wallpaper before any repeats) or **Random**, from all wallpapers or **favorites only**; each monitor gets a different image. Time the PC spends asleep counts toward the interval.
- **Original Wallpaper Backup**: On first run, the wallpaper you had before installing Easy Paper is copied into your wallpaper folder as `Original wallpaper.<ext>`, so you can always go back to it. It runs only once and never duplicates an image that is already in the folder.
- **Online Wallpaper Search**: From **Settings > Online Sources**, search and download straight into your folder from:
  - [Wallhaven](https://wallhaven.cc): works right away, filtering by sorting, aspect ratio and your screen resolution.
  - [Unsplash](https://unsplash.com) and [Pexels](https://www.pexels.com): use your own free API key (see [Online Sources](#online-sources)).
- **Accent Color from Wallpaper**: Let Windows pick its accent color (Start, taskbar, window borders) from the current wallpaper and update it every time the wallpaper changes. Turn it on in **Settings > Appearance**; turning it off keeps the last color picked.
- **Transparent Taskbar (Windows 11)**: Removes the taskbar background so your wallpaper shows through, similar to TranslucentTB. Reverted when Easy Paper quits.
- **In-App Updates**: Checks for a new version once when the app starts (or manually with **Check for updates**). When one is out, **Install & restart** in the Settings sidebar downloads it, verifies its signature and installs it, no manual download needed.
- **English & Portuguese**: The whole app (selector, Settings, tray menu and messages) is available in English and Brazilian Portuguese. By default it follows the Windows display language; change it in **Settings > Appearance**.
- **Starts with Windows**: Registers itself to launch at sign-in, so the shortcut and automatic rotation are always available.
- **Backup & Sync**: Export your settings and favorites (optionally with every wallpaper) to a folder and restore them later, or keep them in sync across PCs through a folder in OneDrive, Dropbox or Google Drive (see [Backup & Sync](#backup--sync)).
- **System Tray Integration**: Resides discreetly in the Windows system tray / notification area with options to open the selector, change to the next wallpaper, turn automatic rotation (or favorites-only rotation) on and off, open the wallpaper folder or settings, reload the shortcut, or quit.

---

## How It Works

1. **Summon**: Press your shortcut (default `Win + J`) or left-click the tray icon. The selector smoothly appears on top of your windows on the monitor where your cursor is positioned.
2. **Browse**:
   - Scroll horizontally or vertically with your **mouse wheel**.
   - Navigate using **`Left Arrow` (`←`)** and **`Right Arrow` (`→`)**.
   - Press `/` to search by name, or `Tab` to show only your favorites.
3. **Apply**: Click a card or press `Enter` / `Space`. The print "develops" under the safelight, your Windows wallpaper changes instantly on that monitor, and the selector dismisses itself.
4. **Dismiss**: Click outside the window, press `Esc` or press the global shortcut again to hide it at any time.

### Keyboard Shortcuts

| Key | Action |
| :--- | :--- |
| `←` / `→`, mouse wheel | Previous / next wallpaper |
| `Home` / `End` | First / last wallpaper |
| `Page Up` / `Page Down` | Jump 5 wallpapers |
| `Enter` / `Space` | Apply the wallpaper in focus |
| `/` or `Ctrl + F` | Search by file name |
| `Tab` | Switch between all wallpapers and favorites |
| `F` | Add or remove the wallpaper in focus from favorites |
| `R` | Focus a random wallpaper |
| `Delete` | Move the wallpaper in focus to the Recycle Bin (asks first) |
| `Ctrl + O` | Show the wallpaper in Explorer |
| `Ctrl + ,` | Open Settings |
| `?` | Show all shortcuts |
| `Esc` | Clear the search, or close the selector |

---

## Configuration

Most options are available in the **Settings** window: right-click the Easy Paper icon in the system tray and select **"Settings"**, or press `Ctrl + ,` while the carousel is open.

Everything is saved in a `config.json` file on your machine:

```text
%AppData%\easy-paper\config.json
```
*(Full path: `C:\Users\<YourUsername>\AppData\Roaming\easy-paper\config.json`)*

### Configuration Structure

<!-- The "super" shortcut means Windows key -->

```json
{
  "shortcut": "super+j",
  "images_path": "C:\\Users\\your_user\\Pictures\\Easy paper",
  "taskbar_transparent": false,
  "auto_rotate": {
    "enabled": false,
    "trigger": "interval",
    "interval_minutes": 180,
    "order": "shuffle",
    "favorites_only": false
  },
  "original_wallpaper_saved": true,
  "favorites": ["mountains.jpg", "night city.png"],
  "sync": {
    "folder": ""
  },
  "settings_updated_at": 1763470000000,
  "language": "system"
}
```

### Options

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `shortcut` | `string` | `"super+j"` | Global hotkey combination to toggle the window (e.g. `alt+space`, `ctrl+shift+p`, `super+w`). |
| `images_path` | `string` | `Pictures\Easy paper` | Absolute path to the folder containing your wallpapers (`.png`, `.jpg`, `.jpeg`, `.webp`, `.bmp`). |
| `taskbar_transparent` | `boolean` | `false` | Makes the Windows 11 taskbar transparent. Toggle it from **Settings > Taskbar**. |
| `accent_from_wallpaper` | `boolean` | `false` | Lets Windows pick its accent color from the wallpaper. Toggle it from **Settings > Appearance**. |
| `auto_rotate.enabled` | `boolean` | `false` | Turns automatic rotation on. Configure it from **Settings > Wallpapers**. |
| `auto_rotate.trigger` | `string` | `"interval"` | `"interval"` to change every `interval_minutes`, or `"on_startup"` to change once each time Windows starts. |
| `auto_rotate.interval_minutes` | `number` | `180` | Minutes between changes, from `5` to `10080` (7 days). |
| `auto_rotate.order` | `string` | `"shuffle"` | `"shuffle"` shows every wallpaper before repeating any; `"random"` picks any wallpaper each time. |
| `auto_rotate.favorites_only` | `boolean` | `false` | Rotate through favorites only. Uses every wallpaper while there are no favorites. |
| `favorites` | `string[]` | `[]` | File names (inside `images_path`) marked as favorite. Managed from the selector with `F`. |
| `sync.folder` | `string` | `""` | Folder used to sync settings between PCs. Empty means sync is off. Set it from **Settings > Backup & Sync**. |
| `settings_updated_at` | `number` | `0` | Set automatically: time of the last change to the synced settings, used to decide which PC has the newest version. |
| `language` | `string` | `"system"` | Interface language: `"system"` (follow Windows), `"en"` or `"pt-BR"`. Change it from **Settings > Appearance**. |
| `original_wallpaper_saved` | `boolean` | `false` | Set automatically after the first-run backup of your original wallpaper. Set it back to `false` to run the backup again on the next start. |

> **Tip**: After editing `config.json` by hand, right-click the tray icon and select **"Reload Shortcut"** to apply a new shortcut without restarting the application.

### Backup & Sync

Open **Settings > Backup & Sync**.

- **Export backup** creates an `Easy Paper backup <date>` folder with `easy-paper-backup.json` (shortcut, taskbar, rotation, language and favorites) and, if **Include wallpaper images** is on, a `wallpapers` folder with a copy of every image.
- **Restore backup** reads an `easy-paper-backup.json`, replaces those settings and copies back any image from its `wallpapers` folder that is missing from your wallpaper folder. Your wallpaper folder location is never changed.
- **Sync between PCs**: choose a folder that a cloud app syncs (OneDrive, Dropbox, Google Drive). Easy Paper keeps `easy-paper-sync.json` in it, checks it every minute and whenever you change a setting, and the newest change wins. When the folder already has settings from another PC, you choose which ones to keep.

Wallpaper images are not synced. To have the same images on every PC, keep your wallpaper folder inside the same cloud folder.

### Online Sources

Wallhaven needs no setup. Unsplash and Pexels require a free personal API key, which each user creates for themselves:

1. Open **Settings > Online Sources** and select the **Unsplash** or **Pexels** tab.
2. Click **Get a free key** and follow the steps shown (create an app on Unsplash, or request a key on Pexels).
3. Paste the key and click **Verify & Save**. Easy Paper tests it with one request before saving.

API keys are **not** stored in `config.json`. They are kept in **Windows Credential Manager** and are only sent to their provider. You can change or remove a key at any time from the bottom of each source tab.

Free limits: Unsplash demo keys allow 50 requests per hour, and Pexels allows 200 requests per hour.

---

## Development & Building

### Prerequisites

- [Node.js](https://nodejs.org/) (v18+ recommended)
- [Rust](https://www.rust-lang.org/tools/install) (latest stable or 2024 edition)
- C++ Build Tools (via Visual Studio Installer with the "Desktop development with C++" workload)

### Getting Started

1. **Clone the repository**:
   ```bash
   git clone https://github.com/LucasOSantana/easy-paper.git
   cd easy-paper
   ```

2. **Install frontend dependencies**:
   ```bash
   npm install
   ```

3. **Run in development mode**:
   ```bash
   npm run tauri dev
   ```

4. **Build for release**:
   ```bash
   npm run tauri build
   ```
   The installer will be located in `src-tauri/target/release/bundle/msi/`.

5. **Run the tests**:
   ```bash
   cd src-tauri
   cargo test --lib
   ```

### Releasing

Installed copies update themselves: the app reads `latest.json` from the **latest** GitHub release, downloads the installer, checks its signature and installs it (**Settings > Install & restart**). Releases are built by the `Release` GitHub Actions workflow.

#### One-time setup

1. Generate the signing key pair (choose a password and keep the private key safe; losing it means installed apps can no longer update):
   ```bash
   npm run tauri signer generate -- -w "$HOME/.tauri/easy-paper.key"
   ```
2. Paste the contents of `~/.tauri/easy-paper.key.pub` into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.
3. In the GitHub repository, go to **Settings > Secrets and variables > Actions** and add:
   - `TAURI_SIGNING_PRIVATE_KEY`: the contents of `~/.tauri/easy-paper.key`
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: the password from step 1

#### Every release

1. Update the version in all three files, keeping them identical:
   - `package.json`
   - `src-tauri/tauri.conf.json` (the version the app reports and compares)
   - `src-tauri/Cargo.toml`
2. Commit, then push a tag `vX.Y.Z` (for example `git tag v1.4.0 && git push origin v1.4.0`).
3. The workflow creates a **draft** release with the `.msi`, its `.sig` and `latest.json`. Review it and click **Publish release**: installed apps see the update from then on.

Drafts and pre-releases are ignored by the update check, so a version can be published as a pre-release for testing without notifying users.

To build locally instead, set `TAURI_SIGNING_PRIVATE_KEY` (and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) before `npm run tauri build`; you then have to write `latest.json` yourself.

### App Icon

All icon sizes are generated from `src-tauri/icons/icon-source.svg`:

```bash
npx tauri icon src-tauri/icons/icon-source.svg
cd src-tauri && cargo clean -p easy-paper
```

The `cargo clean` step is needed because Cargo does not notice icon changes and would keep embedding the old icon in the executable.

### Taskbar Component (`src-tauri/taskbar-tap`)

A DLL loaded into `explorer.exe` through `InitializeXamlDiagnosticsEx` (like TranslucentTB) that hides the taskbar background. It is built by `npm run build:tap`, which `tauri dev` / `tauri build` run first. Changes to the DLL only take effect after restarting Explorer.

---

## Tech Stack

- **Framework**: [Tauri v2](https://v2.tauri.app/)
- **Backend**: Rust (XAML diagnostics DLL for the taskbar, Windows Shell `IDesktopWallpaper` COM API & Win32 API, multi-monitor cursor tracking, `image` crate with Lanczos3 filtering, global hotkeys, system tray, `ureq` for Wallhaven / Unsplash / Pexels / GitHub requests, `keyring` for Windows Credential Manager)
- **Frontend**: React 19, TypeScript, Vite
- **Styling**: Pure CSS with darkroom design tokens (`src/styles/darkroom.css`) and CSS 3D transforms (`perspective`, `transform-style: preserve-3d`)
