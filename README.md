# Werk

**Werk** is a lightweight, industrial-grade desktop multi-tools utility for Windows, built with **Tauri v2** and **Rust**. Designed with a matte graphite, anti-slop interface (`#111214` / `#FF5A1F`), it delivers fast system diagnostics and maintenance with zero bloat.

## Modules

- **Drivr** — Driver inventory (`Get-PnpDevice` + `Win32_PnPSignedDriver` + Windows Update Agent), real-time USB hot-plug watcher, automatic `.inf` backup (`pnputil /export-driver`), update installation, and one-click `.inf` rollback.
- **Apps** — Installed package inventory via `winget`, column-aligned parsing, individual or global upgrades, and clean uninstall with inline confirmation.
- **Clean** — Multithreaded (`rayon`) scanner for safe cleanup targets (Temp, browser caches, GPU shaders, Windows Update cache, Recycle Bin, and configurable `node_modules`/`target` project folders) with exact GB preview before deletion.
- **Boot** — Startup entries and automatic Windows services management with safe enable/disable toggling.
- **Network** — One-click DNS switcher (Cloudflare `1.1.1.1`, Quad9 `9.9.9.9`, DHCP Auto), local open ports with owning PID/process, latency test, and safe process termination (`PID > 4`).
- **Audit Log** — Persistent local JSONL operation history (`%LOCALAPPDATA%\Werk\history.jsonl`) and one-click Markdown diagnostic report export.

## Key Features

- **Gemini Diagnostic** — Optional AI analysis right inside the inspector (`gemini-2.5-flash` / `gemini-3.5-flash-lite`) with a local fallback explanation when no API key is configured.
- **Integrated Titlebar & Keyboard-First UX** — Borderless 32px desktop titlebar with privilege badge (`USER`/`ADMIN`) and UAC relaunch, resizable panes, sortable columns, inline version diffs, `Ctrl+K` command palette, and shortcuts (`1`–`6`, `/`, `↑`/`↓`, `Esc`).
- **Cross-Platform Simulation** — Every backend module separates native Windows code (`#[cfg(target_os = "windows")]`) from a realistic Linux simulation mode (`#[cfg(not(target_os = "windows"))]`) for safe development and CI testing.

## Downloads (v0.3.0)

Grab the latest Windows binaries from the [Releases](https://github.com/charles3jj77-ai/werk/releases) page:

- **Installer (NSIS x64)**: `Werk_0.3.0_x64-setup.exe`
- **Portable (x64)**: `Werk_0.3.0_x64-portable.zip`

## Development & Build

### Prerequisites
- Rust & Cargo (with `x86_64-pc-windows-msvc` target for Windows builds)
- Node.js & npm
- For Linux-to-Windows cross-compilation: `cargo-xwin`, `lld`, `llvm`, and `nsis` (`makensis`)

### Commands

```bash
# Install frontend dependencies
npm install

# Run frontend dev server (browser simulation mode)
npm run dev

# Run Rust unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# Cross-compile Windows NSIS installer from Linux
npm run tauri build -- --bundles nsis --target x86_64-pc-windows-msvc --runner cargo-xwin
```

## License

MIT
