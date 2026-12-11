# Studio validation

Acceptance is recorded separately from compilation and publication in [ISA.md](../ISA.md).

- [Final candidate 58e590f](https://github.com/gitwide-cloud/mp3-lab/actions/runs/48899457965): all required jobs passed, including eight Android API 35 tests. The added test restores a completed result, saves it to a MediaStore document, plays the saved MP3 and checks the source bytes are unchanged. APK archive/model checks and the existing signing certificate were verified. Maven source collection now uses a cache and official alternate endpoint with pinned source JAR hashes after an earlier HTTP 429 packaging failure.
- [Candidate 79e6f3d](https://github.com/gitwide-cloud/mp3-lab/actions/runs/48896672810): Windows/Linux builds, staged and silently installed Windows audio/stem/page-download checks, Android APK/unit transfer checks, and seven Android API 35 emulator tests passed.
- [Desktop cancellation candidate 684a51f](https://github.com/gitwide-cloud/mp3-lab/actions/runs/48897613933): all required jobs passed, including seven Android tests. Adds a real worker interruption assertion and corrected Cancel/Stop statuses.
- Independent Windows interaction acceptance passed against that staged binary: selection/fades/normalization transfer, combined preview, Stop/cancel and processed stem preview cancellation. All workspaces were inspected. Android acceptance viewed the real rendered workspace captures; functional mobile evidence comes from instrumentation.
- Real generated audio verifies trim/fades/gain/normalization, final Android document playback and seek position, overlapping mix duration, source preservation, pinned-model inference/reconstruction and decoded processed stem output.
- Tests run with an isolated Android QA app ID; production app data and private audio are not used. Windows UI acceptance uses a separate staged executable and generated tone.
- Build screenshots in `assets/screenshots` are captured from the real application, not illustrative mockups. Linux captures include the packaged model/runtime configuration.

The first mobile stem test crashed before the native session options/lifetime and memory settings were aligned with the worker. That failure was retained and followed by passing instrumentation runs. Independent Windows acceptance also found misleading cancellation/Stop text; the correction is tested and rechecked before publication.

Physical phone interaction, speakers/headphone listening, and broad public website availability are separate from these tests. Android page extraction is not implemented. Large/long sources and separation quality need user listening and device-specific assessment.
