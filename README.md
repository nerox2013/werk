# Werk

**Werk** is an industrial, anti-slop desktop multi-tools utility built with **Tauri v2** and **Rust**.

## Modules

- **Drivr** (`src-tauri/src/modules/drivr.rs`) — Driver inspection, status reporting, and maintenance utilities.
- **Apps** (`src-tauri/src/modules/apps.rs`) — Installed application inventory and management.
- **Cleaner** (`src-tauri/src/modules/cleaner.rs`) — Safe temporary file and cache cleanup.
- **Startup** (`src-tauri/src/modules/startup.rs`) — Startup entry inspection and toggling.
- **Network** (`src-tauri/src/modules/network.rs`) — Network interface diagnostics and quick actions.

## Architecture

Each backend module under `src-tauri/src/modules/` separates platform-specific implementations using Rust conditional compilation:

- `#[cfg(target_os = "windows")]` — Native Windows implementation for `.exe` builds.
- `#[cfg(not(target_os = "windows"))]` — Stub/mock implementation for Linux/macOS development and CI.

## Development

```bash
# Rust / Tauri backend
cd src-tauri && cargo check

# Windows cross-compilation (requires cargo-xwin, lld, nsis, x86_64-pc-windows-msvc target)
rustup target add x86_64-pc-windows-msvc
```

## License

Private / Proprietary.
