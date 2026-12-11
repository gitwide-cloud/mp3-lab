# MP3 Lab standalone studio

## Intent and reference

Owner, 2026-12-11: “Clean up the git to look better, grab the feature from ampverse and put them in here lab should include the single trsck for, multi track editor. Stems removal, and the downloader all built in. Still a seperate project from ampverse”.

The approved metallic MP3 Lab reference remains `assets/references/ui.png`.
MP3 Lab keeps its own repository, executable, Android application ID, signing key, project files and releases. AMP Verse is a source of attributed MIT implementations, never a runtime prerequisite. Source audio stays unchanged. Existing history/downloads remain available.

## Acceptance criteria

- [x] Single-track: retain trim, zoom/seek, original/processed preview, fades, gain, -16 LUFS normalization, 256 kbps MP3 and Android session recovery. Existing audio/lifecycle tests remain required.
- [x] Multitrack: import multiple sources, independent lanes/offsets/trims/fades/gain, undo, saved/reopened project, preview and continuous 256 kbps MP3 export. Tests decode the final mixed file and check timing, source preservation and invalid/missing inputs.
- [x] Stems: actual pinned SCNet inference, independent vocal/drum/bass/other levels and vocal-removal preset. Model/runtime included; bounded windows, one job, cancellation and no silent substitute for inference. Tests run the real model and check output shape, reconstruction and a decodable processed export.
- [x] Downloader: built-in download controls, destination choice, progress/cancel, clear supported source types, completed audio validation and opening in the editor. Tests use a local HTTP audio fixture and verify cancellation/failure does not publish incomplete audio. No AMP Verse installation or server required.
- [x] Distribution: independent Windows installer and Android APK; Linux package; dependency notices/source attribution, retained Android signing identity, no edits to AMP Verse's working tree.
- [x] GitHub: readable branded README, current downloads, feature/platform matrix, screenshots, contribution/issue guidance, and release notes which distinguish tested support from limitations. Historical releases and assets retained.

## Status

Implementation and interaction acceptance are complete. Final candidate `58e590f` passed all required Windows/Linux/Android jobs in [run 48899457965](https://github.com/gitwide-cloud/mp3-lab/actions/runs/48899457965), including eight Android API 35 tests, saved-result document playback, real model inference and installed Windows dependency/download checks. Its APK retained the existing signing certificate and ARM64 production libraries. Main release publication is separately gated on all required jobs and verified through public asset downloads.

Independent Windows interaction acceptance passed on the staged `684a51f` binary: the 3–16 second selection transferred to multitrack with both 1.2-second fades and normalization intact; combined preview played; Stop/cancel returned cleanly. Remove-vocals processed preview cancellation also worked. All four workspaces were inspected. Android visual acceptance used real rendered captures; its functional evidence comes from the emulator tests. No physical phone or speaker listening is claimed.

The supplied metallic theme remains recognizable, with additional workspace navigation and mobile touch layouts. Source review found no remaining concrete blocker after corrections. See [validation evidence and limits](docs/STUDIO_VALIDATION.md).
