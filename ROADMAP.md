# Path to 1.0

Calyx is at 0.1.x. **1.0** means you can install it, use it every day without surprises, and update it with
<kbd>V</kbd> without breaking anything. From 1.0 on, the keys, the command-line flags and the file formats
(`calyx_auth.json`, `now_playing.json`) only change with notice.

Each stage below is a [milestone](https://github.com/hector-horta/calyx/milestones) and each item is an issue.
A stage is released as the next minor version (0.2, 0.3…) once its issues are closed; patch releases keep
coming in between.

## 0.2 — Stability

What can still go wrong for a user today. [Milestone](https://github.com/hector-horta/calyx/milestone/1)

- [#77](https://github.com/hector-horta/calyx/issues/77) Updater: survive a locked `calyx.old`, retry the rename, show why it failed
- [#78](https://github.com/hector-horta/calyx/issues/78) calyx can outlive the terminal it was started in
- [#79](https://github.com/hector-horta/calyx/issues/79) Check calyx on Linux without a session bus (SSH)
- [#80](https://github.com/hector-horta/calyx/issues/80) Progress bar uses the full song length while the 30 s preview plays
- [#81](https://github.com/hector-horta/calyx/issues/81) `f` (save album) fails for songs whose catalog id Apple dropped
- [#82](https://github.com/hector-horta/calyx/issues/82) Catalog fallback may cache a different version of a song
- [#83](https://github.com/hector-horta/calyx/issues/83) Verify the draft-first release workflow on the next tag

## 0.3 — Player basics

What a finished player is still missing. [Milestone](https://github.com/hector-horta/calyx/milestone/3)

- [#86](https://github.com/hector-horta/calyx/issues/86) Seek forward and backward
- [#87](https://github.com/hector-horta/calyx/issues/87) Remember the queue, volume, shuffle and repeat across restarts

## 0.4 — Code quality

The rest of the code quality review, after the player features so it also covers their new code. [Milestone](https://github.com/hector-horta/calyx/milestone/2)

- [#84](https://github.com/hector-horta/calyx/issues/84) Split the files over 300 lines: `i18n`, `drm`, `wv_crypto`, `login`
- [#85](https://github.com/hector-horta/calyx/issues/85) Enable strict clippy lints and a line-limit test

## 0.5 — Distribution

Getting calyx onto machines without friction. [Milestone](https://github.com/hector-horta/calyx/milestone/4)

- [#89](https://github.com/hector-horta/calyx/issues/89) Decide on code signing (macOS notarization, Windows)
- [#90](https://github.com/hector-horta/calyx/issues/90) Install through package managers: Homebrew, Scoop/winget, AUR
- [#91](https://github.com/hector-horta/calyx/issues/91) CHANGELOG and a contributing guide

## 0.6 — Audio engine

The two changes to how calyx plays audio, gapless first because the equalizer is built on its single sink. [Milestone](https://github.com/hector-horta/calyx/milestone/6)

- [#112](https://github.com/hector-horta/calyx/issues/112) Gapless: start the next song without a pause
- [#113](https://github.com/hector-horta/calyx/issues/113) 10-band equalizer with presets (<kbd>e</kbd>)

## 0.7 — Discover

Music calyx picks for you. The radio comes first: the vibe mode reuses its queue refill. [Milestone](https://github.com/hector-horta/calyx/milestone/7)

- [#114](https://github.com/hector-horta/calyx/issues/114) Radio from a song (<kbd>R</kbd>)
- [#115](https://github.com/hector-horta/calyx/issues/115) Vibe mode: a queue from a mood, without a language model (<kbd>v</kbd>)

## 0.8 — Own Widevine CDM

Whether calyx can stop depending on its one built-in device key. A spike on its own branch; its answer feeds [#94](https://github.com/hector-horta/calyx/issues/94). [Milestone](https://github.com/hector-horta/calyx/milestone/8)

- [#116](https://github.com/hector-horta/calyx/issues/116) Spike: Google's Widevine CDM in-process instead of the built-in device key

## 1.0 — Freeze and ship

[Milestone](https://github.com/hector-horta/calyx/milestone/5)

- [#92](https://github.com/hector-horta/calyx/issues/92) Declare what is stable at 1.0
- [#93](https://github.com/hector-horta/calyx/issues/93) A manual test checklist per OS for each release
- [#94](https://github.com/hector-horta/calyx/issues/94) Decide how calyx presents DRM decryption and its audio cache
- [#95](https://github.com/hector-horta/calyx/issues/95) Ship `1.0.0-rc.1`, then `1.0.0`

## Waiting on other projects

- [#88](https://github.com/hector-horta/calyx/issues/88) Linux: a `.desktop` entry so the media controls show calyx's icon: needs the `DesktopEntry` support coming in [souvlaki](https://github.com/Sinono3/souvlaki) 1.0

## After 1.0

- [#96](https://github.com/hector-horta/calyx/issues/96) Stream the audio to another machine (`calyx --stream`)
