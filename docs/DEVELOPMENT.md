# Standalone development

The Rust desktop and Java Android applications share a product, not a required server. Native audio tools, the hash-pinned SCNet model and the CPU inference runtime are packaged for users; no AMP Verse installation is required.

## Desktop

1. `cargo build --release --manifest-path vendor/amp-stem-worker/Cargo.toml --target-dir desktop/target`
2. `python tools/prepare_studio_assets.py windows` (or `linux`).
3. `cargo test --locked --manifest-path desktop/Cargo.toml`
4. With FFmpeg on PATH and `MP3_LAB_STEM_RUNTIME` set to the absolute `studio-runtime/stems` directory, run tests with `-- --include-ignored`.
5. `cargo build --locked --release --manifest-path desktop/Cargo.toml`

For source builds, place `studio-runtime` beside the executable as `studio` or set `MP3_LAB_STEM_RUNTIME`. Published Windows installers include all required tools. Linux uses system FFmpeg and desktop libraries.

## Android

Run `python tools/prepare_studio_assets.py android` and `python tools/prepare_android_sources.py`, then `gradle -p android -Pqa :app:connectedDebugAndroidTest :app:lintDebug`. QA has a distinct app ID and does not replace a user's editing app. Published APKs retain MP3 Lab's existing signing identity; keys are never committed.

Mobile stems process selections up to ten minutes in eleven-second windows, with one job at a time and a Cancel action. Long inference is not a real-time playback promise. The mobile downloader handles direct HTTPS audio files; desktop also includes a pinned site extractor. Failed/cancelled operations never replace source audio.

## Provenance

AMP Verse adapters are vendored under MIT with their source commit and original licenses in `third-party/amp-verse`. SCNet, ONNX Runtime, Rust libraries and bundled downloader dependencies retain separate notices. All adapters and project IDs are owned and released by MP3 Lab.

Desktop projects with per-clip stem/EQ/filter processing retain those settings when opened on Android, but mobile timeline rendering rejects them explicitly. Render the processed clip on desktop and relink it on mobile. Mobile also enforces its smaller lane/clip limits.
