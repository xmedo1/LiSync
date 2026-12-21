# Changelog

All notable changes to LiSync are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.2.0] - 2026-12-21

### Added

- **Search LRCLIB...** on the Text tab finds lyrics on [LRCLIB](https://lrclib.net) by the song's title and artist; results as long as the song come first, and their plain or synced lyrics replace the current ones, with Ctrl+Z to undo
- On Windows the window and taskbar icon follows the accent color
- An About section in the settings, with the version and a link to the source code
- LiSync checks for a newer version at start and says when there is one, with a button to the download page; this can be turned off, and checked by hand in About

### Fixed

- With "Empty lines are breaks" off, a line emptied while editing is removed, and the line editor no longer calls it a break

## [1.1.0] - 2026-12-16

### Added

- Folder mode: a panel lists every song in a folder and its subfolders, synced, partly synced or not yet; open a folder with **Open folder...**, the folder button in the top bar or by dropping it on the window
- The panel marks songs with an LRC or TXT file next to them, filters out finished songs, searches every folder and works with the keyboard; Ctrl+B shows and hides it
- A song picked in the panel opens with its own lyrics, and after a save the top bar counts it as done
- A TXT file next to a song is offered like an LRC file
- The folder is reopened with the last song

### Changed

- The Linux packages are built on Ubuntu 24.04: the AppImage brings a WebKitGTK that still gets security fixes, and Linux from 2024 or newer is needed (glibc 2.39)

## [1.0.2] - 2026-12-13

### Fixed

- On some Linux systems LiSync could close by itself during playback, when a WebKitGTK thread used too much real-time CPU

## [1.0.1] - 2026-12-13

### Added

- A log, `lisync.log`, with what went wrong when LiSync closes by itself; the next start says where to find it

### Fixed

- The session is saved a moment after every change, so a crash no longer loses the lyrics and song fields
- Opening another song brings its own title, artist, album and lyricist instead of the ones from an earlier song

## [1.0.0] - 2026-12-12

### Added

- Polish translation; choose the language in the settings or let LiSync follow the system
- Mute and unmute with the speaker button next to the volume
- LiSync remembers the window's size, position and whether it was maximized
- Lines earlier than the line above them are marked red on the waveform
- A Change... button in the keyboard shortcuts window opens the shortcut settings
- Packages for every release: AppImage, deb and rpm for Linux, msi and exe installers for Windows, with SHA256 checksums
- The Windows exe installer in Polish on a Polish system

### Changed

- The app icon is the fox logo, also shown in the top bar in the accent color
- Loading lyrics is a step you can undo, and choosing a line is not a step anymore
- Closing LiSync asks first when typed lyrics have no times yet and would be lost
- Starting LiSync again brings the open window forward instead of opening a second one
- The first start is at 50% volume
- In text fields, the Save and Settings shortcuts work only with Ctrl or Alt
- An error stays until it hides by itself or you close it, instead of going away with the next action
- An LRC file is saved through a temporary copy, so a failed save never leaves half a file

### Fixed

- Ctrl+S while typing in a song field saves what the field shows
- The right-click menu is gone, so its Reload can no longer empty the window; F5 and Ctrl+R don't reload it on Windows either
- Dialogs belong to the LiSync window: on Linux the window no longer freezes while one is open
- A failed save from the "Save the LRC file?" question is shown instead of being lost
- The message about a wrong dropped file is translated, and a failed text size change shows its own error
- An empty inserted line goes away when breaks are off
- Dropping a song together with lyrics doesn't ask about the LRC file next to the song
- A song that can't be reopened at the start says why
- The waveform of an earlier song with the same file name is never shown

## [0.7.0] - 2026-12-12

### Added

- The settings are split into sections: General, Appearance, LRC file, Syncing and Shortcuts
- Reopen the last song: LiSync can start with the song and lyrics you had open when you closed it
- Choose whether LiSync remembers the volume between runs
- Choose which song tags go at the top of the LRC file, with a preview of the result
- Save the LRC file next to the song or choose where every time, and choose whether to ask before replacing a file
- Your name for Synced by, filled in for every song you open
- Choose how several artists in a song's tags are split and joined
- Syncing settings: the reaction time taken off every stamp, the seek step and the fine-tune step
- Empty lines between verses can be plain separators that are skipped when syncing, instead of breaks
- Edit the lines in the Sync tab: change a line's text (F2 or double-click), insert a line below, split a line at the cursor, join it with the next one or delete it
- More keyboard shortcuts: the speed, playing a line, moving a time, the settings and more
- Change any keyboard shortcut in the settings
- The audio file's format, quality, channels, size and length under its name
- Close the audio file with the × button; the lyrics stay
- Opening a song offers the LRC file with the same name next to it, when no lyrics are open yet
- A warning about lines with square brackets, which players may read as LRC tags, with buttons that remove labels like [Chorus] or change [ ] to ( )
- Saving asks first when some lines have no time or are earlier than the line above
- A damaged settings file is kept as `settings.damaged.json`, and LiSync starts with the default settings
- Click the speed to go back to 1×
- "N out of order" next to the tabs opens the Sync tab
- "Computing the waveform..." while the waveform is being drawn
- Scroll the Preview tab with the mouse wheel to look around; a click still jumps to a line
- New lines added among synced ones, still without a time, are marked in the Text tab
- Remove empty lines takes out every break at once
- Clear says how to bring the lyrics back

### Changed

- Errors are written as plain sentences, with the technical reason in brackets
- Messages hide after 5 seconds, with a bar showing the time left; pointing at a message keeps it open
- The song card in the Text tab shows the file on the left and the tag fields on the right, with a wider Artist field
- The song in the top bar shows only in the Sync and Preview tabs
- The Sync tab stays in a column in the middle of a wide window
- The speed buttons are joined in one frame, and the buttons in the top bar are a little larger
- Keys in hints and in the shortcut list are smaller, and the lyrics field uses the same text size as the rest

### Fixed

- Opening another song replaces the previous song's tags in the fields; the ones you typed yourself stay
- With no song open, the play button shows Play instead of Pause
- The time under the player uses JetBrains Mono like the other times

## [0.6.0] - 2026-12-10

### Added

- Settings, opened with the gear button in the top bar and remembered between runs.
- Choose a light or dark theme in the settings, or follow the system.
- A volume slider in the player bar; the volume is remembered between runs.
- Play the song from 0.5x to 2x speed without changing its pitch; the times you stamp are still in the song's own time, and every song starts at normal speed.
- Choose the accent color in the settings: green, blue, violet, orange or rose, each made to read well in both themes.
- LiSync's own title bar: drag the top bar to move the window, double-click it to maximize, and use the minimize, maximize and close buttons on the right. The system's title bar can be chosen in the settings instead.
- Instrumental breaks: an empty line between verses can be synced, and is saved as a bare time
- LRC files with an `[offset]`, word times like `<01:02.34>` or times written as `01:02:34` open correctly
- Several artists in a song's tags are joined with commas, and the lyricist is read too
- The app logo in the top bar
- A hint above the waveform: Ctrl + mouse wheel zooms, the mouse wheel scrolls
- A song card in the Text tab: choose an audio file there, or see the open one, change it and fill in its details
- Lyrics by `[au]` and Synced by `[by]` fields, saved in the LRC file and read back from it. Lyrics by is filled from the song's tags
- The Text tab shows how many lines there are and how many are synced, and Clear removes them all (Ctrl+Z brings them back)
- The number and time of each line beside the lyrics. A line whose text changed after it was synced is marked, and syncing it again clears the mark
- Click a line in the Sync tab to make it the line to stamp next. The line tools work on it, or on the line above while it has no time yet
- Play a line from the Sync tab: from its time to the next line's, then pause
- Move a line's time and every later one by 0.1 s at once
- A line whose time is earlier than the line above is marked in red, in the Sync tab and beside the lyrics
- Text size in the settings: small, normal or large, also with Ctrl +, Ctrl − and Ctrl 0
- Waveform look in the settings: bars, peaks or a smooth outline
- A cheat sheet with every keyboard shortcut, opened with ? or the keyboard button in the top bar
- Drop an audio file, lyrics or both on the window to open them
- LiSync asks before closing or opening other lyrics while synced lines aren't saved, and can save them first

### Changed

- Songs open paused
- Changing the speed sounds cleaner, and normal speed plays the song untouched
- In LRC files, lines like `[Chorus]` stay in the lyrics, and lines out of order stay where they are
- New fonts and colors: Inter for the interface, JetBrains Mono for times and keys
- The tabs moved into the top bar and are numbered
- The window opens at 1200 × 800 and can't be made smaller than 900 × 560, so the top bar always fits
- Undo and redo are greyed out when there is nothing to undo or redo
- Save LRC has an icon and stays disabled, also for Ctrl+S, until a line has a time
- The speed is changed with − and + buttons instead of a list
- The zoom buttons moved from the corner of the waveform to a row above it
- The lyrics are edited in one big text field. Lines that stay keep their times, and typing without a pause is undone in one step
- Songs and lyrics are opened from the Text tab instead of the top bar, and LiSync starts in the Text tab
- The title, artist and album fields moved into the song card, shown once a song is open
- With no song open, the top bar shows the app name, and it is darker
- Errors and the "Saved" message show above the player bar, so they are seen in every tab

### Removed

- The Add above, Add below and Delete buttons; the text field does what they did
- Selecting a line in the Sync tab apart from the line to stamp; one cursor does both

### Fixed

- Seeking after the song ended no longer starts playing it
- The length is shown for MP3 files whose decoder does not know it
- The waveform no longer drifts away from the song at some sample rates
- A long song title and button labels no longer wrap or overlap the tabs when the window is narrow

## [0.5.0] - 2026-12-08

### Added

- Text and Sync tabs: Sync has the syncing tools from before, Text is for editing the lyrics.
- Edit the lyrics in the Text tab: change a line, add lines above or below, delete lines, and write lyrics from scratch. Enter splits a line at the cursor; Backspace at the start or Delete at the end joins it with the line next to it.
- Undo and redo every change to the lyrics with Ctrl+Z and Ctrl+Y (or Ctrl+Shift+Z), or with the arrows in the top bar. Dragging a marker is one step, and in a line you are typing in, Ctrl+Z first undoes the typing.
- Open LRC files to fix or finish them: synced lines keep their times, the rest are left to sync.
- A song card in the top bar shows the cover, title and artist from the song's tags; hold the mouse over it to see the file name.
- Title, artist and album fields in the Text tab, saved in the LRC file and read back from it. Empty fields are filled from the song's tags.
- Text, Sync and Preview tabs: Text is for editing the lyrics, Sync has the syncing tools from before, and Preview shows the synced lyrics like a music player does. Click a line in Preview to jump to it.

### Changed

- Enter, Backspace, ↑ and ↓ sync only in the Sync tab.

### Fixed

- An invisible byte order mark at the start of a lyrics file no longer ends up in the first line.

## [0.4.0] - 2026-12-07

### Added

- A player bar at the bottom of the window with a round play button, seek buttons and the time out of the song's length.
- A progress bar above the list shows how many lines are synced.
- The song is shown as a waveform above the player bar, with the played part in green and a line at the position; click the waveform to jump there.
- The waveform shows a numbered marker at each synced line's time, with the line to sync next in another color, and a time scale underneath.
- Zoom and scroll the waveform with the buttons, Ctrl + mouse wheel and the mouse wheel; while playing, it turns the page to follow the position.
- Drag the position on the waveform to move through the song, and drag a line's marker to change its time (it stops at the lines around it).

### Changed

- The song name and the Open and Save LRC buttons sit in a bar at the top of the window, and the keyboard hints are shown as keys.
- The window has its own colors and buttons in both themes, with a green accent.

## [0.3.0] - 2026-12-05

### Added

- The window follows the system's light or dark theme.
- Space plays and pauses, and the left and right arrows seek 5 s; holding an arrow keeps seeking.
- While the song plays, the line being sung is highlighted and the list follows it, so a sync can be checked by watching.
- The window shows when the song has ended.
- The up and down arrows move the bold line without giving it a time, so a line in the middle can be synced again; Enter replaces its old time.
- Click a line to select it, then move its time 0.1 s earlier or later with the buttons above the list.

### Changed

- The song and its controls stay at the top of the window while the lyrics scroll below them.
- Backspace rewinds to 3 s before the time it takes back, instead of to the line above, so a long break does not have to be played again.

### Fixed

- After the song ends, playing, seeking and taking a time back start it again instead of doing nothing.

### Security

- The window may only load LiSync's own files, so injected content cannot run scripts or reach the internet.

## [0.2.0] - 2026-12-05

### Added

- A desktop window: open a song and its lyrics, play, pause and seek 5 s, sync lines with Enter and Backspace, and save the LRC file next to the song with Ctrl+S, asking before replacing one.

### Removed

- The terminal program; the desktop window replaces it.

## [0.1.0] - 2026-12-04

### Added

- Play an audio file from the command line: `lisync <audio file> <lyrics file>`.
- Load lyrics from a text file; lines are trimmed and empty lines left out.
- Pause and resume with Space, seek 5 s with ←/→, quit with q, Esc or Ctrl+C.
- While playing, the position, the line to sync and the one after it are shown full-screen.
- Press Enter when a line starts to give it the current time; the screen shows how many lines are synced.
- Backspace takes the last time back and rewinds to the line before it.
- Press s to save the synced lines as an `.lrc` file next to the audio file.

### Fixed

- File names that aren't valid UTF-8 no longer crash LiSync.

[Unreleased]: https://github.com/xmedo1/LiSync/compare/v1.2.0...HEAD
[1.2.0]: https://github.com/xmedo1/LiSync/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/xmedo1/LiSync/compare/v1.0.2...v1.1.0
[1.0.2]: https://github.com/xmedo1/LiSync/compare/v1.0.1...v1.0.2
[1.0.1]: https://github.com/xmedo1/LiSync/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/xmedo1/LiSync/compare/v0.7.0...v1.0.0
[0.7.0]: https://github.com/xmedo1/LiSync/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/xmedo1/LiSync/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/xmedo1/LiSync/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/xmedo1/LiSync/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/xmedo1/LiSync/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/xmedo1/LiSync/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/xmedo1/LiSync/releases/tag/v0.1.0
