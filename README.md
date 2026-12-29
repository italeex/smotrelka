# Smotrelka — local vision with Cactus Mirage

Rust framework and desktop viewer for the local [Cactus Mirage](https://huggingface.co/Cactus-Compute/mirage) vision model: scene description, objects with boxes and masks, OCR, relations, reasoning and structured forms. Runs fully offline on CPU; the inference engine sits behind a `Backend` trait so a pure-Rust/wgpu backend can replace the FFI implementation later.

## Workspace

| Crate | Purpose |
| --- | --- |
| `crates/core` | Backend-agnostic types: `Frame`, `Bbox` (0..1000 scale), `DescribeOptions`, `VisionResult`, `Backend` and `FrameSource` traits |
| `crates/cactus` | FFI backend to the official `libcactus` 4.2.2 engine (`libloading`), 16 MiB output buffer with grow-retry, `Mutex`-serialized inference |
| `crates/sources` | Frame sources: file, folder, webcam (nokhwa / MediaFoundation), video & streams (ffmpeg-sidecar), screen capture (xcap) |
| `crates/ui` | egui/eframe viewer: photo with box, mask and OCR overlays plus side panel |
| `crates/cli` | `aivision` binary: describe, watch, serve, ui, doctor, fetch-model |

## Quickstart

```sh
cargo build --workspace
target/debug/aivision.exe fetch-model          # downloads mirage.cact + libcactus.dll into %LOCALAPPDATA%\aivision\cache (sha256 pinned)
target/debug/aivision.exe doctor
target/debug/aivision.exe describe photo.jpg
target/debug/aivision.exe describe photo.jpg --json
target/debug/aivision.exe ui photo.jpg         # desktop viewer; drop a file or browser image onto the window
```

Or run `start.bat` (double-click; optional image path or drag a photo onto it). It builds/fetches the model if needed, starts the HTTP API on port 7070 if not running, opens a file picker when no image is given, and launches the viewer.

Artifacts are fetched from Hugging Face at pinned revisions with verified SHA-256:

- `Cactus-Compute/mirage@76c1e9e5...` → `mirage.cact` (`4249a0f7...`)
- `Cactus-Compute/cactus@7a7cdaec...` wheel 4.2.2 → `cactus/libcactus.dll`

Override locations with `AIVISION_DLL` / `AIVISION_CONFIG` or a config file (`--config path`, see `config.example.toml`).

## Commands

```text
aivision describe photo.jpg [--json] [--language en|de|fr|es|it|nl|pl] [--form form.json] [--config cfg.toml]
aivision watch --source folder:C:/images [--limit N] [--json]
aivision ui photo.jpg [--language ...] [--form form.json] [--config cfg.toml]
aivision serve [--port 7070] [--config cfg.toml]      # POST /describe (raw image bytes), GET /health
aivision doctor
aivision fetch-model
```

Source specs (`watch --source`):

| Spec | Source |
| --- | --- |
| `file:photo.jpg` | single image |
| `folder:C:/images` | all images in a folder (sorted) |
| `webcam:0` | local webcam via MediaFoundation |
| `video:clip.mp4` | video file decoded by FFmpeg (auto-downloaded beside the binary on first use) |
| `stream:https://...` | network stream via FFmpeg |
| `screen:0` | monitor capture (xcap) |

Photos are decoded with EXIF orientation applied, so boxes land correctly on phone/camera shots.

## Forms

`--form` takes a JSON object with named fields. Confirmed schemas:

```json
{
  "is_stop_sign": {"enum": ["yes", "no"]},
  "objects_count": {"type": "integer", "minimum": 0, "maximum": 10}
}
```

The result appears under `form` with `value` and `probabilities` (choice results include a `"-"` key for "none"). `text`/`box` field schemas are not yet verified.

## HTTP API

```sh
curl -X POST --data-binary "@photo.jpg" "http://127.0.0.1:7070/describe?language=en"
```

Returns the same JSON as `describe --json`. `GET /health` reports backend and engine version.

## Config

See `config.example.toml`: backend paths, `sections`, `fields`, `mask_format` (`largest|merged|polygons|bitmap`), `conf`, `text_conf`, `language` (`"auto"` or `en|de|fr|es|it|nl|pl`), UI flags.

## Notes

- The 4.2.2 Cactus engine is CPU-only; an RTX 3050 gives no speedup until a GPU backend exists.
- Reference timing: ~0.8–1.0 s per 342x512 frame.
- Object `id` is not unique (the same entity reuses its id), boxes are `[x1, y1, x2, y2]` on a 0..1000 scale.
- `cactus_describe` returns a token count (`>=0`) on success; buffer overflow is reported as `"N bytes needed"` and retried.
