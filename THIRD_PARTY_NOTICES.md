# Third-party software

The Tapewind installer includes these programs. They are not modified, and Tapewind runs them as separate programs.

| Program | Version | License | Source code |
|---|---|---|---|
| [yt-dlp](https://github.com/yt-dlp/yt-dlp) | 2026.12.12 | Unlicense for its own code. The program as a whole is GPL-3.0-or-later | [Source](https://github.com/yt-dlp/yt-dlp/tree/2026.12.12), [licenses of its parts](https://github.com/yt-dlp/yt-dlp/blob/2026.12.12/THIRD_PARTY_LICENSES.txt) |
| [FFmpeg](https://ffmpeg.org) for Windows | N-129398-gbfce5ca571 | GPL-3.0-or-later in this build | [FFmpeg source](https://github.com/FFmpeg/FFmpeg/tree/bfce5ca571a79b413a9e10f901f0ba23f342c6c9), [build scripts and dependencies](https://github.com/yt-dlp/FFmpeg-Builds/tree/autobuild-2026-11-29-21-54) |
| [FFmpeg](https://ffmpeg.org) for Mac | 9.1 | GPL-3.0-or-later in this build | [FFmpeg source](https://github.com/FFmpeg/FFmpeg/tree/n9.1), [build script](https://git.martin-riedl.de/ffmpeg/build-script), [versions of its dependencies](https://ffmpeg.martin-riedl.de/download/macos/arm64/1795207104_9.1/versions.txt) |
| [Deno](https://deno.com) | 2.9.10 | MIT | [Source](https://github.com/denoland/deno/tree/v2.9.10) |

The text of the GPL is in [LICENSE](LICENSE), and in `LICENSE.txt` once installed.

The interface uses the [Familjen Grotesk](https://github.com/Familjen-Sthlm/Familjen-Grotesk) typeface, under the SIL Open Font License 1.1.

The libraries compiled into the app are listed with their licenses in `THIRD_PARTY_LICENSES.txt`, inside the installation folder, or in `Contents/Resources` inside the app on Mac.

If you need the source code of any of these programs and a link does not work, [open an issue](https://github.com/TheArsenalz4/TapeWind/issues).

The screenshots show [Big Buck Bunny](https://peach.blender.org) by the Blender Foundation, under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/).

## License of Deno

```
MIT License

Copyright 2018-2026 the Deno authors

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```
