# Changes

## 0.3.0 studio preview

- Keep MP3 Lab independent: same name, supplied metallic branding, Windows application identity and Android signing/application ID; no AMP Verse installation or server required.
- Add a nondestructive multitrack workspace with independent lanes, trim points, offsets, gain/fades, undo, project save/reopen/relink, mix preview and continuous 256 kbps MP3 export.
- Include the pinned SCNet source-separation model and CPU runtime for vocal removal, vocals-only output and vocal/drum/bass/other balance. Processing uses bounded windows and cancellation.
- Build in desktop direct-file/page downloads through a minimal extractor; Android supports direct HTTPS audio links. Completed audio can be previewed, saved and opened in the single-track editor.
- Preserve single-track previews, gain, fades, normalization and Android session/rotation recovery. Persist completed mobile results and stem presets, and coordinate preview audio focus.
- Correct desktop cancellation reporting and clear playback status on Stop.
- Include Windows app-local C++ runtime dependencies, corresponding sources/attribution and model/runtime/downloader notices.
- Refresh GitHub documentation, screenshots, contribution guidance and issue templates. Older releases/downloads are retained.

Website extraction depends on the site and the included extractor capabilities. Optional site features requiring excluded provider libraries or external JavaScript runtimes are not promised. Android stems process selections up to ten minutes; separation quality and time depend on the source/device.

## 0.2.2

Fixed Android waveform seeking and verified saved MP3 documents, retaining trim, zoom, 1 ms adjustments, screen-awake editing and saved sessions.
