<div align="center">

![Eclipse instant replay for Windows](assets/banner.svg)

## [Download Eclipse for Windows x64 ↗](https://github.com/yichoyibu/eclipse-replay/releases/latest/download/Eclipse-Setup-x64.exe)

**2.2.8** · **127 MB** · [Release notes and SHA256](https://github.com/yichoyibu/eclipse-replay/releases/latest)

[Build for Windows](BUILD.md) · [Русский](README.ru.md) · [Report a bug](https://github.com/yichoyibu/eclipse-replay/issues)

</div>

## Eclipse

A Windows game recorder with instant replay. Hit **Alt + F10** after a good round to save the preceding gameplay as an MP4. Open the overlay to review, trim or export a clip without leaving the game.

Eclipse uses the OBS capture engine directly. If you use ShadowPlay for instant replay and want a local clip gallery with editing controls, this is the workflow Eclipse explores.

### Default controls

| Shortcut | Action |
| :--- | :--- |
| <kbd>Alt</kbd> + <kbd>Z</kbd> | Open the overlay |
| <kbd>Alt</kbd> + <kbd>F10</kbd> | Save a replay |
| <kbd>Alt</kbd> + <kbd>F9</kbd> | Start or stop recording |
| <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>F10</kbd> | Toggle replay buffering |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>M</kbd> | Toggle the microphone |

### Capture and review

* **Replay buffer.** Start with 60 seconds and a 2 GB memory limit. Fast scenes can shorten a clip when the buffer fills.
* **Recording.** Choose the destination, frame rate and supported encoder. Hardware support varies by GPU and driver.
* **Gallery.** Browse by application, sort by date or size, zoom into playback and trim a copy.
* **Recovery.** Eclipse checks packet timestamps as well as frame counts. After Windows wakes, Eclipse keeps a healthy buffer. If packets are stale or missing, it attempts to restart capture once recording and saving are idle. A restart clears unsaved footage.

### Saving two moments

During a slow save, press Alt + F10 again after one second to queue one more replay. The queued save uses the buffer when it starts. A short buffer may lose the earlier moment before the disk catches up.

### Before you run it

Run **Eclipse-Setup-x64.exe** and choose a clips folder. OBS, Python and VLC runtimes are included. The installer is unsigned. Verify its SHA256 against the release before opening it.

The public edition includes trimming but omits the private editor’s advanced region masks. Updating a private build replaces its editor. Motion blur requires a separate blur-cli installation.

The replay buffer starts on launch. Display capture can include other windows and notifications. Desktop audio may include calls. The microphone defaults to off. Review clips before sharing and avoid posting raw logs or settings in issues.

For bug reports, include the Windows version, GPU, encoder, display mode and steps to reproduce. Mention sleep or a monitor change if the problem started afterward.

[GPLv2](LICENSE) · [Third party components](THIRD_PARTY.txt)
