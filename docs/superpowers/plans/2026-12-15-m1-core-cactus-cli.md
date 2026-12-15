# M1 — core + cactus backend + CLI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rust workspace where `aivision describe photo.jpg --json` prints Mirage's structured JSON using the official Cactus runtime.

**Architecture:** 5-crate workspace (`core`, `cactus`, `sources`, `ui`, `cli`). M1 ships `core` (types, options mapping, geometry), `cactus` (libloading FFI backend + artifact discovery), `cli` (`describe`, `doctor`, `fetch-model`). `sources`/`ui` are stubs created empty so later milestones add crates, not restructure.

**Tech Stack:** Rust stable (MSVC), `serde`/`serde_json`, `libloading`, `image`, `clap`, `toml`, `directories`, `reqwest` (blocking, rustls), `thiserror`.

**Spec:** `docs/superpowers/specs/2026-12-15-ai-vision-design.md`

## Global Constraints

- Windows 11, MSVC toolchain, Rust stable; code must not contain absolute paths.
- Inference is serialized: one engine load per process, calls behind `Mutex`.
- Boxes arrive on a 0..1000 scale; pixel conversion happens in `core` only.
- Unknown JSON fields from the model are preserved in `extra`, never dropped.
- `cactus_describe` failure surfaces `cactus_last_error()` text, never a panic.
- Model artifacts: `mirage.cact` (21.6 MB) from HF `Cactus-Compute/mirage`; `libcactus.dll` extracted from wheel `cactus_runtime-4.2.2-py3-none-win_amd64.whl`.

## Review Focus

- Corrupt or unreadable weights file: user gets a typed error, exit code 2, no panic.
- Missing DLL: error names the searched locations.
- Wrong image (grayscale, 16-bit, EXIF-rotated): converted to 8-bit RGB, orientation applied.
- Very large image: decoded and passed as-is; no silent downscale in M1, but frame dimensions reported.
- Empty form / form ordering: field order preserved exactly as supplied.

---

### Task 1: Workspace and core types

**Files:**
- Create: `Cargo.toml`, `crates/core/Cargo.toml`, `crates/core/src/lib.rs`, `crates/core/src/types.rs`, `crates/core/src/options.rs`, `crates/core/src/bbox.rs`, `crates/cli/Cargo.toml`, `crates/cli/src/main.rs`
- Test: `crates/core/tests/core_test.rs`

**Interfaces:**
- Produces:
  - `Frame { pub width: u32, pub height: u32, pub rgb: Vec<u8>, pub seq: u64 }`, `Frame::new(width, height, rgb) -> Result<Frame, CoreError>`
  - `Bbox { pub x1: i32, pub y1: i32, pub x2: i32, pub y2: i32 }`, `Bbox::to_pixels(&self, w: u32, h: u32) -> (f32, f32, f32, f32)`
  - `DescribeOptions { sections: Vec<String>, fields: Vec<String>, mask_format: MaskFormat, language: Option<String>, keywords: Vec<String>, conf: Option<f32>, text_conf: Option<f32>, max_objects: Option<u32>, max_text_lines: Option<u32>, max_tokens: Option<u32>, form: Option<serde_json::Value> }`, `to_json(&self) -> String`
  - `VisionResult { scene: Option<Value>, objects: Vec<Object>, text: Vec<TextLine>, relations: Vec<Value>, reasoning: Option<String>, form: Option<Value>, extra: serde_json::Map<String, Value> }`
  - `Object { id: u32, name: String, bbox: Bbox, score: f32, mask: Option<Value>, extra: Map<String, Value> }`
  - `trait Backend { fn describe(&self, frame: &Frame, opts: &DescribeOptions) -> Result<VisionResult, CoreError>; fn name(&self) -> &'static str; }`

- [ ] **Step 1: Write the failing test** `crates/core/tests/core_test.rs`

```rust
use vision_core::{Bbox, DescribeOptions, Frame, MaskFormat};

#[test]
fn bbox_maps_thousand_scale_to_pixels() {
    let b = Bbox { x1: 0, y1: 0, x2: 1000, y2: 500 };
    assert_eq!(b.to_pixels(640, 480), (0.0, 0.0, 640.0, 240.0));
}

#[test]
fn frame_rejects_mismatched_rgb_len() {
    assert!(Frame::new(2, 2, vec![0; 11]).is_err());
}

#[test]
fn options_json_is_stable_and_ordered() {
    let opts = DescribeOptions {
        sections: vec!["objects".into()],
        fields: vec!["bbox".into()],
        mask_format: MaskFormat::Polygons,
        form: Some(serde_json::json!({"sign": {"enum": ["stop", "yield"]}})),
        ..Default::default()
    };
    assert_eq!(
        opts.to_json(),
        r#"{"sections":["objects"],"fields":["bbox"],"mask_format":"polygons","form":{"sign":{"enum":["stop","yield"]}}}"#
    );
}
```

- [ ] **Step 2: Run test to verify it fails** — `cargo test -p vision-core`; expected: compile error, crate missing.

- [ ] **Step 3: Implement** types with `serde` derives; `to_json` skips `None`/empty via `serde(skip_serializing_if = "Option::is_none")`; `MaskFormat` enum `Largest|Merged|Polygons|Bitmap` serialized lowercase (verified valid set; `rle` does not exist, `"auto"` language is invalid — pass NULL).

- [ ] **Step 4: Run test to verify it passes** — `cargo test -p vision-core`.

- [ ] **Step 5: Commit** — `git commit -m "feat(core): frame, bbox, options, result types"`

---

### Task 2: Cactus FFI backend

**Files:**
- Create: `crates/cactus/Cargo.toml`, `crates/cactus/src/lib.rs`, `crates/cactus/src/ffi.rs`, `crates/cactus/src/paths.rs`
- Test: `crates/cactus/tests/backend_test.rs`

**Interfaces:**
- Consumes: `vision_core::{Backend, Frame, DescribeOptions, VisionResult, CoreError}`
- Produces: `CactusBackend::load(weights: &Path, dll: &Path, threads: Option<usize>) -> Result<CactusBackend, CoreError>`; `fn engine_version(&self) -> &'static str` returns `"4.2.2"`; `paths::find_dll() -> Result<PathBuf, CoreError>`, `paths::default_weights() -> PathBuf` (uses `directories::ProjectDirs::from("", "", "aivision")`).

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn missing_dll_reports_searched_path() {
    let err = CactusBackend::load(Path::new("nope.cact"), Path::new("C:/definitely/not/here.dll"), None)
        .unwrap_err();
    assert!(err.to_string().contains("libcactus"));
}

#[test]
fn missing_weights_reports_path() {
    let err = paths::ensure_weights(Path::new("C:/nope/mirage.cact")).unwrap_err();
    assert!(err.to_string().contains("mirage.cact"));
}
```

- [ ] **Step 2: Run** — `cargo test -p vision-cactus`; expected FAIL.

- [ ] **Step 3: Implement** `ffi.rs` with `libloading::Library` kept alive inside the backend; declare `cactus_load`, `cactus_models`, `cactus_describe`, `cactus_last_error`, `cactus_set_threads`, `cactus_reset`; `describe` copies RGB bytes, builds CString options, uses a 16 MiB buffer (`rc>=0` = token count of a NUL-terminated JSON; `rc<0` reads `cactus_last_error()` and, on `N bytes needed`, reallocates to N and retries), parses `serde_json` into `VisionResult`.

- [ ] **Step 4: Run** — `cargo test -p vision-cactus`; both pass without a real DLL (errors are path checks).

- [ ] **Step 5: Commit** — `git commit -m "feat(cactus): libloading backend and artifact paths"`

---

### Task 3: CLI describe + config

**Files:**
- Create: `crates/cli/src/main.rs`, `crates/cli/src/config.rs`, `crates/cli/src/cmd_describe.rs`, `config.example.toml`
- Test: `crates/cli/tests/cli_test.rs`

**Interfaces:**
- Produces: `Config::load(path: Option<&Path>) -> Result<Config, CoreError>` with defaults from the spec; CLI `aivision describe <image> [--json] [--config <path>] [--form <path>] [--language <code>]`; exit code 2 for missing artifacts.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn defaults_match_spec() {
    let cfg = Config::default();
    assert_eq!(cfg.inference.mask_format, "polygons");
    assert_eq!(cfg.inference.conf, 0.5);
    assert_eq!(cfg.backend.kind, "cactus");
}

#[test]
fn describe_without_artifacts_exits_2() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_aivision"))
        .args(["describe", "does-not-exist.jpg"])
        .env("AIVISION_CONFIG", "does-not-exist.toml")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}
```

- [ ] **Step 2: Run** — `cargo test -p vision-cli`; expected FAIL.

- [ ] **Step 3: Implement** clap parser, TOML config with serde defaults, image loading via `image` + `image::imageops` for EXIF orientation, JSON printed to stdout, timing to stderr.

- [ ] **Step 4: Run** — `cargo test -p vision-cli`.

- [ ] **Step 5: Commit** — `git commit -m "feat(cli): describe command and config"`

---

### Task 4: fetch-model and doctor

**Files:**
- Create: `crates/cli/src/cmd_fetch.rs`, `crates/cli/src/cmd_doctor.rs`
- Test: `crates/cli/tests/cli_test.rs` (extend)

**Interfaces:**
- Produces: `aivision fetch-model` downloads `mirage.cact` and the wheel, extracts `libcactus.dll` into the cache dir, prints both absolute paths; `aivision doctor` prints DLL path, weights path, DLL load result, and image source availability.

- [ ] **Step 1: Write the failing test** — `doctor` on a clean cache exits 0 and prints `weights: <missing>`.

- [ ] **Step 2: Run** — expected FAIL.

- [ ] **Step 3: Implement** `reqwest::blocking` downloads with progress, `zip` crate for the wheel entry `cactus/libcactus.dll`, cache dir from `directories`.

- [ ] **Step 4: Run tests**, then a manual end-to-end: `aivision fetch-model && aivision describe test.jpg --json` prints a JSON with non-empty `objects` (engine check, not in CI).

- [ ] **Step 5: Commit** — `git commit -m "feat(cli): fetch-model and doctor"`

---

### Task 5: README and workspace stubs

**Files:**
- Create: `README.md`, `crates/sources/Cargo.toml`, `crates/sources/src/lib.rs`, `crates/ui/Cargo.toml`, `crates/ui/src/main.rs`

- [ ] **Step 1: Write** README: what it is, requirements (engine is CPU-only, ~0.9 s/frame on the reference machine), quickstart `cargo run -p vision-cli -- fetch-model` then `describe`, config table, note about M2–M5.
- [ ] **Step 2: Create stub crates** with a `main.rs` that prints "not implemented in M1".
- [ ] **Step 3: Verify** — `cargo build --workspace` and `cargo test --workspace` pass.
- [ ] **Step 4: Commit** — `git commit -m "docs: readme and workspace stubs"`
