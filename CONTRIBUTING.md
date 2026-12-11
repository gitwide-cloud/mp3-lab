# Contributing to MP3 Lab

MP3 Lab is an independent project. Work here must not require AMP Verse, alter its library or reuse its application identity/signing keys.

Start with a focused issue and reproduce the behavior on the relevant platform. Keep the approved metallic interface and existing edit/preview/export behavior. New processing must leave source files intact and have cancellation, bounded resource use and a verified final output. Never substitute a filter for actual stem inference.

Run `cargo test --locked --manifest-path desktop/Cargo.toml`. Audio integration tests additionally require FFmpeg; stem tests require the packaged native runtime. Android uses JDK 17 and SDK 35; run its instrumentation tests with `-Pqa` to use a separate test identity. See [development setup](docs/DEVELOPMENT.md).

PRs should explain the user-visible behavior, validation performed, known platform limits, and dependency/provenance changes. Do not commit model binaries, build caches, private media, tokens or signing material. Keep old releases available and use ordinary upgrade paths.
