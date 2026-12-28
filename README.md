<h1 align="center">
  <img src="docs/logo.svg" alt="Calyx" width="400">
</h1>

<p align="center">
  <b>English</b> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  <a href="https://github.com/hector-horta/calyx/releases/latest"><img src="https://img.shields.io/github/v/release/hector-horta/calyx?label=version&color=blue" alt="Version"></a>
  <img src="https://img.shields.io/badge/language-Rust-orange.svg" alt="Rust">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg" alt="Platforms">
  <img src="https://img.shields.io/badge/license-MIT-green.svg" alt="License">
</p>

> **A sleek, distraction-free Apple Music terminal player.**

<p align="center">
  <img src="docs/screenshots/calyx.gif" alt="Calyx playing a song in the terminal: library list, pixel cover art, big title, spectrum visualizer and a dancing figure" width="800">
</p>

Calyx lets you stream your entire Apple Music catalog and library directly from the command line, featuring ASCII cover art, a real-time analog spectrum visualizer, syllable-synced lyrics, and complete keyboard-driven controls.

---

## ✨ Features

- 🎧 **High-Fidelity Audio**: Pure 256 kbps AAC streaming with zero ads or interruptions.
- ⚡ **Gapless Playback**: Instant track transitions with lookahead prefetching — no silence between songs.
- 🎤 **Real-Time Synced Lyrics**: Syllable-by-syllable TrueColor illumination in sync with the vocals (karaoke style).
- 🈳 **Phonetic Transliteration (`y`)**: Automatic Latin transliteration (Romaji) for Japanese (Kanji/Kana) and Korean (Hangul) tracks.
- 🌈 **Analog Spectrum Visualizer**: Balanced two-box player with a 48-step illuminated frequency display responding to the music.
- 📁 **Library & Playlist Management**: Browse saved songs, add tracks to playlists (<kbd>m</kbd>), save albums (<kbd>f</kbd>), or create new playlists on the fly.
- 🌐 **Bilingual (English / Spanish)**: Auto-detects your system locale with hot-swapping via <kbd>L</kbd>.
- 📡 **Now Playing & Media Keys**: Shows what you play in the OS media controls (Windows media overlay, Linux MPRIS, macOS Now Playing), so apps like [ListeningTo](https://github.com/hector-horta/ListeningTo) can share it on Discord. Your keyboard's play/pause, next and previous keys control Calyx.
- 💻 **Cross-Platform**: Native performance on Windows, macOS, and Linux.

---

## 🚀 Quick Start

### 1. Download

Grab the file for your system from the **[latest release](https://github.com/hector-horta/calyx/releases/latest)**:

| System | File |
| :--- | :--- |
| Windows (x64) | `calyx-windows-x86_64.zip` |
| macOS (Apple Silicon) | `calyx-macos-arm64.tar.gz` |
| macOS (Intel) | `calyx-macos-x86_64.tar.gz` |
| Linux (x64) | `calyx-linux-x86_64.tar.gz` |

Each file has a `.sha256` next to it if you want to check the download.

### 2. Run

Unpack it and start `calyx` from a terminal:

```sh
# Windows (PowerShell)
Expand-Archive calyx-windows-x86_64.zip -DestinationPath calyx
.\calyx\calyx.exe

# macOS / Linux
mkdir calyx && tar -xzf calyx-*.tar.gz -C calyx
./calyx/calyx
```

- **macOS:** the binary is not notarized, so the first run may be blocked. Clear the download flag once with `xattr -d com.apple.quarantine ./calyx/calyx`.
- **Linux:** audio goes through ALSA; install `libasound2` (Debian/Ubuntu) or `alsa-lib` (Fedora/Arch) if it is missing.

Calyx updates itself afterwards: when the top bar announces a new version, press <kbd>V</kbd> twice.

> 💡 **Regional Storefronts**: To browse recommendations and charts from a specific region, pass its two-letter country code (e.g., `calyx uk`, `calyx mx`, or `calyx jp`).

### Build from source

With [Rust and Cargo](https://rustup.rs/) installed:

```sh
git clone https://github.com/hector-horta/calyx.git
cd calyx
cargo run --release -p calyx-tui      # add a storefront with: -- mx
```

---

## 🔑 Sign In (Apple Music)

To unlock full-length playback, your personal library, and your playlists:

1. Launch Calyx and press <kbd>u</kbd>.
2. Your default web browser will open to the official Apple Music page.
3. Sign in to your account. Calyx will automatically capture your session and return to the terminal ready to play.

> [!WARNING]
> **Safari on macOS: sign in with another browser.** Safari hands `music.apple.com` links to the Music app, so the tab stays blank and the sign-in never happens. If Safari is your default browser, start Calyx with another browser you have installed:
>
> ```bash
> calyx -u chrome     # or firefox, edge, brave…
> ```

**Picking the browser:** `calyx -u <browser>` opens Calyx and signs in right away with that browser, even if it is not your default. Options: `chrome`, `chromium`, `edge`, `brave`, `arc`, `firefox`, `librewolf`, `zen`, `safari`, `orion`, `epiphany`.

*(For headless servers or SSH environments without a browser, press <kbd>?</kbd> inside Calyx for manual token setup instructions).*

---

## ⌨️ Keyboard Shortcuts

### 🧭 Navigation & Search
| **Key** | **Action** |
|:---:|:---|
| <kbd>/</kbd> | **Search** songs, artists, or albums across Apple Music |
| <kbd>Esc</kbd> / <kbd>Ctrl</kbd>+<kbd>U</kbd> | **Clear the search** while typing (<kbd>Esc</kbd> on an empty bar leaves it) |
| <kbd>1</kbd> – <kbd>5</kbd> | **Sections**: `1` Recent, `2` New Releases, `3` your radio stations, `4` Library, `5` Playlists |
| <kbd>o</kbd> | **View Album**: Open the album of the selected track (press again to return) |
| <kbd>Tab</kbd> | **Toggle View**: Switch between active browser list and the Queue |
| <kbd>?</kbd> | **Help Screen** with interactive controls and guides |

### 🎵 Playback & Sound
| **Key** | **Action** |
|:---:|:---|
| <kbd>Enter</kbd> | **Play** selected track |
| <kbd>Space</kbd> | **Pause / Resume** playback |
| <kbd>&lt;</kbd> / <kbd>&gt;</kbd> *(or <kbd>,</kbd> / <kbd>.</kbd>)* | **Previous / Next** track in queue |
| <kbd>←</kbd> / <kbd>→</kbd> | **Seek** 10 s back / forward (media keys and the OS controls can seek too) |
| <kbd>+</kbd> / <kbd>-</kbd> | **Volume Up / Down** (±5%) |
| <kbd>s</kbd> | **Toggle Shuffle** (`🔀 ON` / `OFF`) |
| <kbd>r</kbd> | **Toggle Repeat** (`🔁 All` ➔ `🔂 One` ➔ `Off`) |
| <kbd>p</kbd> | **Play All**: Start playback of the entire current list or playlist |
| <kbd>R</kbd> | **Radio**: Play the selected song's station; the queue keeps refilling itself |
| <kbd>v</kbd> | **Vibe**: Type a mood ("rainy night", "gym") for a queue mixed from Apple Music's editorial playlists |
| <kbd>e</kbd> | **Equalizer**: Pick a preset, heard live as you move through the list |

### 📋 Queue & Playlist Management
| **Key** | **Action** |
|:---:|:---|
| <kbd>a</kbd> | **Enqueue** track at the end of the queue |
| <kbd>n</kbd> | **Play Next**: Enqueue track immediately after the current song |
| <kbd>A</kbd> | **Enqueue All**: Add every song in the current view to the queue |
| <kbd>f</kbd> | **Favorite / Save**: Add the selected track's album to your Library |
| <kbd>m</kbd> | **Add to Playlist**: Open picker to save to an existing list or create a new one |
| <kbd>d</kbd> | **Remove**: Remove track from Queue; inside an open Playlist, press twice to delete it |
| <kbd>c</kbd> | **Clear**: Empty the current queue or recent history |

### ⚙️ System & Preferences
| **Key** | **Action** |
|:---:|:---|
| <kbd>y</kbd> | **Phonetic Lyrics**: Cycle between Original, Romaji, or Dual mode |
| <kbd>L</kbd> | **Toggle Language**: Instantly switch between English and Spanish |
| <kbd>u</kbd> | **Sign In** with Apple Music |
| <kbd>V</kbd> | **New Version**: Open the download page when the top bar shows `→ vX.Y.Z available` |
| <kbd>q</kbd> | **Quit** Calyx |

---

## 💡 Frequently Asked Questions

- **Where are my credentials and session stored?**
  Calyx stores your session locally in your platform's standard application directory (`%APPDATA%\calyx` on Windows, `~/.config/calyx` on Linux, `~/Library/Application Support/calyx` on macOS).
- **Does Calyx save music files to my drive?**
  To maintain smooth, gapless audio, Calyx keeps a temporary local audio cache (`~/.cache/calyx/audio/`). It uses an LRU eviction policy that automatically cleans up older tracks to never exceed 2 GB.
- **Can I run Calyx portably (e.g., from a USB drive)?**
  Yes. Set the environment variable `CALYX_HOME=/path/to/folder` to keep all configurations, databases, and caches in a single custom location without touching system folders.
- **How do I know there is a new version?**
  The top bar shows your version (`Calyx v0.1.15`). Every time it starts, Calyx asks GitHub for the latest release in the background; when there is a newer one it adds `→ v0.1.16 available`. Press `V` twice to install it: Calyx downloads the release, checks its SHA-256 and replaces its own executable; the new version runs after a restart. When it cannot (installed with cargo, scoop, winget, Homebrew or Nix, or no write access to its folder), it opens the download page instead. It never updates without you asking. Run with `--no-update-check` to never contact GitHub.
- **Why does Calyx write files to `~/.local/share` on Linux?**
  So GNOME, KDE and other desktops show Calyx's icon in their media controls: they take it from the `.desktop` entry the MPRIS player names. KDE Plasma shows the song's cover instead when there is one, so there the icon appears when a song has no cover, or in the player tabs when more than one player is open. Once it registers with the media controls, Calyx writes `~/.local/share/applications/calyx.desktop` (hidden from app menus) and `~/.local/share/icons/hicolor/scalable/apps/calyx.svg`, only when they are missing or are its own older copies. An entry without the `X-Calyx-Managed=true` line (yours, or one from a package) is never touched, and nothing is written when a package installed `calyx.desktop` system-wide. To keep your edits to the entry, remove that line; to opt out, run with `--no-now-playing` (it also turns off the media controls) and delete both files. On Windows and macOS the media controls come from [souvlaki](https://github.com/Sinono3/souvlaki); thanks to its developers.
- **Does Calyx remember my queue?**
  Yes. The queue (with the song that was playing first), the volume and the shuffle and repeat modes are saved to `listening.json` in the data folder while you listen, and come back at the next start. Nothing plays until you ask: press <kbd>&gt;</kbd> to resume, or <kbd>Tab</kbd> to see the queue.
- **Where can I see what went wrong?**
  Calyx writes a log to `calyx.log` in its data folder (`%LOCALAPPDATA%\calyx`, `~/.local/share/calyx`, `~/Library/Application Support/calyx`): each start, errors shown on screen with their reason, and failed updates. It is set aside as `calyx.log.1` when it passes 1 MB. Set `CALYX_LOG=calyx=debug` for more detail. Calyx never writes your tokens to it; avoid `trace` levels for network libraries, which may log request headers.
- **How do other apps see what I am listening to?**
  While a song plays or is paused, Calyx publishes it to the OS media controls and writes it to `now_playing.json` in its data folder (`%LOCALAPPDATA%\calyx`, `~/.local/share/calyx`, `~/Library/Application Support/calyx`): `schema`, `player`, `state` (`playing`/`paused`), `title`, `artist`, `album`, `artwork_url`, `duration_ms`, `position_ms` and `updated_at_ms`. The file is rewritten on every change and at least every 15 s, and removed when playback stops; treat it as gone when it is older than 45 s. Without a desktop session (e.g. over SSH) only the file is written. Run with `--no-now-playing` to turn both off.

---

## 🗺️ Roadmap

The path to 1.0, stage by stage, is in [ROADMAP.md](ROADMAP.md); each item is a GitHub issue.

---

## 📄 License

This project is licensed under the [MIT License](LICENSE).
