<div align="center">

![Eclipse instant replay for Windows](assets/banner.svg)

**Windows x64** · **Rust + libobs** · **Source preview**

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
* **Recovery.** Eclipse monitors frame progress and attempts to restart a stalled buffer when recording and saving are idle.

### Before you run it

This repository contains a buildable capture core and a source version of the gallery. [Build instructions](BUILD.md) cover the Windows runtime. The private installer and compiled editor extension are excluded. Advanced region masks are unavailable here.

The replay buffer starts on launch. Display capture can include other windows and notifications. Desktop audio may include calls. The microphone defaults to off. Review clips before sharing and avoid posting raw logs or settings in issues.

For bug reports, include the Windows version, GPU, encoder, display mode and steps to reproduce. Mention sleep or a monitor change if the problem started afterward.
