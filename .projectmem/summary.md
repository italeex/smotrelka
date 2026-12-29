# projectmem - AI vision

_Last updated: 2026-12-29_

## Project purpose
Rust framework and desktop viewer for the local [Cactus Mirage](https://huggingface.co/Cactus-Compute/mirage) vision model: scene description, objects with boxes and masks, OCR, relations, reasoning and structured forms. Runs fully offline on CPU; the inference engine sits behind a `Backend`…

## Recent issues
- [DONE] #legacy_245e Legacy issue: fix(sources): apply EXIF orientation when decoding photos -> fix(sources): apply EXIF orientation when decoding photos (fixed)

## Decisions
- No decisions logged yet.

## Notes
- M1: core types, Cactus FFI backend, CLI describe/doctor/fetch-model
- docs: sync plan with verified engine facts; log M1 in vault
- feat(sources): file and folder frame sources; aivision watch
- feat(sources): webcam frame source (nokhwa / MediaFoundation)
- New feature: feat(cli): local HTTP API (aivision serve: POST /describe, GET /health) [crates/cli/src/main.rs]
- New feature: feat(sources): video/stream (ffmpeg-sidecar) and screen (xcap) sources [crates/sources/src/lib.rs]
- New feature: feat(ui): egui desktop viewer with box, mask, text overlays and side panel [crates/cli/src/main.rs]
- Merge: chore: merge initial GitHub main README
- New feature: feat(ui): drag and drop files or browser images to analyze [crates/sources/src/lib.rs]

## Key files
- `.gitignore`
- `"AI vision/AI Vision/00 - \320\236\320\261\320\267\320\276\321\200 \320\270 \321\200\320\265\321\210\320\265\320\275\320\270\320\265.md"`
- `"AI vision/AI Vision/01 - Mirage \320\270 \320\264\320\262\320\270\320\266\320\276\320\272 Cactus.md"`
- `"AI vision/AI Vision/02 - \320\222\320\260\321\200\320\270\320\260\320\275\321\202\321\213 \320\270 \321\200\320\265\321\210\320\265\320\275\320\270\320\265.md"`
- `"AI vision/AI Vision/03 - Obsidian MCP \320\264\320\270\320\260\320\263\320\275\320\276\321\201\321\202\320\270\320\272\320\260.md"`
- `"AI vision/AI Vision/04 - \320\226\321\203\321\200\320\275\320\260\320\273.md"`
- `"AI vision/AI Vision/05 - API \320\272\320\276\320\275\321\202\321\200\320\260\320\272\321\202 (\320\277\321\200\320\276\320\262\320\265\321\200\320\265\320\275\320\276).md"`
- `"AI vision/\320\224\320\276\320\261\321\200\320\276 \320\277\320\276\320\266\320\260\320\273\320\276\320\262\320\260\321\202\321\214.md"`
- `Cargo.lock`
- `Cargo.toml`
- `config.example.toml`
- `crates/cactus/Cargo.toml`
- `crates/cactus/src/backend.rs`
- `crates/cactus/src/ffi.rs`
- `crates/cactus/src/lib.rs`
- `crates/cactus/src/paths.rs`
- `crates/cactus/tests/backend_test.rs`
- `crates/cli/Cargo.toml`
- `crates/cli/src/config.rs`
- `crates/cli/src/fetch.rs`

## Open questions
- None logged yet.
