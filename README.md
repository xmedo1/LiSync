<p align="center">
  <img src="lisync-app/app-icon.svg" width="96" alt="LiSync icon">
</p>

<h1 align="center">LiSync</h1>

<p align="center">A desktop app for Linux and Windows that syncs song lyrics line by line and saves them as LRC files.</p>

<p align="center">
  <img src="docs/screenshot.png" width="800" alt="LiSync syncing a song">
</p>

## What it does

Play a song, and press Enter each time a new line of the lyrics starts. LiSync writes down the times and saves them as an `.lrc` file next to the song, which music players and servers such as Jellyfin and Navidrome show as synced lyrics.

- **Sync with one key:** Enter gives the next line the current time.
- **Fix as you go:** take the last time back with Backspace, move a time by a step, drag the line markers on the waveform, and edit, insert, split, join or delete lines. Undo and redo cover every change.
- **Slow down without the chipmunk effect:** play at 0.5x to 2x with the pitch unchanged.
- **Instrumental breaks:** an empty line between verses is a break, which gets a time too.
- **Song tags:** the title, artist and album are read from the audio file, can be edited, and you choose which go at the top of the LRC file.
- **Your way:** light and dark themes, five accent colors, three text sizes, shortcuts you can change, English and Polish.
- **Fix existing LRC files:** open one, and LiSync offers it by itself when it sits next to the song, like a TXT file with plain lyrics.
- **A whole folder:** open a folder of songs, see which are synced, half done or left, and go from one to the next with Ctrl+B.
- **Lyrics from LRCLIB:** search [LRCLIB](https://lrclib.net) by the song's title and artist, see which results are as long as your song, and take their plain or already synced lyrics.

LiSync works offline, on your own files. It goes online only when you search LRCLIB, and to check for a newer version at start, which you can turn off in the settings. It plays MP3, FLAC, OGG, WAV and M4A.

## Install

Download the latest version from [Releases](https://github.com/xmedo1/LiSync/releases):

On Linux, LiSync needs a system from 2024 or newer, such as Ubuntu 24.04, Linux Mint 22, Debian 13 or Fedora 40.

| System | File |
|---|---|
| Any Linux | `LiSync_x.y.z_amd64.AppImage`: make it executable (`chmod +x`) and run it |
| Debian, Ubuntu, Mint | `LiSync_x.y.z_amd64.deb` |
| Fedora, openSUSE | `LiSync-x.y.z-1.x86_64.rpm` |
| Windows 10 and 11 | `LiSync_x.y.z_x64-setup.exe` or `LiSync_x.y.z_x64_en-US.msi` |

The Windows installers aren't signed, so SmartScreen may warn about them: choose **More info**, then **Run anyway**.

Every release has a `SHA256SUMS.txt` file. To check a download, put it in the same folder and run:

```sh
sha256sum -c SHA256SUMS.txt --ignore-missing
```

## Usage

LiSync starts in the Text tab. Open a song with **Choose file...** or drop it on the window. If an LRC file with the same name is next to the song, LiSync offers to open it, and the same goes for a TXT file. Otherwise load the lyrics with **Load lyrics...**, drop them on the window, or type or paste them into the big text field. The lyrics can be plain text with one lyric line per line, or an LRC file to fix or finish. An empty line between verses is an instrumental break, which can be synced too.

The window has three tabs:

- **Text**: the song card and the lyrics. The card shows the audio file's format, quality and length; the × button closes the file and keeps the lyrics. The Title, Artist, Album, Lyrics by and Synced by fields are saved in the LRC file; empty ones are filled from the song's tags. Beside the lyrics are each line's number and time. Lines that stay keep their times while you edit; a line changed after it was synced is marked in amber, a new line among synced ones in green, and a line whose time is earlier than the line above in red. **Remove empty lines** takes out every break, and lines in square brackets, which players may read as LRC tags, get a warning with buttons to fix them.
- **Sync**: give the lines their times. The line with the green frame is the one to stamp next; click any line to make it the next one. The toolbar above the list edits, inserts, splits, joins or deletes that line, plays it up to the next one, and moves its time a little earlier or later, alone or together with every later line.
- **Preview**: see the synced lyrics like a music player shows them, with the sung line in the middle. Scroll to look around, and click a line to jump to it.

To work through many songs, open a whole folder with **Open folder...** on the song card, the folder button in the top bar, or by dropping it on the window. A panel slides in from the left with every song in the folder and its subfolders. Each song shows whether it is synced, partly synced (and how many lines) or not yet, and whether an LRC or TXT file is next to it; each folder shows how many of its songs are done. **To do** hides the finished songs, and the search looks through every folder. A song picked there opens with its own lyrics: the LRC file next to it, else the TXT file, else none. The top bar shows how many songs are done, and after a save Ctrl+B brings the panel back for the next one.

The waveform and the player at the bottom stay in every tab. Lines earlier than the line above them are marked red on the waveform too. The speed goes from 0.5x to 2x without changing the pitch, every song starts at 1x, and clicking the speed goes back to 1x. The speaker button next to the volume mutes the sound, and clicking it again brings the volume back.

Loading lyrics can be undone like any other change. LiSync asks before closing or loading other lyrics while synced lines aren't saved, before closing while typed lyrics have no times yet (unless LiSync reopens them next time), and before saving lines without a time or out of order.

The keys below are the defaults; every one can be changed in the settings, and **Change...** in the keyboard shortcuts window goes straight there. In text fields the usual keys work as always; of LiSync's shortcuts only Save, the folder panel and Settings work there, and only with Ctrl or Alt.

| Key or button | Action |
|---|---|
| Space or the play button | play / pause; after the song ends, play it again |
| ← / → or the round arrow buttons | seek back / forward by the seek step (5 s at first) |
| [ / ] or − / + by the speed | slower / faster |
| Ctrl+Z or the undo arrow | undo the last change to the lyrics |
| Ctrl+Y, Ctrl+Shift+Z or the redo arrow | redo it |
| Ctrl+S or Save LRC | save the LRC file, next to the song or where you choose (see the settings) |
| Ctrl+B or the folder button | show or hide the folder panel |
| Ctrl + / Ctrl − / Ctrl 0 | larger, smaller or normal text |
| Ctrl+, or the gear button | open the settings |
| ? or the keyboard button | show every keyboard shortcut |

In the Sync tab:

| Key | Action |
|---|---|
| Enter | stamp the next line with the current time and move to the one after it |
| ↑ / ↓ | move to the line above or below without giving it a time, to sync a line again |
| Backspace | take back the time of the line above and rewind to 3 s before it |
| P | play the line from its time to the next line, then pause |
| F2 or double-click | edit the line's text |
| Ctrl+Shift+S | split the line at the cursor while editing it |
| Ctrl+Enter | insert a line below |
| Ctrl+J | join the line with the next one |
| Delete | delete the line |
| Alt+← / Alt+→ | move the line's time a little earlier / later |
| Alt+Shift+← / Alt+Shift+→ | move this and every later time |

In the folder panel:

| Key | Action |
|---|---|
| ↑ / ↓ | move through the songs and folders |
| → / ← | open or close a folder, or go into it / up to the folder around |
| Enter | open the song |
| Typing | search |
| Space | play / pause |
| Esc or Ctrl+B | close the panel |

| Mouse | Action |
|---|---|
| Click or drag on the waveform | move through the song |
| Drag a line's marker | change that line's time; it stops at the lines around it |
| Ctrl + mouse wheel | zoom in or out around the mouse |
| Mouse wheel | scroll the waveform |
| Buttons above the waveform | zoom in, zoom out, show the whole song |

### Settings

The gear button in the top bar opens the settings:

- **General**: the language (English, Polish or the system's), remember the volume, and reopen the last song, lyrics and folder when LiSync starts.
- **Appearance**: the theme (light, dark or the system's), the accent color, the text size, how the waveform is drawn (bars, peaks or a smooth outline) and the title bar (LiSync's own or the system's). On Windows the window and taskbar icon takes the accent color too; on Linux the desktop shows the icon from LiSync's menu entry, which stays green.
- **LRC file**: which song tags go at the top of the file, your name for Synced by, how several artists are split and joined, where to save, and whether to ask before replacing a file.
- **Syncing**: the reaction time taken off every stamp, the seek step, the fine-tune step, and whether empty lines are breaks.
- **Shortcuts**: change any keyboard shortcut.
- **About**: the version, a link to the source code, whether to check for a newer version at start, and a button to check now.

If the settings file gets damaged, LiSync keeps it as `settings.damaged.json` and starts with the default settings.

## Where LiSync keeps its files

| | Linux | Windows |
|---|---|---|
| Settings | `~/.config/LiSync/settings.json` | `%APPDATA%\LiSync\settings.json` |
| Last song, lyrics and folder, when "Reopen the last song" is on | `~/.config/LiSync/session.json` | `%APPDATA%\LiSync\session.json` |
| Log, with what went wrong if LiSync crashed | `~/.local/share/io.github.xmedo1.lisync/logs/lisync.log` | `%LOCALAPPDATA%\io.github.xmedo1.lisync\logs\lisync.log` |
| Window size and position | `~/.config/io.github.xmedo1.lisync/.window-state.json` | `%APPDATA%\io.github.xmedo1.lisync\.window-state.json` |

If LiSync closes by itself, it says so the next time it starts. Please attach `lisync.log` when you report it.
The LRC file goes next to the song, with the same name (`song.mp3` → `song.lrc`), unless you choose "Ask every time" in the settings.

## Building

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 22.17 or newer and, on Linux, the development files for sound (ALSA), the window (WebKitGTK) and Clang, which builds the part that changes the speed:

| System | Command |
|---|---|
| Debian | `sudo apt install libasound2-dev libwebkit2gtk-4.1-dev libclang-dev` |
| Fedora | `sudo dnf install alsa-lib-devel webkit2gtk4.1-devel clang-devel` |
| Arch | `sudo pacman -S alsa-lib webkit2gtk-4.1 clang` |

For Windows, and for anything else Tauri needs, see the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
git clone https://github.com/xmedo1/LiSync.git
cd LiSync/lisync-app
npm ci
npm run tauri build
```

The packages are in `target/release/bundle/` in the main folder, and the program itself is `target/release/lisync-app` (`lisync-app.exe` on Windows).

## Development

Run the app with live reload:

```sh
cd lisync-app
npm ci
npm run tauri dev
```

Before opening a pull request, run the same checks as CI:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd lisync-app && npm run lint && npm run check
```

`npm run format` formats the frontend. CI also checks the licenses and known vulnerabilities of the Rust dependencies; to do it yourself, install [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and run `cargo deny check`.

To run the formatting, clippy, lint and type checks automatically before every commit:

```sh
git config core.hooksPath .githooks
```

## Project layout

```
lisync-core/          Rust library: playback, speed, lyrics, LRC files, tags, waveform, settings
lisync-app/
  src/                the window: Svelte 5 and SvelteKit
  src-tauri/          the Tauri 2 app, which connects the window to lisync-core
.github/workflows/    CI and releases
```

## Built with

[Tauri](https://tauri.app) · [Svelte](https://svelte.dev) · [rodio](https://github.com/RustAudio/rodio) · [Symphonia](https://github.com/pdeljanov/Symphonia) · [lofty](https://github.com/Serial-ATA/lofty-rs) · [Signalsmith Stretch](https://github.com/Signalsmith-Audio/signalsmith-stretch) · [Lucide](https://lucide.dev) icons · lyrics from [LRCLIB](https://lrclib.net) · [Inter](https://rsms.me/inter/) and [JetBrains Mono](https://www.jetbrains.com/lp/mono/) fonts

## License

LiSync is free software under the [GNU General Public License v3.0 or later](LICENSE).
