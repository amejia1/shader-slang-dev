//! Integration test: run the `slangc` built from the vendored shader-slang
//! source and check that it reports the expected version.
//!
//! The vendored shader-slang source is pinned to a specific release, so the
//! expected version below must be updated whenever the vendored source
//! (the `shader-slang-src-*` partition crates and
//! `shader-slang-src/src/slang_version.rs`) is updated.

use std::path::PathBuf;
use std::process::Command;

/// Version the vendored shader-slang source is expected to report.
const EXPECTED_SLANG_VERSION: &str = "2026.23.1";

fn slangc_path() -> PathBuf {
    let name = if cfg!(windows) {
        "slangc.exe"
    } else {
        "slangc"
    };
    shader_slang_src::artifact_root().join("bin").join(name)
}

#[test]
fn slangc_reports_expected_version() {
    let slangc = slangc_path();
    assert!(slangc.is_file(), "slangc not found at {}", slangc.display());

    let output = Command::new(&slangc)
        .arg("-version")
        .output()
        .unwrap_or_else(|e| panic!("failed to run `{} -version`: {e}", slangc.display()));

    assert!(
        output.status.success(),
        "`{} -version` failed with {:?}",
        slangc.display(),
        output.status
    );

    // `slangc -version` prints the release version (to stderr).
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let version = stderr.trim();
    assert_eq!(
        version, EXPECTED_SLANG_VERSION,
        "the vendored shader-slang reports {version}, but this test expects \
         {EXPECTED_SLANG_VERSION}; update EXPECTED_SLANG_VERSION after updating \
         the vendored shader-slang source\nstdout: {stdout}\nstderr: {stderr}"
    );
}
