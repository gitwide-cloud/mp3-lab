# MP3 Lab third-party software

Original MP3 Lab code is MIT licensed; see LICENSE. This does not relicense its dependencies.

Desktop uses eframe/egui (MIT OR Apache-2.0), rfd (MIT), and their dependencies.
Each desktop ZIP includes dependency versions, license expressions and the license/notice files
distributed by the resolved Rust crates in `licenses/`. Cargo.lock records exact versions.
Windows bundles FFmpeg 8.1.3, LAME 3.100 and SDL2 2.32.10 as separate executables built from
preserved source. The LGPL FFmpeg build does not enable GPL or nonfree components. Windows
packages include the libraries' license texts; `windows-audio-sources.tar.gz` contains the source
archives and the complete cross-compilation recipe used for those binaries. Users may rebuild,
modify and replace these executables. The editor launches them as separate processes.
The Windows editor statically links its C runtime and needs no separate Visual C++ installer.
Linux uses the user's system FFmpeg. The desktop skin embeds Arimo fonts under the SIL Open
Font License; the license text is included in each desktop ZIP. Font source:
https://github.com/googlefonts/arimo (Arimo-Regular, Arimo-Bold and Arimo-BoldItalic).

Android dynamically links the unmodified `dev.ffmpegkit-maintained:ffmpeg-kit-audio:8.1.9`
libraries under LGPL-3.0. FFmpeg copyright belongs to its contributors; FFmpegKit was originally
created by Taner Sener and is maintained by the ffmpegkit-maintained project.
The audio build includes LAME, libilbc, Ogg/Vorbis, opencore-amr, Opus, Shine, SoXR,
Speex, TwoLAME and vo-amrwbenc, each under its own license. smart-exception-java 0.2.1
and smart-exception-common 0.2.1 (BSD-3-Clause) are used by the wrapper. The NDK libc++ runtime
has LLVM runtime license terms, also included. License texts and copyright notices are included in APK assets/licenses.
The app's Licenses button opens these notices.

Corresponding upstream source and build scripts are preserved in the release asset
`android-third-party-sources.zip`. The wrapper is pinned to commit
469e560b89a9ba4cab357d2c306c676b0c611745 (v8.1.9-lts-android); the archive includes
external library source archives selected by that commit's source.sh and a checksum manifest.
Upstream: https://github.com/ffmpegkit-maintained/ffmpeg/tree/469e560b89a9ba4cab357d2c306c676b0c611745
Build recipe: .github/workflows/build-81-free-audio.yml inside the upstream source archive.

Users may modify and replace the LGPL libraries and reverse engineer the combined application
to debug those modifications. Rebuild the AAR using the upstream audio recipe and NDK r27c,
replace the Gradle implementation dependency with `implementation files('libs/modified.aar')`,
and build this MIT-licensed app with Gradle 8.9 / JDK 17. Sign the resulting APK with your own
key; uninstall the preview first if its signing key differs (back up exported files first).
No production signing key or proprietary component is required to rebuild MP3 Lab.

The retro player styling is independently implemented. MP3 Lab is not affiliated with Winamp.


## Standalone studio expansion (0.3)

AMP Verse and AMP Downloader implementations are MIT licensed and vendored with source commits and licenses in `third-party/amp-verse`. This app does not require either product to be installed.

Bundled SCNet int8 model: square-zero-labs/scnet revision af9bf78fdf676109a67211b32a3b54a1069acd40, SHA256 98228931494151762a1c4ab1ec7899a894b1f81fd4a509921a9d2f9bacc50845. SCNet/model attribution and MIT license accompany the model. Native adapter provenance is in `vendor/amp-stem-worker/NOTICES.md`.

Microsoft ONNX Runtime 1.22.0 is MIT licensed. Native and Android runtime notices are bundled. Rust ort and FFT dependencies preserve their MIT/Apache notices in the distribution.

Desktop page downloads use yt-dlp 2026.12.06 (Unlicense), built here as a minimal independent executable with CPython (PSF license) and PyInstaller 6.16.0 (GPL bootloader exception). Optional mutagen, GNU Readline and other optional third-party provider libraries are excluded. The source tarball, build recipe, CPython license, PyInstaller exception and build inventory accompany releases. Site features needing excluded libraries or external JavaScript runtimes are not promised. Mobile networking derives from AMP Downloader's MIT DirectAudio implementation.
