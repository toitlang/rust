# The Toit Xtensa Rust toolchain

This branch of [toitlang/rust](https://github.com/toitlang/rust) is the
Rust compiler the [Toit](https://github.com/toitlang/toit) firmware uses to
build its Rust code (the interpreter core and the bytecode verifier) for the
Xtensa ESP32 chips (classic ESP32, ESP32-S3). It is
[esp-rs/rust](https://github.com/esp-rs/rust) `esp-1.99.0.0` with fixes for
wrong-code bugs of the Xtensa backend, built against
[toitlang/llvm-project](https://github.com/toitlang/llvm-project).

The fixes are meant to go upstream; until then this fork carries them.

## Pinned sources

| | Repository, branch | Base | Base is |
|---|---|---|---|
| Rust | toitlang/rust `toit/esp-1.99.0.0` | `4e103d068fa7229264752a009230d09b570ffa6d` | esp-rs/rust `esp-1.99.0.0` (upstream 1.99.0 plus five esp-rs commits) |
| LLVM | toitlang/llvm-project `toit/esp-1.99.0.0` (submodule `src/llvm-project`) | `3eeb0284bff29f39a73d54271098101e4ffd7a9f` | the esp-1.99.0.0 submodule pin: espressif/llvm-project `esp-22.1.4_20260825` (`3f19539fb25d`) plus two commits from MabezDev/llvm-project `esp-22.1.4_20260825-xtensa-r32` |

Releases are tagged `toit-esp-<esp-rs release>-<n>` in both repositories
(`toit-esp-1.99.0.0-1`); `rustc -V` reports the tag in parentheses.

## Patches

LLVM (`toit/esp-1.99.0.0` in toitlang/llvm-project, one commit each, with
lit tests under `llvm/test/CodeGen/Xtensa/`):

| Commit | Fixes | Test |
|---|---|---|
| [Xtensa] Do not read memory at a literal's value for narrowed literal loads | espressif/llvm-project#139, esp-rs/rust#283 | `constantpool-narrow-load.ll` |
| [Xtensa] Keep the stack pointer 16-byte aligned at calls | espressif/llvm-project#142, esp-rs/rust#286 | `call-frame-align.ll` (17 call0 tests updated) |
| [Xtensa] Realign the windowed-ABI stack with MOVSP | espressif/llvm-project#140, esp-rs/rust#284 | `stack-realign-windowed.ll`, `stack-realign-windowed-vla.ll` |
| [Xtensa] Round byval argument sizes up to a multiple of 4 | LLVM half of esp-rs/rust#278 (llvm/llvm-project#228365) | `calling-conv-byval-odd-size.ll` |

Rust (this branch):

| Commit | Fixes | Test |
|---|---|---|
| Xtensa: pass narrow integers on the stack as extended words | esp-rs/rust#278 (integers) | `tests/codegen-llvm/xtensa-abi/xtensa-stack-args.rs` |
| Use the Toit LLVM fork with the Xtensa backend fixes | the submodule | |
| toit: the build recipe | this directory | |

## Building

Host prerequisites (Linux x86-64; no root needed): git, Python 3, CMake
>= 3.20, Ninja, a C/C++17 compiler (`cc`/`c++`: GCC >= 7.4 or Clang),
curl, rustup; optional `ld.lld` (used for LLVM's links when present).
Network access to github.com, static.rust-lang.org (the stage-0 compiler of
`src/stage0`) and crates.io (the compiler's dependencies). About 20 GB of
disk for the build directory (14 GB measured) and 0.6 GB for the
installation. With the defaults (12 jobs, 2 LLVM link jobs) the build took
51 minutes on a 32-core machine shared with other work, and its processes
used at most 8.5 GB of memory together.

    git clone --branch toit-esp-1.99.0.0-1 --depth 1 https://github.com/toitlang/rust
    cd rust
    toit/build.sh                      # or: toit/build.sh /opt/toit-esp

`toit/build.sh` fetches `src/llvm-project` at the pinned commit, writes a
bootstrap configuration to `build/toit-bootstrap.toml` (profile `dist`,
channel nightly, LLVM targets X86, RISCV and the experimental Xtensa, no
LLVM assertions, no docs), runs `x.py install` for the components the Toit
build needs, and links the result as the rustup toolchain `toit-esp`:

- `rustc` (with `rustdoc` and `rust-lld`, which the host target links with),
- `rust-std` for the host (build scripts and proc macros),
- `cargo` from the same source tree (`-Zbuild-std` needs a nightly cargo),
- `rust-src`: there is no prebuilt `core` for the Xtensa targets; the Toit
  build compiles `core` and `alloc` with `-Zbuild-std=core,alloc` for
  `xtensa-esp32-none-elf` and `xtensa-esp32s3-none-elf`.

No GCC is installed (unlike `espup`): ESP-IDF's GCC links the firmware. The
options are in the script (`TOIT_ESP_JOBS`, `TOIT_ESP_LINK_JOBS`,
`TOIT_ESP_TOOLCHAIN`, `TOIT_ESP_BUILD_DIR`).

Check:

    rustc +toit-esp -vV    # ... (toit-esp-1.99.0.0-1), LLVM version: 22.1.4

## Validation

- LLVM lit tests of the Xtensa backend, in the bootstrap's LLVM build tree:

      ninja -C build/x86_64-unknown-linux-gnu/llvm/build \
        check-llvm-codegen-xtensa check-llvm-mc-xtensa

- The Rust ABI test (and the existing Xtensa inline-assembly test):

      python3 x.py test --config build/toit-bootstrap.toml --stage 1 \
        tests/codegen-llvm/xtensa-abi tests/assembly-llvm/asm/xtensa-types.rs

  `tests/assembly-llvm/c-variadic/xtensa.rs` fails in the same way with the
  unmodified esp-1.99.0.0: it expects `l32i` where the ESP32 targets, which
  have the density option, emit `l32i.n`.

- The Toit side (the static library built with this toolchain and compared
  with the previous one, firmware builds, the verifier under QEMU) is
  described in the Toit repository, `docs/xtensa-rust-toolchain.md`.

## Updating to a newer esp-rs release

1. In toitlang/llvm-project, branch `toit/esp-<new>` from the commit that
   esp-rs/rust `esp-<new>` pins in `src/llvm-project` (fetch it from the
   URL in that branch's `.gitmodules`), cherry-pick the `[Xtensa]` commits
   of the previous `toit/esp-*` branch that upstream has not merged, and
   regenerate the test updates of the stack-alignment commit with
   `llvm/utils/update_llc_test_checks.py` if they conflict.
2. In this repository, branch `toit/esp-<new>` from esp-rs/rust
   `esp-<new>`, cherry-pick the Rust commits, point the submodule at the
   new LLVM branch head, and set `RELEASE` in `toit/build.sh`.
3. Build, run the validation above, tag both repositories
   `toit-esp-<new>-1`, and update the pin in the Toit repository.
