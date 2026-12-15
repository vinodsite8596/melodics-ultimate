<h1 align="center">Melodics Ultimate - Rhythm Training App for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7e57c2?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Melodics Ultimate - pad lessons, groove drills, MIDI keyboard training, skill tracking</i></p>

<p align="center"><img src="./assets/cover.png" alt="Melodics Ultimate on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🛠️ Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://vinodsite8596.github.io/melodics-ultimate/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Groove Drills library with 48 new two-bar patterns graded by difficulty and tempo range.
* Fixed score drift that occurred on the Session Review screen when the metronome count-in was skipped.
* Improved MIDI device detection so controllers reconnecting over USB are re-bound without restarting the app.
* Replaced the legacy audio engine call with ASIO driver selection in Settings > Audio, cutting input latency on supported interfaces.
* Removed the duplicated letter-grade column from the Heatmap view; the percentile column now carries the grade.
​
## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.4.2 | 2026-06-18 | Groove Drills library, MIDI reconnect fix, lower ASIO latency |
| 2026.4.1 | 2026-05-27 | Practice session bookmarks, tempo ramp controls, export fix |
| 2026.4.0 | 2026-04-09 | New skill tracking dashboard, reworked scoring model |
| 2026.3.5 | 2026-02-21 | Pad velocity calibration, crash fix on lesson exit |
| 2026.3.4 | 2026-01-30 | Keyboard split mode, 14 new key lessons, UI scaling |

## Core features

* Pad play-along lessons driven by a MIDI controller, with note-accurate hit detection.
* Key lessons for MIDI keyboards covering scales, arpeggios, chord voicings and right-hand patterns.
* Groove drills for repeating two-bar and four-bar patterns at adjustable tempo.
* Real-time feedback overlay showing timing offsets, missed notes and streak counters.
* Skill tracking per lesson family with percentile, streak history and weekly progress view.
* Session recording with the ability to replay a take against the original lesson track.
* MIDI input mapping for most USB pad controllers and keyboards, configurable in Settings > MIDI.
* Offline lesson library, with installed content working without a network connection.

## Migration from previous versions

The 2026.x line moves app preferences from the registry to JSON files under `%APPDATA%\Melodics Ultimate\config`, removes the old star-rating score display in favour of percentiles, and retires the `.mldrill` custom drill format in favour of `.mudrill`. Existing profiles and lesson progress are read from the legacy database on first launch and converted in place.

To upgrade, install 2026.4.2 over the existing installation, then let the first launch finish its profile import before opening the Lesson History screen. To keep a rollback path, copy `%APPDATA%\Melodics Ultimate` and `%LOCALAPPDATA%\Melodics Ultimate\profiles` to a backup folder beforehand; if the import is interrupted, restore those two folders and reinstall the previous version from the Windows Apps list.

## FAQ

### Do 2026.x versions still read my old lesson progress?

Yes. On first launch the app converts the legacy profile database and saves a copy of the original file next to it in `%APPDATA%\Melodics Ultimate`.

### Can I use two MIDI controllers at the same time?

Yes. Assign each controller under Settings > MIDI; the first device is bound to rate the lesson and the second can be mapped to auxiliary controls such as tempo or restart.

### Why does the metronome count-in sound different after updating?

The 2026.4.2 audio change routes click tracks through the selected ASIO driver. Pick the same device under Settings > Audio that your controller uses to keep the count-in aligned with input.

### Can I move my practice history to another Windows machine?

Yes. Copy the `%APPDATA%\Melodics Ultimate` folder to the same path on the other machine before launching the app there.

## Notes

Melodics is a trademark of Melodics Limited. This page covers the Windows desktop edition of Melodics Ultimate; lesson content and MIDI hardware support are subject to the vendor's terms.

<!-- m:813ecb2852 -->
