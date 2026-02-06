# SoSystemMonitoring

A compact, iOS-widget-style system monitor desktop app built with **Tauri v2**, **Svelte 5**, and **Rust**.

## Features

- **CPU gauge** -- ring gauge showing overall CPU usage; click to open a per-core detail window with live bars for every core
- **Memory gauge** -- ring gauge showing RAM usage with used/total breakdown
- **Disk gauge** -- ring gauge showing primary disk usage percentage
- **Network gauge** -- log-scale activity ring for the most active interface, with download/upload rates
- **Processes window** -- table of top processes (PID, name, CPU %, memory); opens in a separate window
- **Day/night mode** -- toggle between dark and light themes via the sun/moon button in the header
- **Live polling** -- all data refreshes every 1.5 seconds; each window polls independently
- **Multi-window** -- CPU Cores and Processes open as dedicated windows; re-clicking focuses the existing window instead of creating duplicates

## Tech Stack

| Layer    | Technology           |
| -------- | -------------------- |
| Backend  | Rust + sysinfo crate |
| Frontend | Svelte 5 + SvelteKit |
| Desktop  | Tauri v2             |
| Bundler  | Vite                 |

## Prerequisites

- **Node.js** >= 18
- **Rust** toolchain (install via [rustup](https://rustup.rs/))
- Platform-specific dependencies for Tauri: see [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

## Development

```bash
# Install frontend dependencies
npm install

# Start the app in development mode (hot-reload)
npm run tauri dev
```

This launches Vite on `localhost:1420` and opens the Tauri window pointing at it. Changes to Svelte files hot-reload instantly; changes to Rust files trigger a recompile.

## Building a Distributable Executable

Tauri apps compile to a **native executable** with no runtime dependencies. The final binary embeds both the Rust backend and the web frontend.

```bash
npm run tauri build
```

Build output is placed in:

```
src-tauri/target/release/bundle/
```

| Platform | Output                                 |
| -------- | -------------------------------------- |
| macOS    | `.app` bundle + `.dmg` installer       |
| Windows  | `.exe` + `.msi` / `.nsis` installer    |
| Linux    | binary + `.deb` / `.AppImage` / `.rpm` |

The standalone `.app` (macOS) or `.exe` (Windows) can be distributed and run directly -- no Node.js or Rust needed on the target machine.

### Pre-built artifacts (macOS arm64)

The current build has already been generated:

| Artifact | Path | Size |
| -------- | ---- | ---- |
| Raw binary | `src-tauri/target/release/so-system-monitoring` | 8.4 MB |
| App bundle | `src-tauri/target/release/bundle/macos/SoSystemMonitoring.app` | 8.5 MB |
| DMG installer | `src-tauri/target/release/bundle/dmg/SoSystemMonitoring_0.1.0_aarch64.dmg` | 3.0 MB |

To run the app bundle directly:

```bash
open src-tauri/target/release/bundle/macos/SoSystemMonitoring.app
```

Or mount the DMG and drag to Applications like any macOS app.

### Build targets

To build for specific targets only, edit `"targets"` in `src-tauri/tauri.conf.json`:

```jsonc
"bundle": {
  "targets": ["dmg", "app"]   // macOS example
}
```

## Project Structure

```
SoSystemMonitoring/
  src/
    lib/
      components/       Svelte components (gauges, cards, tables)
      types.ts          TypeScript interfaces for system data
      utils.ts          Formatting helpers (bytes, uptime, rates)
    routes/
      +layout.svelte    Global styles and theme variables
      +page.svelte      Main compact dashboard
      cpu-cores/        CPU per-core detail window
      processes/        Processes table window
  src-tauri/
    src/
      lib.rs            Rust backend (sysinfo data collection)
      main.rs           Tauri entry point
    tauri.conf.json     Window config, bundle settings
    capabilities/       Permission definitions for windows
```

## Recommended IDE Setup

[VS Code](https://code.visualstudio.com/) + [Svelte](https://marketplace.visualstudio.com/items?itemName=svelte.svelte-vscode) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer).
