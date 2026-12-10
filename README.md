# LiSync
Desktop application for Linux and Windows (soon) that syncs song lyrics line by line and saves them as LRC files.

> **Status:** early development. You can already write, edit and sync lyrics, fix existing LRC files, preview the result and change how LiSync looks. Ready-made packages come in later versions.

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

LiSync starts in the Text tab. Open a song with **Choose file...** or drop it on the window; MP3, FLAC, OGG, WAV and M4A files can be played. Then load the lyrics with **Load lyrics...**, drop them on the window, or type or paste them into the big text field. The lyrics can be plain text with one lyric line per line, or an LRC file to fix or finish. An empty line between verses is an instrumental break, which can be synced too.

The window has three tabs:

- **Text**: the song card and the lyrics. The Title, Artist, Album, Lyrics by and Synced by fields are saved in the LRC file; empty ones are filled from the song's tags. Beside the lyrics are each line's number and time. Lines that stay keep their times while you edit; a line changed after it was synced is marked in amber, and a line whose time is earlier than the line above in red.
- **Sync**: give the lines their times. The line with the green frame is the one to stamp next; click any line to make it the next one. The toolbar above the list plays that line up to the next one, moves its time 0.1 s earlier or later, or moves it together with every later line.
- **Preview**: see the synced lyrics like a music player shows them, with the sung line in the middle. Click a line to jump to it.

The waveform and the player at the bottom stay in every tab. The speed goes from 0.5x to 2x without changing the pitch, and every song starts at 1x.

LiSync asks before closing or loading other lyrics while synced lines aren't saved.

| Key or button | Action |
|---|---|
| Space or the play button | play / pause; after the song ends, play it again |
| ← / → or the round arrow buttons | seek 5 seconds back / forward |
| Ctrl+Z or the undo arrow | undo the last change to the lyrics |
| Ctrl+Y, Ctrl+Shift+Z or the redo arrow | redo it |
| Ctrl+S or Save LRC | save `song.lrc` next to the audio file (asks before replacing an existing one) |
| Ctrl + / Ctrl − / Ctrl 0 | larger, smaller or normal text |
| ? or the keyboard button | show every keyboard shortcut |

In the Sync tab:

| Key | Action |
|---|---|
| Enter | stamp the next line with the current time and move to the one after it |
| ↑ / ↓ | move to the line above or below without giving it a time, to sync a line again |
| Backspace | take back the time of the line above and rewind to 3 s before it |

| Mouse | Action |
|---|---|
| Click or drag on the waveform | move through the song |
| Drag a line's marker | change that line's time; it stops at the lines around it |
| Ctrl + mouse wheel | zoom in or out around the mouse |
| Mouse wheel | scroll the waveform |
| Buttons above the waveform | zoom in, zoom out, show the whole song |

### Settings

The gear button in the top bar opens the settings: the theme (light, dark or the system's), the accent color, the text size, how the waveform is drawn (bars, peaks or a smooth outline) and the title bar (LiSync's own or the system's). They are kept in `~/.config/LiSync/settings.json` on Linux and `%APPDATA%\LiSync\settings.json` on Windows.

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