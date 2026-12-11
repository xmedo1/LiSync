# LiSync
Desktop application for Linux and Windows (soon) that syncs song lyrics line by line and saves them as LRC files.

> **Status:** early development. You can already write, edit and sync lyrics, fix existing LRC files, preview the result and set LiSync up the way you like. Ready-made packages come in later versions.

## What it does

Play a song, and press Enter each time a new line of the lyrics starts. LiSync writes down the times and saves them as an `.lrc` file next to the song, which music players and servers such as Jellyfin and Navidrome show as synced lyrics.

## Building

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 22.17 or newer and, on Linux, the development files for sound (ALSA), the window (WebKitGTK) and Clang, which builds the part that changes the speed:

| System | Command |
|---|---|
| Debian | `sudo apt install libasound2-dev libwebkit2gtk-4.1-dev libclang-dev` |
| Fedora | `sudo dnf install alsa-lib-devel webkit2gtk4.1-devel clang-devel` |
| Arch | `sudo pacman -S alsa-lib webkit2gtk-4.1 clang` |

Building on Windows isn't tested yet.

```sh
git clone https://github.com/xmedo1/LiSync.git
cd LiSync/lisync-app
npm ci
npm run tauri build -- --no-bundle
```
The program is `target/release/lisync-app` in the main folder (`lisync-app.exe` on Windows).

## Usage

LiSync starts in the Text tab. Open a song with **Choose file...** or drop it on the window; MP3, FLAC, OGG, WAV and M4A files can be played. If an LRC file with the same name is next to the song, LiSync offers to open it. Otherwise load the lyrics with **Load lyrics...**, drop them on the window, or type or paste them into the big text field. The lyrics can be plain text with one lyric line per line, or an LRC file to fix or finish. An empty line between verses is an instrumental break, which can be synced too.

The window has three tabs:

- **Text**: the song card and the lyrics. The card shows the audio file's format, quality and length; the × button closes the file and keeps the lyrics. The Title, Artist, Album, Lyrics by and Synced by fields are saved in the LRC file; empty ones are filled from the song's tags. Beside the lyrics are each line's number and time. Lines that stay keep their times while you edit; a line changed after it was synced is marked in amber, a new line among synced ones in green, and a line whose time is earlier than the line above in red. **Remove empty lines** takes out every break, and lines in square brackets, which players may read as LRC tags, get a warning with buttons to fix them.
- **Sync**: give the lines their times. The line with the green frame is the one to stamp next; click any line to make it the next one. The toolbar above the list edits, inserts, splits, joins or deletes that line, plays it up to the next one, and moves its time a little earlier or later, alone or together with every later line.
- **Preview**: see the synced lyrics like a music player shows them, with the sung line in the middle. Scroll to look around, and click a line to jump to it.

The waveform and the player at the bottom stay in every tab. The speed goes from 0.5x to 2x without changing the pitch, every song starts at 1x, and clicking the speed goes back to 1x.

LiSync asks before closing or loading other lyrics while synced lines aren't saved, and before saving lines without a time or out of order.

The keys below are the defaults; every one can be changed in the settings.

| Key or button | Action |
|---|---|
| Space or the play button | play / pause; after the song ends, play it again |
| ← / → or the round arrow buttons | seek back / forward by the seek step (5 s at first) |
| [ / ] or − / + by the speed | slower / faster |
| Ctrl+Z or the undo arrow | undo the last change to the lyrics |
| Ctrl+Y, Ctrl+Shift+Z or the redo arrow | redo it |
| Ctrl+S or Save LRC | save the LRC file, next to the song or where you choose (see the settings) |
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
| Ctrl+Enter | insert a line below |
| Ctrl+J | join the line with the next one |
| Delete | delete the line |
| Alt+← / Alt+→ | move the line's time a little earlier / later |
| Alt+Shift+← / Alt+Shift+→ | move this and every later time |

| Mouse | Action |
|---|---|
| Click or drag on the waveform | move through the song |
| Drag a line's marker | change that line's time; it stops at the lines around it |
| Ctrl + mouse wheel | zoom in or out around the mouse |
| Mouse wheel | scroll the waveform |
| Buttons above the waveform | zoom in, zoom out, show the whole song |

### Settings

The gear button in the top bar opens the settings:

- **General**: remember the volume, and reopen the last song and lyrics when LiSync starts.
- **Appearance**: the theme (light, dark or the system's), the accent color, the text size, how the waveform is drawn (bars, peaks or a smooth outline) and the title bar (LiSync's own or the system's).
- **LRC file**: which song tags go at the top of the file, your name for Synced by, how several artists are split and joined, where to save, and whether to ask before replacing a file.
- **Syncing**: the reaction time taken off every stamp, the seek step, the fine-tune step, and whether empty lines are breaks.
- **Shortcuts**: change any keyboard shortcut.

They are kept in `~/.config/LiSync/settings.json` on Linux and `%APPDATA%\LiSync\settings.json` on Windows. If that file gets damaged, LiSync keeps it as `settings.damaged.json` and starts with the default settings.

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
cd lisync-app && npm run check
```

To run the formatting and clippy checks automatically before every commit:

```sh
git config core.hooksPath .githooks
```