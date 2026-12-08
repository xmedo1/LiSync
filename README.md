# LiSync
Desktop application for Linux and Windows (soon) that syncs song lyrics line by line and saves them as LRC files.

> **Status:** early development. You can already write, edit and sync lyrics, fix existing LRC files and preview the result. Settings and ready-made packages come in later versions.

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

Open a song and its lyrics with the buttons at the top. The lyrics can be plain text with one lyric line per line (empty lines are left out), or an LRC file to fix or finish; you can also type them in the Text tab.
MP3, FLAC, OGG, WAV and M4A files can be played. The card at the top shows the song's cover, title and artist from its tags.

The window has three tabs:

- **Text**: edit the lyrics. Click a line to change it, or use Add above, Add below and Delete. The Title, Artist and Album fields are saved in the LRC file; empty ones are filled from the song's tags.
- **Sync**: give the lines their times. The bold line is the one to sync next; while the song plays, the line being sung is highlighted and the list follows it.
- **Preview**: see the synced lyrics like a music player shows them. Click a line to jump to it.

The waveform and the player at the bottom stay in every tab.

| Key or button | Action |
|---|---|
| Space or the play button | play / pause; after the song ends, play it again |
| ← / → or the round arrow buttons | seek 5 seconds back / forward |
| Ctrl+Z or the undo arrow | undo the last change to the lyrics |
| Ctrl+Y, Ctrl+Shift+Z or the redo arrow | redo it |
| Ctrl+S or Save LRC | save `song.lrc` next to the audio file (asks before replacing an existing one) |

In the Sync tab:

| Key | Action |
|---|---|
| Enter | give the bold line the current time and move to the next one |
| ↑ / ↓ | move the bold line without giving it a time, to sync a line again |
| Backspace | take back the time of the line above and rewind to 3 s before it |

Click a line or its marker to select it, then use -0.1 s / +0.1 s to move its time a little.

In the Text tab, while typing in a line:

| Key | Action |
|---|---|
| Enter | add a new line, or split the line at the cursor |
| Backspace at the start | join the line with the one above; in an emptied line, delete it |
| Delete at the end | join the line with the one below |
| Esc | stop adding lines |
| Ctrl+Z | first undo the typing in this line, then the changes to the lyrics |

| Mouse | Action |
|---|---|
| Click or drag on the waveform | move through the song |
| Drag a line's marker | change that line's time; it stops at the lines around it |
| Ctrl + mouse wheel | zoom in or out around the mouse |
| Mouse wheel | scroll the waveform |
| Buttons in the waveform's corner | zoom out, zoom in, show the whole song |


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