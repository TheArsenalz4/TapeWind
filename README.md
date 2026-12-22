<div align="center">

<img src="src-tauri/icons/icon.svg" width="112" alt="">

# Tapewind

**Save a YouTube video, or just its audio, on your computer.**

[![Latest release](https://img.shields.io/github/v/release/TheArsenalz4/TapeWind?label=release&color=0e5468)](https://github.com/TheArsenalz4/TapeWind/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/TheArsenalz4/TapeWind/total?color=0e5468)](https://github.com/TheArsenalz4/TapeWind/releases)
[![License](https://img.shields.io/github/license/TheArsenalz4/TapeWind?color=0e5468)](LICENSE)
![Platform: Windows](https://img.shields.io/badge/platform-Windows-0e5468)

[**Download for Windows**](https://github.com/TheArsenalz4/TapeWind/releases/latest/download/Tapewind-windows-x64-setup.exe) &nbsp;|&nbsp; [How to use it](#how-to-use-it) &nbsp;|&nbsp; [Questions](#questions) &nbsp;|&nbsp; [Español](README.es.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/downloading-en-dark.png">
  <img src="docs/images/downloading-en-light.png" width="640" alt="Tapewind downloading a video: the tape of a cassette moves from the left reel to the right one, at 46 %">
</picture>

</div>

Paste a link, choose a quality and download. There is nothing else to install and nothing to configure.

The cassette is not just decoration. The heavier the file, the more tape on the left reel, and the tape winds onto the right one as the download advances.

## Features

- **Only the qualities that exist.** From 144p up to 4K, with the approximate size of each one before you download.
- **Video or audio.** MP4 for video, MP3 or M4A for audio.
- **Files that play.** Up to 1080p it prefers H.264 with stereo sound, which works almost everywhere.
- **Cancel at any time.** No partial files stay behind. If the computer turns off halfway, Tapewind cleans up the next time it opens.
- **Clear errors.** It tells you if a video is private, live, removed or blocked in your country.
- **Keeps working when YouTube changes.** If downloads start to fail, one button updates the download engine.
- **Comfortable to use.** Light and dark theme, Spanish and English, and full keyboard support.
- **Private.** No account, no ads and no tracking.

## Download

| System | File |
|---|---|
| Windows 11, 64-bit | [Tapewind-windows-x64-setup.exe](https://github.com/TheArsenalz4/TapeWind/releases/latest/download/Tapewind-windows-x64-setup.exe) (about 110 MB) |
| macOS | Planned |

It installs only for your user, without asking for an administrator, and takes about 320 MB. It has not been tested on Windows 10.

### "Windows protected your PC"

Windows may show this notice because the installer does not have a paid digital signature. If you downloaded it from this page, choose **More info** and then **Run anyway**.

To confirm that the file is the original, compare its fingerprint with the one in the [release notes](https://github.com/TheArsenalz4/TapeWind/releases/latest):

```powershell
Get-FileHash .\Tapewind-windows-x64-setup.exe
```

## How to use it

1. Copy the link of a YouTube video and paste it in Tapewind. The search starts by itself.
2. Choose a quality, or **MP3** or **M4A** for audio only.
3. Check where it will be saved. **Change folder** lets you choose another place, and Tapewind remembers it.
4. Press **Download**. When it finishes, **Open folder** shows the file.

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/ready-en-dark.png">
  <img src="docs/images/ready-en-light.png" width="520" alt="Tapewind with a video found and its qualities, each one with its size">
</picture>
</div>

## Questions

<details>
<summary><b>The 1440p or 4K video does not play</b></summary>

YouTube only offers those qualities in newer formats that some players cannot open. Use [VLC](https://www.videolan.org), or download it in 1080p.
</details>

<details>
<summary><b>The download fails</b></summary>

YouTube changes often. If Tapewind shows **Update engine**, press it and try again. If it still fails, [open an issue](https://github.com/TheArsenalz4/TapeWind/issues/new/choose) with the text in **See details**.
</details>

<details>
<summary><b>Can it download playlists, private videos or videos that ask you to sign in?</b></summary>

No. Tapewind downloads one public video at a time, and never asks for your account.
</details>

<details>
<summary><b>Why does it take 320 MB?</b></summary>

It includes the programs that do the work, so you do not have to install them: yt-dlp, FFmpeg and Deno.
</details>

<details>
<summary><b>What does it connect to?</b></summary>

To YouTube, to search and download the video and to show its thumbnail. When you press **Update engine**, also to GitHub. Tapewind does not collect or send any data about you.
</details>

<details>
<summary><b>How do I uninstall it?</b></summary>

From **Settings > Apps** in Windows. Your downloads stay where they are.
</details>

## How it works

Tapewind is a window over programs that already do this job very well.

```mermaid
flowchart LR
  A[Interface<br>Svelte] -->|link and choice| B[Engine<br>Rust and Tauri]
  B --> C[yt-dlp<br>downloads]
  C --> D[Deno<br>YouTube's JavaScript]
  C --> E[FFmpeg<br>joins and converts]
```

The interface can only send a link and a choice. Rust checks that the link is a YouTube video and builds a clean one from its ID, so pasted text never reaches the other programs.

## Build from source

You need [Node.js 24](https://nodejs.org) and [Rust](https://rustup.rs). On Windows, also the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the C++ workload. On a Mac with Apple Silicon, the command line tools of Xcode (`xcode-select --install`).

```powershell
git clone https://github.com/TheArsenalz4/TapeWind.git
cd TapeWind
npm install
npm run binaries     # downloads yt-dlp, Deno and FFmpeg, and verifies them
npm run tauri dev
```

[CONTRIBUTING.md](CONTRIBUTING.md) explains the tests, the installer and how the code is organized.

## Contributing

Bug reports and ideas are welcome in [issues](https://github.com/TheArsenalz4/TapeWind/issues). To change the code, read [CONTRIBUTING.md](CONTRIBUTING.md) first.

## Responsible use

Download only videos that are yours, that have a free license, or that you have permission to save. You are responsible for respecting copyright and the terms of YouTube.

Tapewind is not affiliated with YouTube or Google.

## Credits

- [yt-dlp](https://github.com/yt-dlp/yt-dlp), [FFmpeg](https://ffmpeg.org) and [Deno](https://deno.com) do the hard work.
- [Tauri](https://tauri.app) and [Svelte](https://svelte.dev) make the app.
- The screenshots show [Big Buck Bunny](https://peach.blender.org), by the Blender Foundation, [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/).

## License

[GPL-3.0](LICENSE). The programs included in the installer have [their own licenses](THIRD_PARTY_NOTICES.md).
