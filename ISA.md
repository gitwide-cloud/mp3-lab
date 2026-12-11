# MP3 Lab standalone studio

## Intent and reference

Owner, 2026-12-11: “Clean up the git to look better, grab the feature from ampverse and put them in here lab should include the single trsck for, multi track editor. Stems removal, and the downloader all built in. Still a seperate project from ampverse”.

The approved metallic MP3 Lab reference remains `assets/references/ui.png`.
MP3 Lab keeps its own repository, executable, Android application ID, signing key, project files and releases. AMP Verse is a source of attributed MIT implementations, never a runtime prerequisite. Source audio stays unchanged. Existing history/downloads remain available.

## Acceptance criteria

- [ ] Single-track: retain trim, zoom/seek, original/processed preview, fades, gain, -16 LUFS normalization, 256 kbps MP3 and Android session recovery. Existing audio/lifecycle tests remain required.
- [ ] Multitrack: import multiple sources, independent lanes/offsets/trims/fades/gain, undo, saved/reopened project, preview and continuous 256 kbps MP3 export. Tests decode the final mixed file and check timing, source preservation and invalid/missing inputs.
- [ ] Stems: actual pinned SCNet inference, independent vocal/drum/bass/other levels and vocal-removal preset. Model/runtime included; bounded windows, one job, cancellation and no silent substitute for inference. Tests run the real model and check output shape, reconstruction and a decodable processed export.
- [ ] Downloader: built-in download controls, destination choice, progress/cancel, clear supported source types, completed audio validation and opening in the editor. Tests use a local HTTP audio fixture and verify cancellation/failure does not publish incomplete audio. No AMP Verse installation or server required.
- [ ] Distribution: independent Windows installer and Android APK; Linux package; dependency notices/source attribution, retained Android signing identity, no edits to AMP Verse's working tree.
- [ ] GitHub: readable branded README, current downloads, feature/platform matrix, screenshots, contribution/issue guidance, and release notes which distinguish tested support from limitations. Historical releases and assets retained.

## Status

Implementation in progress on `feature/standalone-studio`. No new build published or installed. Acceptance pending real rendered desktop/mobile flows and exact-artifact tests.
