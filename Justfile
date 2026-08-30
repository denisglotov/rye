# Rye - Rust & WebAssembly Task Runner

default:
    @just --list

# Build native desktop debug binary
build:
    cargo build

# Run the native app
run *args:
    cargo run -- {{args}}

# Build release WebAssembly target and copy WASM binary to web directory
build-wasm:
    cargo build --target wasm32-unknown-unknown --release

install-wasm: build-wasm
    cp target/wasm32-unknown-unknown/release/rye.wasm web/rye.wasm
    @test -L web/assets || ln -s ../assets web/assets

# Build android image
build-android:
    cargo quad-apk build --release

# Build release Android App Bundle (.aab) for Google Play publishing
build-aab: build-android
    ./scripts/build-aab.sh

# Build debug APK with separate application ID (installs alongside Play Store version)
build-android-debug:
    ./scripts/build-debug-apk.sh

# Check for compilation errors
check:
    cargo check

# Run Clippy linter with strict warning checks
clippy:
    cargo clippy --all-targets -- -D warnings

# Format code using rustfmt and clang-format
fmt:
    cargo fmt
    @if command -v clang-format >/dev/null 2>&1; then clang-format -i src/rye/shaders/*.glsl; fi

# Format GLSL shaders using clang-format
fmt-shaders:
    clang-format -i src/rye/shaders/*.glsl

# Check GLSL formatting without making changes
fmt-shaders-check:
    clang-format --dry-run --Werror src/rye/shaders/*.glsl

# Validate GLSL shader syntax for OpenGL ES 2.0 / WebGL 1.0
lint-shaders:
    glslangValidator -S vert src/rye/shaders/rye.vert.glsl
    glslangValidator -S frag src/rye/shaders/rye.frag.glsl

# Check formatting without making changes
fmt-check:
    cargo fmt --check

# Run tests
test:
    cargo test

# Serve the WASM game locally on port 8080
serve: install-wasm
    python3 -m http.server 8080 -d web

# Run complete CI test suite (formatting, clippy, tests, shader linting)
ci: fmt-check fmt-shaders-check lint-shaders clippy test
