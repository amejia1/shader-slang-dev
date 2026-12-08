# shader-slang-dev

[![Latest version](https://img.shields.io/crates/v/shader-slang-dev.svg)](https://crates.io/crates/shader-slang-dev)
[![Documentation](https://docs.rs/shader-slang-dev/badge.svg)](https://docs.rs/shader-slang-dev)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](https://github.com/amejia1/shader-slang-dev/blob/main/LICENSE-MIT)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue)](https://github.com/amejia1/shader-slang-dev/blob/main/LICENSE-APACHE)

Rust crates for locating an installed [shader-slang](https://github.com/shader-slang/slang)
toolchain or building it entirely from vendored source.

- **`shader-slang-dev`** exposes `PathBuf` accessors for `slangc`, other
  binaries, libraries, headers, and share data. Its optional `vendored`
  feature selects artifacts built from the vendored source.
- **`shader-slang-src`** reassembles and builds the complete source, including
  all submodules, and installs it into its `$OUT_DIR/slang-artifact`.
- **`shader-slang-src-*`** are the source-partition crates. Every partition
  packages below the crates.io 10 MiB limit. The aggregator depends on all of
  them with the same exact crate version. Each partition's `source.tar` is
  stored in [Git LFS](https://git-lfs.github.com/).

## Locating an installation (default)

Without features, `shader-slang-dev` only locates an existing installation at
runtime, in this order:

1. **`$SHADER_SLANG_HOME`** — an install prefix containing `bin/slangc`.
   Authoritative: when set, it is used as-is:
   ```sh
   export SHADER_SLANG_HOME=/opt/slang-linux-x86_64
   ```
2. **Common install locations**, per OS and CPU architecture (see
   `shader_slang_dev::common_locations()`). A location counts only when it
   provides `bin/slangc` and a versioned standard-module tree
   `slang-standard-module-<version>` (any release) under `lib/` or `bin/`:
   - Linux: `/usr/local`, `/usr`, `/opt/slang`, `/opt/shader-slang`,
     `/opt/slang-<arch>`, `/opt/slang-linux-<arch>` (the same two under
     `/usr/local`), `$HOME/.local`, `$HOME/slang`, `$HOME/slang-linux-<arch>`.
   - macOS: `/usr/local`, `/opt/homebrew`, `/opt/slang`, `/opt/shader-slang`,
     `/opt/slang-<arch>`, `/opt/slang-macos-<arch>` (the same two under
     `/usr/local`), `$HOME/.local`, `$HOME/slang`, `$HOME/slang-macos-<arch>`.
   - Windows: `%ProgramFiles%\slang`, `%ProgramFiles%\shader-slang` (and the
     `(x86)` / `ProgramW6432` variants), `%LOCALAPPDATA%\slang`,
     `%LOCALAPPDATA%\Programs\slang`, `C:\slang`, `C:\slang-<arch>`,
     `C:\slang-windows-<arch>`, `%USERPROFILE%\slang`,
     `%USERPROFILE%\slang-windows-<arch>`.

`locate()` returns `Location::Home`, `Location::System`, or `None`;
`source()` reports `"home"`, `"system"`, or `"none"`. `artifact_root()`
panics with the searched locations when no installation is found.

The crate does not pin a shader-slang release: it locates whatever is
installed. Run `slangc -version` to determine the version in use.

To use a release tarball, download and extract it yourself, then set
`SHADER_SLANG_HOME` or extract it into a common location. No distribution URL
is needed or read by the crates.

## Usage

```toml
[build-dependencies]
shader-slang-dev = "1"
```

The accessors return paths inside the located installation:

```rust
let slangc = shader_slang_dev::slangc();
let _lib_dir = shader_slang_dev::lib_dir();         // link: `-L <dir>`
let _include_dir = shader_slang_dev::include_dir(); // compile: `-I <dir>`
```

## Compiling shaders to SPIR-V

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

## Building vendored source

Enable `vendored` to build the vendored source instead of locating an installed
toolchain:

```toml
[build-dependencies]
shader-slang-dev = { version = "1", features = ["vendored"] }
```

`shader-slang-src` extracts every `source.tar` partition over one tree, checks
that all submodule directories are populated, then configures and builds with
CMake. The source is already present in the crates: no Git clone, source URL,
or distribution URL is used. **`SHADER_SLANG_HOME` and common locations are
ignored in this mode.** `locate()` returns `Location::Vendored` and `source()`
returns `"vendored"`.

The CMake configuration uses a static compiler library, disables tests,
examples, RHI, gfx, and the downloadable LLVM backend, and enables the glslang
backend. The release's numeric and full versions are supplied explicitly because
Git metadata is absent. The build requires CMake >= 3.20 and a C/C++
toolchain; Git is not required.

The installed layout matches the release tarballs:

- `bin/` — `slangc`, `slangd`, `slang`, `slangi`, and a copy of the standard
  modules needed by the statically linked compiler.
- `lib/` — static libraries, shared runtime plugins, standard modules, and
  CMake package files.
- `include/` — public headers.
- `share/` — documentation and agent skills.
- license and third-party notice files at the root.

Vendored builds install static compiler/runtime libraries. A manually
installed release tarball generally provides shared libraries instead.

## Installing the selected artifacts

With `vendored`, `install_artifacts(&Path)` recursively copies the vendored
artifact tree, preserving symlinks. The installer binary wraps it:

```sh
cargo run --features vendored --bin shader-slang-dev-installer -- /opt/slang
# The installation can then be used without the feature:
export SHADER_SLANG_HOME=/opt/slang
```

## Updating the vendored release

All Rust crates share `workspace.package.version` in the root `Cargo.toml`.
Change that single value before packaging a new set.
`shader-slang-src` requires every partition at that exact version.

Run the POSIX shell generator. The packaged release is the hard-coded
`tag` variable near the top of the script; change it to package a
different release:

```sh
devops/package-shader-slang-source.sh
```

The script:

1. Makes a shallow clone of the tag and recursively shallow-clones every
   submodule (Git with `core.longpaths=true` supports deep Windows paths).
2. Deletes all `.git` directories and files.
3. Creates `shader-slang-src-core-*` and `shader-slang-src-external-*` crates,
   recursively splitting directories above 9 MiB and then best-fit packing the
   measured items into shared source archives.
4. Regenerates the aggregator's exact-version dependencies and source list,
   and the source crate's generated `SLANG_VERSION` constant.
5. Runs `cargo package` for every partition and rejects any `.crate` above
   10 MiB.

For a previously prepared checkout, set
`SHADER_SLANG_SOURCE_CHECKOUT=/path/to/slang`; the script still removes its
Git metadata. Without that variable, its temporary clone lives under
`target/source-packaging/`.

Validate the script with:

```sh
shellcheck -s dash devops/package-shader-slang-source.sh
```

The partition `source.tar` files are tracked with [Git LFS](https://git-lfs.github.com/)
by the `shader-slang-src-*/source.tar` pattern in `.gitattributes`. Cloning the
repository requires `git-lfs` (e.g. `git lfs install` before or after cloning)
so `vendored` builds find real archives instead of pointer files. The pattern
covers every partition the generator creates, so newly packaged partitions are
tracked automatically.

Publish partition crates before `shader-slang-src`, and publish
`shader-slang-src` before `shader-slang-dev`, so registry dependencies resolve
at every step.
