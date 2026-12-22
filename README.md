# Carrete

A desktop app that downloads a YouTube video as MP4, in the quality you choose, or just its audio as MP3 or M4A.

*Carrete* is Spanish for "reel". The interface is inspired by cassette tapes: each quality is a strip of tape, and the longer the strip, the bigger the file. During a download, the chosen strip empties and fills up again as the progress bar.

## Status

In development. It already downloads videos and audio on Windows when run from the source code. There is no installer yet. macOS comes later.

## Planned features

- Paste a link and see only the qualities that video actually has, up to 4K
- Save the video as MP4, or only the audio as MP3 or M4A
- See the approximate file size before downloading
- Follow real progress and cancel at any time, with no leftover files
- Choose the download folder and have it remembered
- Update the download engine from the app when YouTube changes
- Use the whole app with the keyboard

The interface is in Spanish.

## How it works

The interface never runs programs itself. It calls a small set of Rust commands, and Rust runs the tools and reports progress back.

| Part | Technology |
|---|---|
| App shell | Tauri 2 (Rust) |
| Interface | Svelte 5, TypeScript and Vite |
| Downloads | yt-dlp, with Deno for YouTube's JavaScript |
| Merging and converting | FFmpeg |

## Development

You need Node.js 24, Rust and, on Windows, the Visual Studio Build Tools with the C++ workload.

| Command | What it does |
|---|---|
| `npm install` | Install the interface packages |
| `npm run binaries` | Download yt-dlp, Deno and FFmpeg (about 150 MB) and verify their checksums |
| `npm run tauri dev` | Run the app and reload it as you edit |
| `npm run check` | Check the interface types |
| `npm test` | Test the scripts and the interface logic |
| `npm run tauri build -- --debug --no-bundle` | Build the app without an installer |

Run these from `src-tauri`:

| Command | What it does |
|---|---|
| `cargo test -p carrete-engine` | Test the download engine |
| `cargo run -p carrete-engine --example analyze -- LINK` | Show the qualities of a video |
| `cargo run -p carrete-engine --example download -- LINK 1080 FOLDER` | Download a video. Use `mp3` or `m4a` for audio, and add a number to cancel after that many seconds |

If npm fails with a certificate error because an antivirus inspects HTTPS, set `NODE_USE_SYSTEM_CA=1`.
