# Rye 🌾

A tranquil, meditative zen experience written in Rust using the [Macroquad](https://macroquad.rs/) engine and compiled to WebAssembly / native desktop / Android.

Simulates a vast, endless field of golden rye swaying in the breeze under a stylized pseudo-3D low horizon with dynamic atmospheric cycles, GPU shader-based ear and awn rendering, interactive touch wind brushes, and multi-layered nature audio soundscapes.

![Rye Preview](web/banner.png)

---

## ✨ Features

- **🌾 GPU Shader Pipeline**: Custom GLSL vertex & fragment shaders rendering procedural rye ears, kernel ridges, and delicate awn bristles with rim lighting, sun backlighting, and atmospheric depth fog.
- **🌅 Dynamic Atmospheres & Day/Night Cycles**: Seamless transitions between **Golden Sunset**, **Starlit Night** (with twinkling stars and glowing fireflies), **Crisp Dawn**, and **Warm Afternoon**.
- **🍃 Interactive Fluid Wind Brush**: Sweep your mouse or finger across the field to part the stalks and send breeze waves cascading through the grain, releasing floating seed particles.
- **🎵 Multi-Layered Soundscape**: Dynamic wind airflow, realistic stalk rustle bursts on gust and touch interactions, and time-of-day nature ambiance (morning birds, night crickets).
- **🌐 8 Languages Supported (i18n)**:
  - English (`en-US`), Français (`fr-FR`), Deutsch (`de-DE`), Español (`es-ES`), Русский (`ru-RU`), 日本語 (`ja-JP`), 한국어 (`ko-KR`), 简体中文 (`zh-CN`).
  - Automatic OS / browser / CLI language detection with in-app language switcher.
- **✨ Sleek Zen HUD**: Auto-fading interface with time presets, wind slider, audio toggle, and full-screen Zen mode.

---

## 🚀 Quick Start

### Prerequisites

- [Rust (stable)](https://www.rust-lang.org/)
- [just](https://github.com/casey/just) task runner
- `wasm32-unknown-unknown` target for WebAssembly:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```

### Running Locally (Native Desktop)

```bash
just run
```

### Running in Web Browser (WebAssembly)

```bash
just serve
```
Then open `http://localhost:8080` in your browser.

---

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

---

## 🛠️ Justfile Commands

```bash
just build              # Build native desktop debug binary
just run                # Run the native desktop app
just build-wasm         # Build release WebAssembly target
just install-wasm       # Copy WASM binary to web directory
just serve              # Serve the WASM game locally on port 8080
just check              # Check for compilation errors
just clippy             # Run Clippy linter with strict warning checks
just fmt                # Format code using rustfmt
just fmt-check          # Check code formatting
just test               # Run all unit tests
just ci                 # Run full CI test suite (fmt, clippy, tests, wasm)
just build-android      # Build release Android APK/AAB
```

---

## 🏛️ Architecture & Principles

Adheres strictly to **Clean Code**, **SOLID**, **DRY**, and **idiomatic functional Rust**:

- `src/environment/`: Atmospheric color interpolation, dynamic sky dome, and weather state.
- `src/rye/`: Field geometry, parametric stalk models, and GLSL GPU shader pipeline.
- `src/physics/`: Spatial wind grid, swipe impulse detection, and particle simulation.
- `src/audio/`: Multiplatform audio manager and sound effects.
- `src/i18n/`: Multilingual localization and OS/CLI detection.
- `src/ui/`: Minimalist auto-fading Zen HUD, font glyph layout, and modal dialogs.

---

## 📄 License

MIT OR Apache-2.0
