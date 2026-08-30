# Rye 🌾

A tranquil, meditative zen experience written in Rust using the [Macroquad](https://macroquad.rs/) engine and compiled to WebAssembly / native desktop / Android.

Simulates a vast, endless field of golden rye swaying in the breeze under a stylized pseudo-3D low horizon with dynamic atmospheric cycles, GPU shader-based ear and awn rendering, interactive touch wind brushes, and multi-layered nature audio soundscapes.

![Rye Preview](web/banner.png)

## ✨ Features

- **🌾 GPU Shader Pipeline**: Custom GLSL vertex & fragment shaders rendering procedural rye ears, kernel ridges, and delicate awn bristles with rim lighting, sun backlighting, and atmospheric depth fog.
- **🌅 Dynamic Atmospheres & Day/Night Cycles**: Seamless transitions between **Golden Sunset**, **Starlit Night** (with twinkling stars and glowing fireflies), **Crisp Dawn**, and **Warm Afternoon**.
- **🍃 Interactive Fluid Wind Brush**: Sweep your mouse or finger across the field to part the stalks and send breeze waves cascading through the grain, releasing floating seed particles.
- **🎵 Multi-Layered Soundscape**: Dynamic wind airflow, realistic stalk rustle bursts on gust and touch interactions, and time-of-day nature ambiance (morning birds, night crickets).
- **🌐 8 Languages Supported (i18n)**:
  - English (`en-US`), Français (`fr-FR`), Deutsch (`de-DE`), Español (`es-ES`), Русский (`ru-RU`), 日本語 (`ja-JP`), 한국어 (`ko-KR`), 简体中文 (`zh-CN`).
  - Automatic OS / browser / CLI language detection with in-app language switcher.
- **✨ Sleek Zen HUD**: Auto-fading interface with time presets, wind slider, audio toggle, and full-screen Zen mode.

## 🚀 Quick Start

### Prerequisites

#### 1. Core Toolchain
- [Rust (stable)](https://www.rust-lang.org/)
- [just](https://github.com/casey/just) task runner
- `wasm32-unknown-unknown` target for WebAssembly:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```

#### 2. Linux Native Dependencies *(Linux only)*
If building natively on Linux, install the audio and graphics development headers:
- **Ubuntu / Debian**:
  ```bash
  sudo apt install libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev
  ```
- **Fedora**:
  ```bash
  sudo dnf install alsa-lib-devel libX11-devel libXi-devel mesa-libGL-devel
  ```
- **Arch Linux**:
  ```bash
  sudo pacman -S alsa-lib libx11 libxi mesa
  ```

#### 3. Shader Formatting & Linting Tools *(macOS & Linux - Optional / Dev & CI)*
For formatting and validating custom GLSL shaders (`.vert.glsl`, `.frag.glsl`) on macOS and Linux:
- **macOS (Homebrew)**:
  ```bash
  brew install clang-format glslang
  ```
- **Ubuntu / Debian**:
  ```bash
  sudo apt install clang-format glslang-tools
  ```
- **Arch Linux**:
  ```bash
  sudo pacman -S clang glslang
  ```

#### 4. Android Build Tools *(Optional)*
To compile for Android devices:
```bash
rustup target add aarch64-linux-android
cargo install cargo-quad-apk
```

---

### Running Locally (Native Desktop)

```bash
just run
```

### Running in Web Browser (WebAssembly)

```bash
just serve
```
Then open `http://localhost:8080` in your browser.

## ⌨️ Controls & Shortcuts

| Action | Control |
| :--- | :--- |
| **Wind Brush** | Drag / Swipe mouse or finger across the field |
| **Zen Mode** | Press <kbd>Z</kbd> or click the ☯ icon |
| **Mute / Unmute** | Press <kbd>M</kbd> or click the 🔊 icon |
| **Dawn Preset** | Press <kbd>1</kbd> |
| **Afternoon Preset** | Press <kbd>2</kbd> |
| **Sunset Preset** | Press <kbd>3</kbd> |
| **Night Preset** | Press <kbd>4</kbd> |
| **Chime Tone** | Press <kbd>Space</kbd> |

## 🛠️ Justfile Commands

```bash
just build              # Build native desktop debug binary
just run                # Run the native desktop app
just build-wasm         # Build release WebAssembly target
just install-wasm       # Copy WASM binary to web directory
just serve              # Serve the WASM game locally on port 8080
just check              # Check for compilation errors
just clippy             # Run Clippy linter with strict warning checks
just fmt                # Format both Rust (rustfmt) and GLSL (clang-format)
just fmt-check          # Check Rust code formatting
just fmt-shaders        # Format GLSL shaders using clang-format
just fmt-shaders-check  # Check GLSL formatting without modifying files
just lint-shaders       # Validate GLSL shader syntax (glslangValidator)
just test               # Run all unit tests
just ci                 # Run full CI suite (fmt, shaders, clippy, tests, wasm)
just build-android      # Build release Android APK
just build-aab          # Build release Android App Bundle (.aab)
```
