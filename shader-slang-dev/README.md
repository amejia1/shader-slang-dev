# shader-slang-dev

[![Latest version](https://img.shields.io/crates/v/shader-slang-dev.svg)](https://crates.io/crates/shader-slang-dev)
[![Documentation](https://docs.rs/shader-slang-dev/badge.svg)](https://docs.rs/shader-slang-dev)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](https://github.com/amejia1/shader-slang-dev/blob/main/LICENSE-MIT)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue)](https://github.com/amejia1/shader-slang-dev/blob/main/LICENSE-APACHE)

Locates an installed [shader-slang](https://github.com/shader-slang/slang)
toolchain, or builds the vendored source with the `vendored` feature.

Accessors include:

- `slangc()` and `binary(name)` for executables.
- `artifact_root()`, `bin_dir()`, `lib_dir()`, `include_dir()`, and `share_dir()`.
- `locate()` and `source()` for the selected origin.
- `shader_slang_home()`, `common_locations()`, `is_install_root()`, and
  `is_complete_install_root()` for installed-toolchain discovery.
- `SHADER_SLANG_HOME_ENV_VAR` constant.

## Default: installed toolchain

The runtime lookup checks `$SHADER_SLANG_HOME` first, then common OS- and
architecture-specific install locations. `SHADER_SLANG_HOME` is authoritative;
common locations must contain `bin/slangc` and a versioned standard-module
tree (any release). `locate()` returns `Location::Home` or
`Location::System`, and `source()` returns `"home"` or `"system"`.

The crate does not pin a shader-slang release; it locates whatever is
installed. Run `slangc -version` to determine the version in use.

Download and extract a release tarball yourself to use prebuilt artifacts,
then set `SHADER_SLANG_HOME` to its root. The crate does not download source
or distribution tarballs.

## Compiling shaders to SPIR-V

Add the crate as a build dependency:

```toml
[build-dependencies]
shader-slang-dev = "1"
```

A typical use is a `build.rs` that compiles the crate's Slang sources with the
located `slangc` and embeds the SPIR-V output in the crate. Given a compute
shader in `shaders/scale.slang`:

```slang
// Doubles every element of an input buffer. Vulkan/SPIR-V bindings are
// assigned automatically, in declaration order.
StructuredBuffer<float> input;
RWStructuredBuffer<float> output;

[shader("compute")]
[numthreads(64, 1, 1)]
void main(uint3 tid : SV_DispatchThreadID) {
    output[tid.x] = input[tid.x] * 2.0;
}
```

compile it from the crate's `build.rs`:

```rust
// build.rs
use std::{path::Path, process::Command};

fn main() {
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR is set in build scripts");
    let shader = Path::new("shaders").join("scale.slang");
    let spirv = Path::new(&out_dir).join("scale.spv");

    // Recompile whenever the shader changes.
    println!("cargo:rerun-if-changed={}", shader.display());

    // `-target spirv` selects the SPIR-V output; `-profile glsl_450`
    // selects a broadly compatible language profile.
    let status = Command::new(shader_slang_dev::slangc())
        .arg(&shader)
        .arg("-o")
        .arg(&spirv)
        .args(["-target", "spirv", "-profile", "glsl_450"])
        .status()
        .expect("failed to run slangc");
    assert!(status.success(), "slangc failed compiling {}", shader.display());
}
```

and embed the compiled module in the crate:

```rust
const SCALE_SPIRV: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/scale.spv"));
```

`SCALE_SPIRV` holds the SPIR-V module code; pass it to the graphics API's
shader-module creation call (Vulkan's `VkShaderModuleCreateInfo::p_code`,
wgpu's SPIR-V shader-module creation, and so on).

To compile a whole shader directory, iterate over its entries and repeat the
`Command` per `.slang` file; emit `cargo:rerun-if-changed` for the directory
itself so that new shader files trigger a rebuild.

## `vendored`: build the included source

```toml
[build-dependencies]
shader-slang-dev = { version = "1", features = ["vendored"] }
```

The `shader-slang-src` dependency reassembles the complete source from its
`shader-slang-src-*` partition crates, builds it with CMake, and installs it
under its `$OUT_DIR/slang-artifact`. No clone or download occurs. This mode
uses only `Location::Vendored`; `SHADER_SLANG_HOME` and common locations are
ignored, and `source()` returns `"vendored"`.

CMake >= 3.20 and a C/C++ toolchain are required. The build installs static
compiler/runtime libraries and shared backend plugins. Manually installed
release tarballs usually contain shared compiler libraries instead.

`install_artifacts(&Path)` and the `shader-slang-dev-installer` binary are
available with `vendored` and copy the vendored tree, preserving symlinks:

```sh
cargo run --features vendored --bin shader-slang-dev-installer -- /opt/slang
```

See the workspace `README.md` for the complete location lists, build layout,
and source-update instructions.
