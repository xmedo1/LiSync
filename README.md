# LiSync
Desktop application for Linux and Windows (soon) that syncs song lyrics line by line and saves them as LRC files.

> **Status:** early development. For now LiSync runs in the terminal.


## What it does

Play a song, and press Enter each time a new line of the lyrics starts. LiSync writes down the times and saves them as an `.lrc` file next to the song, which music players and servers such as Jellyfin and Navidrome show as synced lyrics.

## Building

You need [Rust](https://rustup.rs) and, on Linux, the ALSA development files:

| System | Command |
|---|---|
| Debian | `sudo apt install libasound2-dev` |
| Fedora | `sudo dnf install alsa-lib-devel` |
| Arch | `sudo pacman -S alsa-lib` |

Windows needs nothing extra.

```sh
git clone https://github.com/xmedo1/LiSync.git
cd LiSync
cargo build --release
```

## Usage

```sh
cargo run --release -- song.mp3 lyrics.txt
```

The lyrics file is plain text with one lyric line per line; empty lines are left out.
MP3, FLAC, OGG, WAV and M4A files can be played.

| Key | Action |
|---|---|
| Spacebar | play / pause |
| <-> / -> | seek 5 seconds back / forward |
| Enter | give the next line the current time |
| Backspace | take the last time back and rewind to the line before it |
| s | save `song.lrc` next to the audio file (replaces an existing one) |
| q, Esc, Ctrl+C | quit |

## Development

Before opening a pull request, run the same checks as CI:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

To run the formatting and clippy checks automatically before every commit:

```sh
git config core.hooksPath .githooks
```