use std::path::Path;

use vision_cactus::CactusBackend;

#[test]
fn missing_dll_reports_libcactus() {
    let err = CactusBackend::load(
        Path::new("nope.cact"),
        Path::new("C:/definitely/not/here.dll"),
        None,
    )
    .err()
    .expect("load should fail");
    assert!(err.to_string().contains("libcactus"), "got: {err}");
}

#[test]
fn missing_weights_reports_mirage() {
    let err = vision_cactus::paths::ensure_weights(Path::new("C:/nope/mirage.cact")).unwrap_err();
    assert!(err.to_string().contains("mirage.cact"), "got: {err}");
}
