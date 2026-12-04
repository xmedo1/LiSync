# Changelog

All notable changes to LiSync are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Play an audio file from the command line: `lisync <file>`.
- Pause and resume with Space, seek 5 s with ←/→, quit with q, Esc or Ctrl+C.
- The current position is shown while playing.
- Play an audio file from the command line: `lisync <audio file> <lyrics file>`.
- Load lyrics from a text file; lines are trimmed and empty lines left out.
- While playing, the position, the line to sync and the one after it are shown full-screen.
- Press Enter when a line starts to give it the current time; the screen shows how many lines are synced.
- Backspace takes the last time back and rewinds to the line before it.