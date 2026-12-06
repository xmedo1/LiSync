# LiSync
Desktop application for Linux and Windows (soon) that syncs song lyrics line by line and saves them as LRC files.

> **Status:** early development. You can already sync lyrics, see them on the song's waveform and save an LRC file. Editing the lyrics and settings come in later versions.

## What it does

Play a song, and press Enter each time a new line of the lyrics starts. LiSync writes down the times and saves them as an `.lrc` file next to the song, which music players and servers such as Jellyfin and Navidrome show as synced lyrics.

## Building

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 22.17 or newer and, on Linux, the development files for sound (ALSA) and the window (WebKitGTK):

| System | Command |
|---|---|
| Debian | `sudo apt install libasound2-dev libwebkit2gtk-4.1-dev` |
| Fedora | `sudo dnf install alsa-lib-devel webkit2gtk4.1-devel` |
| Arch | `sudo pacman -S alsa-lib webkit2gtk-4.1` |

Windows needs nothing extra.

```sh
git clone https://github.com/xmedo1/LiSync.git
cd LiSync/lisync-app
npm ci
npm run tauri build -- --no-bundle
```
The program is `target/release/lisync-app` in the main folder (`lisync-app.exe` on Windows).

## Usage

Open a song and its lyrics with the buttons at the top. The lyrics file is plain text with one lyric line per line; empty lines are left out.
MP3, FLAC, OGG, WAV and M4A files can be played.

The bold line is the one to sync next. While the song plays, the line being sung is highlighted and the list follows it. The waveform at the bottom shows the song, with a numbered marker for every synced line.

| Key or button | Action |
|---|---|
| Space or the play button | play / pause; after the song ends, play it again |
| ← / → or the round arrow buttons | seek 5 seconds back / forward |
| Enter | give the bold line the current time and move to the next one |
| ↑ / ↓ | move the bold line without giving it a time, to sync a line again |
| Backspace | take back the time of the line above and rewind to 3 s before it |
| Ctrl+S or Save LRC | save `song.lrc` next to the audio file (asks before replacing an existing one) |

| Mouse | Action |
|---|---|
| Click or drag on the waveform | move through the song |
| Drag a line's marker | change that line's time; it stops at the lines around it |
| Ctrl + mouse wheel | zoom in or out around the mouse |
| Mouse wheel | scroll the waveform |
| Buttons in the waveform's corner | zoom out, zoom in, show the whole song |

Click a line or its marker to select it, then use -0.1 s / +0.1 s to move its time a little.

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