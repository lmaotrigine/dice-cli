set windows-shell := ["pwsh.exe", "-NoLogo", "-Command"]
march-native := if env_var_or_default("DICE_BUILD_NATIVE", "") != '' { '-Ctarget-cpu=native ' } else { '' }
rustflags := march-native + (
  '-Ctarget-feature=+crt-static ' +
  '-Clink-self-contained=yes ' +
  '-Clink-arg=-fuse-ld=lld ' +
  '-Clinker=clang ' +
  '-Zunstable-options -Cpanic=immediate-abort'
)
cargoflags := (
  '-Zbuild-std=std,panic_abort ' +
  '--profile=release-lto ' +
  '--target=x86_64-unknown-linux-musl'
)

_default:
  @just --list

# run clippy on all features
[env('RUSTFLAGS', '-Wunused-crate-dependencies')]
clippy:
  cargo clippy --all

# run cargo fmt
fmt *args="--all":
  cargo fmt {{args}}

# run all checks
ci: clippy (fmt "--all -- --check")

# build an optimized release binary
[linux]
build-release:
  RUSTFLAGS='{{rustflags}}' cargo +nightly zigbuild {{cargoflags}}

# vim: ts=2 sts=2 sw=2 et
