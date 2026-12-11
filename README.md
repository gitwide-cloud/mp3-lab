<p align="center"><img src="assets/icon.png" alt="MP3 Lab icon" width="96"></p>
<h1 align="center">MP3⚡lab</h1>
<p align="center"><strong>An independent audio studio with a classic metallic player feel.</strong><br>Single-track editing | Multitrack mixes | Stem removal | Audio downloads</p>
<p align="center"><a href="https://github.com/gitwide-cloud/mp3-lab/releases">Downloads</a> | <a href="https://github.com/gitwide-cloud/mp3-lab/actions">Builds</a> | <a href="https://github.com/gitwide-cloud/mp3-lab/issues">Report a problem</a> | <a href="CONTRIBUTING.md">Contribute</a></p>

## Get MP3 Lab

**Windows: install `mp3-lab-setup.exe` from [GitHub Releases](https://github.com/gitwide-cloud/mp3-lab/releases).** The installer includes the audio tools it needs. Older ZIPs remain available for history; the installer is the supported Windows route.

Android users choose `mp3-lab.apk`. Linux users choose `mp3-lab-linux.zip` and install FFmpeg plus the desktop libraries below. These are preview builds.

**Studio preview (0.3)** adds the four workspaces below. Choose the installer/APK from the matching release; older downloads do not include all studio features. The [0.2.2 baseline](https://github.com/gitwide-cloud/mp3-lab/releases/tag/v0.2.2-preview.27) remains available.

![MP3 Lab single-track editor](assets/screenshots/desktop.png)

## Four workspaces, one independent app

| Workspace | What it does | Desktop | Android |
| --- | --- | --- | --- |
| Single Track | Trim, seek/preview, fades, gain, -16 LUFS normalization, constant 256 kbps MP3 | Yes | Yes; session recovery and waveform zoom |
| Multitrack | Independent lanes, timeline offsets, trims/fades/gain, project save/reopen, continuous mixed MP3 | Up to 32 clips | Up to 16 clips / 8 lanes |
| Stems | Real SCNet separation; vocal/drum/bass/other balance; remove vocals or keep vocals only | Bundled native CPU worker/model | Bundled ONNX model/runtime; selections up to 10 minutes |
| Downloader | Download, validate and open completed audio in the editor | Direct files and supported pages through bundled yt-dlp | Direct HTTPS audio files |

Stem separation is an offline render job, not a promise of real-time processing or perfect isolation. Mobile web-page extraction is not implemented. Protected/DRM media is unsupported. Download only media you have permission to use.

MP3 Lab has its own app identity, data and releases. It does **not** require AMP Verse, an AMP server or an AMP library. Selected MIT implementations are brought over with [source attribution](third-party/amp-verse/PROVENANCE.md). The supplied artwork and Winamp-inspired metallic theme stay here.

## A look inside

![Multitrack editing](assets/screenshots/desktop-multitrack.png)

<details>
<summary>Stems, downloader and Android screenshots</summary>

![Desktop stem removal](assets/screenshots/desktop-stems.png)
![Desktop downloader](assets/screenshots/desktop-downloader.png)
<img src="assets/screenshots/android-stems.png" alt="Android stem removal" width="280"> <img src="assets/screenshots/android-downloader.png" alt="Android audio downloader" width="280">

</details>

## Keep your work

Original source files stay unchanged. Save a multitrack project and retain its source audio; missing sources can be relinked. Moving projects between devices may require relinking. Android single-track sessions save in app-private storage and survive rotation/reopening. Uninstalling or clearing app data removes those sessions; export important work first.

Android signing is stable from 0.2.1 onward. A much older temporary-key preview may need one uninstall after exporting current work. No new signing identity is introduced here.

## Build and test

See [development setup](docs/DEVELOPMENT.md) for model/runtime packaging and audio tests. Rust desktop uses eframe; Android uses Java and FFmpegKit. Windows installers include FFmpeg/FFprobe/FFplay. Linux requires system `ffmpeg libxkbcommon-x11-0 libegl1 libgl1 libx11-6`, a desktop session and OpenGL support.

Changes are checked against [studio acceptance criteria](ISA.md). Build status, audio tests, visual acceptance and publication are tracked separately.

## Licensing

MP3 Lab code is MIT licensed. Audio tools, ONNX Runtime, SCNet, downloader dependencies and fonts keep their own licenses. Release packages include notices and corresponding source archives where required. See [third-party notices](THIRD_PARTY_NOTICES.md). Not affiliated with Winamp.
