# AMP Verse code brought back to MP3 Lab

Source: https://github.com/gitwide-cloud/amp-verse at commit `29913a0de9e7b741b2cb29d1f8b75cacc4189ab5` (MIT; license adjacent).

Imported implementations:

- `vendor/amp-stem-worker`: bounded native SCNet spectral adapter/ONNX worker, with original notices and tests.
- `desktop/src/processing.rs`: Lab EQ/filter parameter validation.
- Android `MobileTimeline.java` and `WaveReader.java`: nondestructive multi-lane arranger and compact waveform decoding, adapted into `com.mp3lab.app`.
- `tools/package_stems.py`: hash-pinned native CPU runtime/model packaging, adapted to this repository.

Downloader HTTP transfer behavior derives from `gitwide-cloud/amp-downloader` (MIT), `DirectAudio.java`; upstream commit `c3de07f0a5eebcd01fc37e1e4d9ff1ce2a7fb65c` (https://github.com/gitwide-cloud/amp-downloader). Its MIT license is `Downloader-LICENSE`.

MP3 Lab is independent. These files are vendored and tested here; there is no dependency on an AMP Verse checkout, installed app, library, account or server. New MP3 Lab adaptations are covered by this repository's MIT license. Model/runtime licenses remain separately applicable.
